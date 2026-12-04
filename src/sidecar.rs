use crate::crypto::ZSTD_DEFAULT_LEVEL;
use crate::orbital::AifError;
use crate::v45::{serde_hex32, serde_opt_hex32};
use serde::{Deserialize, Serialize};
use similar::TextDiff;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

/// Maximum individual file size tracked by default in the sidecar store (25 MB)
pub const MAX_SIDECAR_FILE_BYTES: u64 = 25 * 1024 * 1024;
/// Bounded streaming I/O buffer size (64 KB) for 4GB RAM Linux environments
const STREAM_BUF_SIZE: usize = 64 * 1024;
/// Maximum delta chain depth before writing a fresh full keyframe blob (keeps rewind O(1)-bounded)
pub const MAX_DELTA_CHAIN_DEPTH: u8 = 16;
/// Higher zstd compression level for small delta patches & snapshot manifests
const ZSTD_DELTA_LEVEL: i32 = 9;

/// File classification inside the sidecar manifest
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SidecarFileKind {
    Text,
    Binary,
}

/// Compact line-level delta operation for optimized code diff storage
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TextDeltaOp {
    /// Copy `len` consecutive lines from the base file starting at `start`
    Copy { start: usize, len: usize },
    /// Insert literal lines (preserving exact `\n` / `\r\n` endings)
    Insert { lines: Vec<String> },
}

/// Content-addressed zstd delta object linking a text file to its parent version
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextDeltaObject {
    pub format_version: u16,
    #[serde(with = "serde_hex32")]
    pub base_blake3: [u8; 32],
    #[serde(with = "serde_hex32")]
    pub target_blake3: [u8; 32],
    #[serde(default, with = "serde_opt_hex32")]
    pub base_delta_ref: Option<[u8; 32]>,
    pub ops: Vec<TextDeltaOp>,
}

/// Storage efficiency telemetry for `.aif/objects/` delta-compressed diffs
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SidecarStorageStats {
    pub unique_objects_on_disk: usize,
    pub total_disk_bytes: u64,
    pub tracked_entries: usize,
    pub delta_entries: usize,
    pub full_entries: usize,
    pub raw_logical_bytes: u64,
    pub stored_entry_bytes: u64,
    pub savings_pct: f64,
}

/// Manifest entry for a single workspace file captured in a checkpoint sidecar
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidecarFileEntry {
    pub rel_path: String,
    #[serde(with = "serde_hex32")]
    pub blake3: [u8; 32],
    pub size: u64,
    pub mode: u32,
    pub kind: SidecarFileKind,
    /// When `Some`, this file is stored as a compact zstd delta object instead of a duplicate full blob
    #[serde(default, with = "serde_opt_hex32")]
    pub delta_ref: Option<[u8; 32]>,
    /// BLAKE3 hash of the immediate base text version used by `delta_ref`
    #[serde(default, with = "serde_opt_hex32")]
    pub delta_base: Option<[u8; 32]>,
    /// Number of delta hops from the nearest full keyframe blob (0 = full keyframe)
    #[serde(default)]
    pub delta_depth: u8,
    /// Compressed bytes written on disk for this entry's object (delta or full)
    #[serde(default)]
    pub stored_bytes: u64,
}

/// Change record for binary enterprise documents (`.xlsx`, `.docx`, `.pdf`, etc.)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinaryChangeRecord {
    pub rel_path: String,
    pub status: String, // "added" | "modified" | "deleted"
    #[serde(with = "serde_opt_hex32")]
    pub old_blake3: Option<[u8; 32]>,
    #[serde(with = "serde_opt_hex32")]
    pub new_blake3: Option<[u8; 32]>,
    pub size: u64,
}

/// Content-addressed checkpoint bundle stored at `.aif/objects/<first_2>/<rest_62>.zst`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidecarSnapshotBundle {
    pub format_version: u16,
    #[serde(with = "serde_opt_hex32")]
    pub parent_diff_ref: Option<[u8; 32]>,
    pub created_at_utc: i64,
    pub entries: BTreeMap<String, SidecarFileEntry>,
    pub text_diffs: BTreeMap<String, String>,
    pub binary_changes: Vec<BinaryChangeRecord>,
}

/// Recovery auto-stash entry recorded before destructive rewind operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryStashRecord {
    #[serde(with = "serde_hex32")]
    pub recovery_diff_ref: [u8; 32],
    pub created_at_utc: i64,
    pub reason: String,
}

/// Result of an atomic rewind operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewindReport {
    #[serde(with = "serde_hex32")]
    pub target_diff_ref: [u8; 32],
    #[serde(with = "serde_opt_hex32")]
    pub auto_stash_ref: Option<[u8; 32]>,
    pub restored_files: Vec<String>,
    pub removed_files: Vec<String>,
}

/// Returns `<workspace>/.aif/objects/<first_2_hex>/<remaining_62_hex>.zst`
pub fn object_path(workspace_root: &Path, hash: &[u8; 32]) -> PathBuf {
    let hex_str = hex::encode(hash);
    workspace_root
        .join(".aif")
        .join("objects")
        .join(&hex_str[..2])
        .join(format!("{}.zst", &hex_str[2..]))
}

/// Ensures `.aif/objects` exists and (if Git is present) adds `.aif/` to `.gitignore` if absent.
pub fn init_sidecar_store(workspace_root: &Path) -> Result<PathBuf, AifError> {
    let objects_dir = workspace_root.join(".aif").join("objects");
    std::fs::create_dir_all(&objects_dir)?;
    std::fs::create_dir_all(workspace_root.join(".aif").join("sandboxes"))?;

    let git_dir = workspace_root.join(".git");
    if git_dir.exists() {
        let gitignore = workspace_root.join(".gitignore");
        let existing = if gitignore.exists() {
            std::fs::read_to_string(&gitignore).unwrap_or_default()
        } else {
            String::new()
        };
        if !existing.lines().any(|l| l.trim() == ".aif/" || l.trim() == ".aif") {
            let mut updated = existing;
            if !updated.is_empty() && !updated.ends_with('\n') {
                updated.push('\n');
            }
            updated.push_str("# AIF v4.5 external diff sidecar & sandboxes\n.aif/\n");
            let _ = std::fs::write(&gitignore, updated);
        }
    }

    Ok(objects_dir)
}

/// Computes BLAKE3 hash of a file using bounded 64KB streaming reads (zero full-file allocation).
pub fn hash_file_streaming(path: &Path) -> std::io::Result<([u8; 32], u64)> {
    let file = File::open(path)?;
    let mut reader = BufReader::with_capacity(STREAM_BUF_SIZE, file);
    let mut hasher = blake3::Hasher::new();
    let mut buf = [0u8; STREAM_BUF_SIZE];
    let mut total = 0u64;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((*hasher.finalize().as_bytes(), total))
}

/// Stores raw bytes as a zstd-compressed content-addressed object at `.aif/objects/<hh>/<rest>.zst`.
pub fn store_bytes_object(workspace_root: &Path, data: &[u8]) -> Result<[u8; 32], AifError> {
    let hash = *blake3::hash(data).as_bytes();
    let obj_path = object_path(workspace_root, &hash);
    if obj_path.exists() {
        return Ok(hash);
    }
    if let Some(parent) = obj_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let tmp_path = obj_path.with_extension(format!(
        "zst.tmp.{}.{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    {
        let out_file = File::create(&tmp_path)?;
        let mut encoder = zstd::stream::Encoder::new(BufWriter::with_capacity(STREAM_BUF_SIZE, out_file), ZSTD_DEFAULT_LEVEL)?;
        encoder.write_all(data)?;
        let mut inner = encoder.finish()?;
        inner.flush()?;
    }
    std::fs::rename(&tmp_path, &obj_path)?;
    Ok(hash)
}

/// Streams a file directly from disk into `.aif/objects/<hh>/<rest>.zst` with bounded 64KB RAM buffers.
pub fn store_file_object_streaming(
    workspace_root: &Path,
    src_path: &Path,
) -> Result<([u8; 32], u64), AifError> {
    let (hash, size) = hash_file_streaming(src_path)?;
    let obj_path = object_path(workspace_root, &hash);
    if obj_path.exists() {
        return Ok((hash, size));
    }
    if let Some(parent) = obj_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let tmp_path = obj_path.with_extension(format!(
        "zst.tmp.{}.{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    {
        let in_file = File::open(src_path)?;
        let mut reader = BufReader::with_capacity(STREAM_BUF_SIZE, in_file);
        let out_file = File::create(&tmp_path)?;
        let mut encoder = zstd::stream::Encoder::new(BufWriter::with_capacity(STREAM_BUF_SIZE, out_file), ZSTD_DEFAULT_LEVEL)?;
        let mut buf = [0u8; STREAM_BUF_SIZE];
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            encoder.write_all(&buf[..n])?;
        }
        let mut inner = encoder.finish()?;
        inner.flush()?;
    }
    std::fs::rename(&tmp_path, &obj_path)?;
    Ok((hash, size))
}

/// Reads and decompresses a content-addressed `.zst` object into bytes.
pub fn load_bytes_object(workspace_root: &Path, hash: &[u8; 32]) -> Result<Vec<u8>, AifError> {
    let obj_path = object_path(workspace_root, hash);
    if !obj_path.exists() {
        return Err(AifError::NotFound(format!(
            "Sidecar object {} not found at {}",
            hex::encode(hash),
            obj_path.display()
        )));
    }
    let f = File::open(&obj_path)?;
    let mut decoder = zstd::stream::Decoder::new(BufReader::with_capacity(STREAM_BUF_SIZE, f))?;
    let mut out = Vec::new();
    decoder.read_to_end(&mut out)?;
    Ok(out)
}

/// Splits UTF-8 text into exact line slices preserving original `\n` / `\r\n` endings.
fn split_lines_exact(s: &str) -> Vec<&str> {
    if s.is_empty() {
        return Vec::new();
    }
    s.split_inclusive('\n').collect()
}

/// Computes a compact line-level `TextDeltaObject` transforming `old_text` into `new_text`.
pub fn compute_text_delta(
    old_text: &str,
    new_text: &str,
    base_blake3: [u8; 32],
    base_delta_ref: Option<[u8; 32]>,
    target_blake3: [u8; 32],
) -> TextDeltaObject {
    let old_lines = split_lines_exact(old_text);
    let new_lines = split_lines_exact(new_text);
    let diff = TextDiff::from_slices(&old_lines, &new_lines);
    let mut ops: Vec<TextDeltaOp> = Vec::new();

    for op in diff.ops() {
        match op {
            similar::DiffOp::Equal {
                old_index, len, ..
            } => {
                if *len == 0 {
                    continue;
                }
                if let Some(TextDeltaOp::Copy { start, len: prev }) = ops.last_mut() {
                    if *start + *prev == *old_index {
                        *prev += *len;
                        continue;
                    }
                }
                ops.push(TextDeltaOp::Copy {
                    start: *old_index,
                    len: *len,
                });
            }
            similar::DiffOp::Insert {
                new_index, new_len, ..
            }
            | similar::DiffOp::Replace {
                new_index, new_len, ..
            } => {
                if *new_len == 0 {
                    continue;
                }
                let slice: Vec<String> = new_lines[*new_index..(*new_index + *new_len)]
                    .iter()
                    .map(|l| (*l).to_string())
                    .collect();
                if let Some(TextDeltaOp::Insert { lines }) = ops.last_mut() {
                    lines.extend(slice);
                } else {
                    ops.push(TextDeltaOp::Insert { lines: slice });
                }
            }
            similar::DiffOp::Delete { .. } => {}
        }
    }

    TextDeltaObject {
        format_version: crate::orbital::FORMAT_VERSION_V45,
        base_blake3,
        target_blake3,
        base_delta_ref,
        ops,
    }
}

/// Applies a `TextDeltaObject` to `base_text` and reconstructs the exact target text.
pub fn apply_text_delta(base_text: &str, delta: &TextDeltaObject) -> Result<String, AifError> {
    let base_lines = split_lines_exact(base_text);
    let mut out = String::with_capacity(base_text.len());

    for op in &delta.ops {
        match op {
            TextDeltaOp::Copy { start, len } => {
                let end = start.saturating_add(*len);
                if end > base_lines.len() {
                    return Err(AifError::Format(format!(
                        "Delta Copy range {}..{} exceeds base line count {}",
                        start,
                        end,
                        base_lines.len()
                    )));
                }
                for line in &base_lines[*start..end] {
                    out.push_str(line);
                }
            }
            TextDeltaOp::Insert { lines } => {
                for line in lines {
                    out.push_str(line);
                }
            }
        }
    }

    let actual_hash = *blake3::hash(out.as_bytes()).as_bytes();
    if actual_hash != delta.target_blake3 {
        return Err(AifError::Integrity(format!(
            "Delta reconstruction BLAKE3 mismatch (expected {}, got {})",
            hex::encode(delta.target_blake3),
            hex::encode(actual_hash)
        )));
    }
    Ok(out)
}

/// Writes already-compressed zstd bytes atomically to `.aif/objects/<hh>/<rest>.zst` keyed by `hash`.
fn write_compressed_object(
    workspace_root: &Path,
    hash: &[u8; 32],
    compressed_zst: &[u8],
) -> Result<u64, AifError> {
    let obj_path = object_path(workspace_root, hash);
    if obj_path.exists() {
        return Ok(std::fs::metadata(&obj_path).map(|m| m.len()).unwrap_or(compressed_zst.len() as u64));
    }
    if let Some(parent) = obj_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp_path = obj_path.with_extension(format!(
        "zst.tmp.{}.{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    std::fs::write(&tmp_path, compressed_zst)?;
    std::fs::rename(&tmp_path, &obj_path)?;
    Ok(compressed_zst.len() as u64)
}

/// Loads raw file bytes for a `SidecarFileEntry`, transparently reconstructing delta chains if needed.
pub fn load_sidecar_file_bytes(
    workspace_root: &Path,
    entry: &SidecarFileEntry,
) -> Result<Vec<u8>, AifError> {
    let Some(mut cur_delta_ref) = entry.delta_ref else {
        return load_bytes_object(workspace_root, &entry.blake3);
    };

    // Walk bounded delta chain from leaf back to full keyframe blob
    let mut chain: Vec<TextDeltaObject> = Vec::new();
    for _ in 0..=(MAX_DELTA_CHAIN_DEPTH as usize + 2) {
        let raw_delta = load_bytes_object(workspace_root, &cur_delta_ref)?;
        let delta: TextDeltaObject = serde_json::from_slice(&raw_delta)?;
        let next_ref = delta.base_delta_ref;
        chain.push(delta);
        match next_ref {
            Some(prev) => cur_delta_ref = prev,
            None => break,
        }
    }

    let root = chain.last().ok_or_else(|| {
        AifError::Format("Empty delta chain while reconstructing sidecar entry".into())
    })?;
    let base_bytes = load_bytes_object(workspace_root, &root.base_blake3)?;
    let mut current = String::from_utf8(base_bytes).map_err(|e| {
        AifError::Format(format!("Delta base object is not valid UTF-8: {}", e))
    })?;

    for delta in chain.iter().rev() {
        current = apply_text_delta(&current, delta)?;
    }

    let final_bytes = current.into_bytes();
    let verified = *blake3::hash(&final_bytes).as_bytes();
    if verified != entry.blake3 {
        return Err(AifError::Integrity(format!(
            "Reconstructed file '{}' failed BLAKE3 integrity check",
            entry.rel_path
        )));
    }
    Ok(final_bytes)
}

/// Streams a content-addressed `.zst` blob directly to a destination file atomically (bounded 64KB RAM).
pub fn restore_file_object_streaming(
    workspace_root: &Path,
    hash: &[u8; 32],
    dest_path: &Path,
    mode: u32,
) -> Result<(), AifError> {
    let obj_path = object_path(workspace_root, hash);
    if !obj_path.exists() {
        return Err(AifError::NotFound(format!(
            "Sidecar blob {} missing",
            hex::encode(hash)
        )));
    }
    if let Some(parent) = dest_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp_path = dest_path.with_extension(format!(
        "aifrestore.tmp.{}.{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    {
        let f = File::open(&obj_path)?;
        let mut decoder = zstd::stream::Decoder::new(BufReader::with_capacity(STREAM_BUF_SIZE, f))?;
        let out_f = File::create(&tmp_path)?;
        let mut writer = BufWriter::with_capacity(STREAM_BUF_SIZE, out_f);
        let mut buf = [0u8; STREAM_BUF_SIZE];
        loop {
            let n = decoder.read(&mut buf)?;
            if n == 0 {
                break;
            }
            writer.write_all(&buf[..n])?;
        }
        writer.flush()?;
    }

    #[cfg(unix)]
    if mode != 0 {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp_path, std::fs::Permissions::from_mode(mode & 0o777));
    }

    std::fs::rename(&tmp_path, dest_path)?;
    Ok(())
}

/// Restores a `SidecarFileEntry` (either full blob or delta-reconstructed text) atomically to `dest_path`.
pub fn restore_sidecar_entry(
    workspace_root: &Path,
    entry: &SidecarFileEntry,
    dest_path: &Path,
) -> Result<(), AifError> {
    if entry.delta_ref.is_none() {
        return restore_file_object_streaming(workspace_root, &entry.blake3, dest_path, entry.mode);
    }

    let bytes = load_sidecar_file_bytes(workspace_root, entry)?;
    if let Some(parent) = dest_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp_path = dest_path.with_extension(format!(
        "aifrestore.tmp.{}.{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    std::fs::write(&tmp_path, &bytes)?;

    #[cfg(unix)]
    if entry.mode != 0 {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(
            &tmp_path,
            std::fs::Permissions::from_mode(entry.mode & 0o777),
        );
    }

    std::fs::rename(&tmp_path, dest_path)?;
    Ok(())
}

/// Loads a `SidecarSnapshotBundle` by its 32-byte `diff_ref` BLAKE3 hash.
pub fn load_snapshot_bundle(
    workspace_root: &Path,
    diff_ref: &[u8; 32],
) -> Result<SidecarSnapshotBundle, AifError> {
    let bytes = load_bytes_object(workspace_root, diff_ref)?;
    let bundle: SidecarSnapshotBundle = serde_json::from_slice(&bytes)?;
    Ok(bundle)
}

/// Classifies a file as Text or Binary using extension heuristics + first 8KB NUL/UTF-8 probe.
pub fn classify_file_kind(path: &Path) -> SidecarFileKind {
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        let lower = ext.to_lowercase();
        match lower.as_str() {
            "xlsx" | "xls" | "docx" | "doc" | "pptx" | "pdf" | "png" | "jpg" | "jpeg"
            | "gif" | "webp" | "ico" | "zip" | "tar" | "gz" | "zst" | "wasm" | "exe"
            | "dll" | "so" | "dylib" | "bin" | "ai" | "key" | "sqlite" | "db" | "wav"
            | "mp3" | "mp4" => return SidecarFileKind::Binary,
            "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "md" | "txt" | "csv" | "json"
            | "toml" | "yaml" | "yml" | "html" | "css" | "scss" | "sh" | "ps1" | "bat"
            | "sql" | "c" | "h" | "cpp" | "hpp" | "go" | "java" | "kt" | "swift" | "rb"
            | "php" | "xml" | "ini" | "cfg" | "env" => return SidecarFileKind::Text,
            _ => {}
        }
    }

    if let Ok(mut f) = File::open(path) {
        let mut probe = [0u8; 8192];
        if let Ok(n) = f.read(&mut probe) {
            let slice = &probe[..n];
            if slice.contains(&0u8) {
                return SidecarFileKind::Binary;
            }
            if std::str::from_utf8(slice).is_ok() {
                return SidecarFileKind::Text;
            }
        }
    }
    SidecarFileKind::Binary
}

/// Lightweight, zero-bloat `.gitignore` / `.aifignore` pattern matcher.
#[derive(Debug, Clone, Default)]
pub struct IgnoreRules {
    patterns: Vec<String>,
}

impl IgnoreRules {
    pub fn load(workspace_root: &Path) -> Self {
        let mut patterns = vec![
            ".git".to_string(),
            ".aif".to_string(),
            "target".to_string(),
            "node_modules".to_string(),
            ".aif_config.json".to_string(),
            ".scratch_state.tmp".to_string(),
            "*.ai".to_string(),
            "*.key".to_string(),
        ];

        for ignore_file in [".gitignore", ".aifignore"] {
            let p = workspace_root.join(ignore_file);
            if let Ok(content) = std::fs::read_to_string(&p) {
                for line in content.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('!') {
                        continue;
                    }
                    let clean = trimmed.trim_end_matches('/').trim_start_matches("./");
                    if !clean.is_empty() {
                        patterns.push(clean.to_string());
                    }
                }
            }
        }

        Self { patterns }
    }

    pub fn is_ignored(&self, rel_path: &str) -> bool {
        let norm = rel_path.replace('\\', "/");
        let components: Vec<&str> = norm.split('/').collect();
        let file_name = components.last().copied().unwrap_or("");

        for pat in &self.patterns {
            let p = pat.trim_start_matches('/');
            if norm == p || norm.starts_with(&format!("{}/", p)) {
                return true;
            }
            if components.iter().any(|c| *c == p) {
                return true;
            }
            if let Some(suffix) = p.strip_prefix('*') {
                if !suffix.contains('/') && file_name.ends_with(suffix) {
                    return true;
                }
                if norm.ends_with(suffix) {
                    return true;
                }
            }
            if let Some(prefix) = p.strip_suffix('*') {
                if !prefix.contains('/') && file_name.starts_with(prefix) {
                    return true;
                }
                if norm.starts_with(prefix) {
                    return true;
                }
            }
        }
        false
    }
}

/// Walks the workspace recursively while pruning ignored directories and files >25MB.
fn collect_workspace_files(
    workspace_root: &Path,
    current_dir: &Path,
    rules: &IgnoreRules,
    max_file_bytes: u64,
    out: &mut BTreeMap<String, PathBuf>,
) -> Result<(), AifError> {
    for entry in std::fs::read_dir(current_dir)? {
        let entry = entry?;
        let path = entry.path();
        let rel = match path.strip_prefix(workspace_root) {
            Ok(r) => r.to_string_lossy().replace('\\', "/"),
            Err(_) => continue,
        };

        if rules.is_ignored(&rel) {
            continue;
        }

        let ft = entry.file_type()?;
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            collect_workspace_files(workspace_root, &path, rules, max_file_bytes, out)?;
        } else if ft.is_file() {
            let meta = entry.metadata()?;
            if meta.len() > max_file_bytes {
                continue;
            }
            out.insert(rel, path);
        }
    }
    Ok(())
}

/// Captures a complete content-addressed workspace checkpoint into `.aif/objects/` using
/// unified text diffs for code/text files and zstd blob snapshots for binary enterprise documents.
pub fn capture_workspace_diff_sidecar(
    workspace_root: &Path,
    parent_diff_ref: Option<[u8; 32]>,
) -> Result<([u8; 32], SidecarSnapshotBundle), AifError> {
    init_sidecar_store(workspace_root)?;
    let rules = IgnoreRules::load(workspace_root);

    let mut disk_files = BTreeMap::new();
    collect_workspace_files(
        workspace_root,
        workspace_root,
        &rules,
        MAX_SIDECAR_FILE_BYTES,
        &mut disk_files,
    )?;

    let parent_bundle = match parent_diff_ref {
        Some(ref h) => load_snapshot_bundle(workspace_root, h).ok(),
        None => None,
    };

    let mut entries = BTreeMap::new();
    let mut text_diffs = BTreeMap::new();
    let mut binary_changes = Vec::new();

    for (rel_path, abs_path) in &disk_files {
        let kind = classify_file_kind(abs_path);
        #[cfg(unix)]
        let mode = {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(abs_path)
                .map(|m| m.permissions().mode() & 0o777)
                .unwrap_or(0o644)
        };
        #[cfg(not(unix))]
        let mode = 0o644u32;

        let parent_entry = parent_bundle.as_ref().and_then(|pb| pb.entries.get(rel_path));
        let (blob_hash, size) = hash_file_streaming(abs_path)?;

        let unchanged = matches!(parent_entry, Some(pe) if pe.blake3 == blob_hash);
        if unchanged {
            if let Some(pe) = parent_entry {
                // Zero-copy reuse of parent entry (preserves existing full or delta reference)
                let mut reused = pe.clone();
                reused.mode = mode;
                entries.insert(rel_path.clone(), reused);
                continue;
            }
        }

        let mut delta_ref = None;
        let mut delta_base = None;
        let mut delta_depth = 0u8;
        let mut stored_bytes = 0u64;

        match kind {
            SidecarFileKind::Text => {
                let old_text_opt = match parent_entry {
                    Some(pe) if pe.kind == SidecarFileKind::Text => {
                        load_sidecar_file_bytes(workspace_root, pe)
                            .ok()
                            .and_then(|b| String::from_utf8(b).ok())
                    }
                    _ => None,
                };
                let old_text = old_text_opt.as_deref().unwrap_or("");
                let new_text = std::fs::read_to_string(abs_path).unwrap_or_default();

                // Unified diff for human/AI inspection
                let diff = TextDiff::from_lines(old_text, &new_text);
                let unified = diff
                    .unified_diff()
                    .context_radius(3)
                    .header(&format!("a/{}", rel_path), &format!("b/{}", rel_path))
                    .to_string();
                if !unified.is_empty() {
                    text_diffs.insert(rel_path.clone(), unified);
                }

                // Optimized delta compression: store only a tiny zstd line-delta when smaller than full blob
                let full_obj_path = object_path(workspace_root, &blob_hash);
                let mut stored_as_delta = false;

                if !full_obj_path.exists() {
                    if let (Some(pe), Some(ref old_src)) = (parent_entry, old_text_opt) {
                        if pe.kind == SidecarFileKind::Text
                            && pe.delta_depth < MAX_DELTA_CHAIN_DEPTH
                        {
                            let delta_obj = compute_text_delta(
                                old_src,
                                &new_text,
                                pe.blake3,
                                pe.delta_ref,
                                blob_hash,
                            );
                            if let Ok(delta_json) = serde_json::to_vec(&delta_obj) {
                                if let (Ok(delta_zst), Ok(full_zst)) = (
                                    zstd::bulk::compress(&delta_json, ZSTD_DELTA_LEVEL),
                                    zstd::bulk::compress(new_text.as_bytes(), ZSTD_DEFAULT_LEVEL),
                                ) {
                                    // Store delta whenever it saves at least 20% over the zstd full blob
                                    if delta_zst.len() * 10 < full_zst.len() * 8 {
                                        let d_hash = *blake3::hash(&delta_json).as_bytes();
                                        stored_bytes = write_compressed_object(
                                            workspace_root,
                                            &d_hash,
                                            &delta_zst,
                                        )?;
                                        delta_ref = Some(d_hash);
                                        delta_base = Some(pe.blake3);
                                        delta_depth = pe.delta_depth + 1;
                                        stored_as_delta = true;
                                    } else {
                                        stored_bytes = write_compressed_object(
                                            workspace_root,
                                            &blob_hash,
                                            &full_zst,
                                        )?;
                                        stored_as_delta = true; // already written as full
                                    }
                                }
                            }
                        }
                    }
                }

                if !stored_as_delta {
                    let _ = store_file_object_streaming(workspace_root, abs_path)?;
                    stored_bytes = std::fs::metadata(&full_obj_path)
                        .map(|m| m.len())
                        .unwrap_or(size);
                }
            }
            SidecarFileKind::Binary => {
                let _ = store_file_object_streaming(workspace_root, abs_path)?;
                let full_obj_path = object_path(workspace_root, &blob_hash);
                stored_bytes = std::fs::metadata(&full_obj_path)
                    .map(|m| m.len())
                    .unwrap_or(size);
                binary_changes.push(BinaryChangeRecord {
                    rel_path: rel_path.clone(),
                    status: if parent_entry.is_some() {
                        "modified".to_string()
                    } else {
                        "added".to_string()
                    },
                    old_blake3: parent_entry.map(|pe| pe.blake3),
                    new_blake3: Some(blob_hash),
                    size,
                });
            }
        }

        entries.insert(
            rel_path.clone(),
            SidecarFileEntry {
                rel_path: rel_path.clone(),
                blake3: blob_hash,
                size,
                mode,
                kind,
                delta_ref,
                delta_base,
                delta_depth,
                stored_bytes,
            },
        );
    }

    // Record deleted files relative to parent snapshot
    if let Some(ref pb) = parent_bundle {
        for (rel_path, pe) in &pb.entries {
            if !entries.contains_key(rel_path) {
                match pe.kind {
                    SidecarFileKind::Text => {
                        let old_text = load_sidecar_file_bytes(workspace_root, pe)
                            .ok()
                            .and_then(|b| String::from_utf8(b).ok())
                            .unwrap_or_default();
                        let diff = TextDiff::from_lines(old_text.as_str(), "");
                        let unified = diff
                            .unified_diff()
                            .context_radius(3)
                            .header(&format!("a/{}", rel_path), "/dev/null")
                            .to_string();
                        if !unified.is_empty() {
                            text_diffs.insert(rel_path.clone(), unified);
                        }
                    }
                    SidecarFileKind::Binary => {
                        binary_changes.push(BinaryChangeRecord {
                            rel_path: rel_path.clone(),
                            status: "deleted".to_string(),
                            old_blake3: Some(pe.blake3),
                            new_blake3: None,
                            size: 0,
                        });
                    }
                }
            }
        }
    }

    let bundle = SidecarSnapshotBundle {
        format_version: crate::orbital::FORMAT_VERSION_V45,
        parent_diff_ref,
        created_at_utc: chrono::Utc::now().timestamp(),
        entries,
        text_diffs,
        binary_changes,
    };

    let bundle_json = serde_json::to_vec(&bundle)?;
    let diff_ref = store_bytes_object(workspace_root, &bundle_json)?;
    Ok((diff_ref, bundle))
}

/// Checks if the current workspace differs from a reference snapshot.
pub fn workspace_is_dirty(
    workspace_root: &Path,
    reference_diff_ref: Option<&[u8; 32]>,
) -> Result<bool, AifError> {
    let ref_bundle = match reference_diff_ref {
        Some(h) => load_snapshot_bundle(workspace_root, h)?,
        None => return Ok(true),
    };

    let rules = IgnoreRules::load(workspace_root);
    let mut disk_files = BTreeMap::new();
    collect_workspace_files(
        workspace_root,
        workspace_root,
        &rules,
        MAX_SIDECAR_FILE_BYTES,
        &mut disk_files,
    )?;

    if disk_files.len() != ref_bundle.entries.len() {
        return Ok(true);
    }

    for (rel_path, abs_path) in &disk_files {
        match ref_bundle.entries.get(rel_path) {
            None => return Ok(true),
            Some(entry) => {
                let (h, _) = hash_file_streaming(abs_path)?;
                if h != entry.blake3 {
                    return Ok(true);
                }
            }
        }
    }

    Ok(false)
}

/// Auto-stashes current uncommitted/dirty workspace files into an emergency recovery sidecar hash
/// and records it in `.aif/recovery_stashes.json` so user work is NEVER permanently lost on rewind.
pub fn auto_stash_dirty_workspace(
    workspace_root: &Path,
    reason: &str,
) -> Result<[u8; 32], AifError> {
    let (recovery_hash, _) = capture_workspace_diff_sidecar(workspace_root, None)?;

    let stash_log_path = workspace_root.join(".aif").join("recovery_stashes.json");
    let mut stashes: Vec<RecoveryStashRecord> = if stash_log_path.exists() {
        std::fs::read(&stash_log_path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    stashes.push(RecoveryStashRecord {
        recovery_diff_ref: recovery_hash,
        created_at_utc: chrono::Utc::now().timestamp(),
        reason: reason.to_string(),
    });

    if let Some(parent) = stash_log_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&stash_log_path, serde_json::to_vec_pretty(&stashes)?)?;
    Ok(recovery_hash)
}

/// Atomically rewinds workspace files to match `target_diff_ref` byte-for-byte.
/// ALWAYS auto-stashes dirty workspace changes into an emergency recovery hash first!
pub fn rewind_workspace_to_diff_ref(
    workspace_root: &Path,
    target_diff_ref: &[u8; 32],
    reason: &str,
) -> Result<RewindReport, AifError> {
    let target_bundle = load_snapshot_bundle(workspace_root, target_diff_ref)?;

    // Safety-first: auto-stash dirty state if workspace differs from target
    let auto_stash_ref = if workspace_is_dirty(workspace_root, Some(target_diff_ref))? {
        Some(auto_stash_dirty_workspace(workspace_root, reason)?)
    } else {
        None
    };

    let rules = IgnoreRules::load(workspace_root);
    let mut current_files = BTreeMap::new();
    collect_workspace_files(
        workspace_root,
        workspace_root,
        &rules,
        MAX_SIDECAR_FILE_BYTES,
        &mut current_files,
    )?;

    let mut removed_files = Vec::new();
    for (rel_path, abs_path) in &current_files {
        if !target_bundle.entries.contains_key(rel_path) {
            std::fs::remove_file(abs_path)?;
            removed_files.push(rel_path.clone());
        }
    }

    let mut restored_files = Vec::new();
    for (rel_path, entry) in &target_bundle.entries {
        let dest = workspace_root.join(rel_path);
        let needs_restore = if dest.exists() {
            match hash_file_streaming(&dest) {
                Ok((h, _)) => h != entry.blake3,
                Err(_) => true,
            }
        } else {
            true
        };

        if needs_restore {
            restore_sidecar_entry(workspace_root, entry, &dest)?;
            restored_files.push(rel_path.clone());
        }
    }

    Ok(RewindReport {
        target_diff_ref: *target_diff_ref,
        auto_stash_ref,
        restored_files,
        removed_files,
    })
}

/// Grafts changed files from an external/source workspace's `diff_ref` into `dest_workspace`
/// (used by `aif cherrypick --with-diff` and `aif pr merge`). Auto-stashes dirty dest state first.
pub fn apply_external_diff_ref(
    source_workspace: &Path,
    target_diff_ref: &[u8; 32],
    dest_workspace: &Path,
    reason: &str,
) -> Result<RewindReport, AifError> {
    let source_bundle = load_snapshot_bundle(source_workspace, target_diff_ref)?;
    let auto_stash_ref = Some(auto_stash_dirty_workspace(dest_workspace, reason)?);

    let mut changed_paths: BTreeSet<String> = BTreeSet::new();
    for k in source_bundle.text_diffs.keys() {
        changed_paths.insert(k.clone());
    }
    for bc in &source_bundle.binary_changes {
        changed_paths.insert(bc.rel_path.clone());
    }
    // If genesis snapshot with no parent diffs, graft all entries in bundle
    if changed_paths.is_empty() {
        for k in source_bundle.entries.keys() {
            changed_paths.insert(k.clone());
        }
    }

    let mut restored_files = Vec::new();
    let mut removed_files = Vec::new();

    for rel_path in changed_paths {
        let dest_path = dest_workspace.join(&rel_path);
        if let Some(entry) = source_bundle.entries.get(&rel_path) {
            restore_sidecar_entry(source_workspace, entry, &dest_path)?;
            restored_files.push(rel_path);
        } else if dest_path.exists() {
            std::fs::remove_file(&dest_path)?;
            removed_files.push(rel_path);
        }
    }

    Ok(RewindReport {
        target_diff_ref: *target_diff_ref,
        auto_stash_ref,
        restored_files,
        removed_files,
    })
}

/// Garbage-collects unreferenced `.zst` objects in `.aif/objects/` given live `diff_ref` hashes.
pub fn gc_unreferenced_sidecar_objects(
    workspace_root: &Path,
    live_diff_refs: &[[u8; 32]],
) -> Result<usize, AifError> {
    let objects_dir = workspace_root.join(".aif").join("objects");
    if !objects_dir.exists() {
        return Ok(0);
    }

    let mut live_hashes: BTreeSet<[u8; 32]> = BTreeSet::new();
    let mut queue: Vec<[u8; 32]> = live_diff_refs.to_vec();

    // Also preserve recovery stashes so emergency stashes aren't prematurely deleted
    let stash_log_path = workspace_root.join(".aif").join("recovery_stashes.json");
    if let Ok(bytes) = std::fs::read(&stash_log_path) {
        if let Ok(stashes) = serde_json::from_slice::<Vec<RecoveryStashRecord>>(&bytes) {
            for s in stashes {
                queue.push(s.recovery_diff_ref);
            }
        }
    }

    while let Some(diff_hash) = queue.pop() {
        if !live_hashes.insert(diff_hash) {
            continue;
        }
        if let Ok(bundle) = load_snapshot_bundle(workspace_root, &diff_hash) {
            for entry in bundle.entries.values() {
                live_hashes.insert(entry.blake3);
                if let Some(base) = entry.delta_base {
                    live_hashes.insert(base);
                }
                // Trace full delta chain so base blobs and intermediate deltas are never pruned
                let mut cur_delta = entry.delta_ref;
                for _ in 0..=(MAX_DELTA_CHAIN_DEPTH as usize + 2) {
                    let Some(dref) = cur_delta else { break };
                    if !live_hashes.insert(dref) {
                        break;
                    }
                    if let Ok(raw) = load_bytes_object(workspace_root, &dref) {
                        if let Ok(delta) = serde_json::from_slice::<TextDeltaObject>(&raw) {
                            live_hashes.insert(delta.base_blake3);
                            cur_delta = delta.base_delta_ref;
                        } else {
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
            if let Some(parent) = bundle.parent_diff_ref {
                queue.push(parent);
            }
        }
    }

    let mut removed = 0usize;
    for prefix_entry in std::fs::read_dir(&objects_dir)? {
        let prefix_entry = prefix_entry?;
        let prefix_path = prefix_entry.path();
        if !prefix_path.is_dir() {
            continue;
        }
        let prefix_hex = prefix_entry.file_name().to_string_lossy().to_string();
        for obj_entry in std::fs::read_dir(&prefix_path)? {
            let obj_entry = obj_entry?;
            let obj_path = obj_entry.path();
            if obj_path.extension().and_then(|e| e.to_str()) != Some("zst") {
                continue;
            }
            let stem = obj_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("");
            let full_hex = format!("{}{}", prefix_hex, stem);
            if let Ok(bytes) = hex::decode(&full_hex) {
                if bytes.len() == 32 {
                    let mut h = [0u8; 32];
                    h.copy_from_slice(&bytes);
                    if !live_hashes.contains(&h) {
                        std::fs::remove_file(&obj_path)?;
                        removed += 1;
                    }
                }
            }
        }
    }

    Ok(removed)
}

/// Computes deduplication & delta-compression savings across `.aif/objects/` for live checkpoints.
pub fn compute_sidecar_storage_stats(
    workspace_root: &Path,
    live_diff_refs: &[[u8; 32]],
) -> Result<SidecarStorageStats, AifError> {
    let mut stats = SidecarStorageStats::default();
    let objects_dir = workspace_root.join(".aif").join("objects");
    if objects_dir.exists() {
        for prefix_entry in std::fs::read_dir(&objects_dir)? {
            let prefix_path = prefix_entry?.path();
            if !prefix_path.is_dir() {
                continue;
            }
            for obj_entry in std::fs::read_dir(&prefix_path)? {
                let obj_path = obj_entry?.path();
                if obj_path.extension().and_then(|e| e.to_str()) == Some("zst") {
                    stats.unique_objects_on_disk += 1;
                    stats.total_disk_bytes += std::fs::metadata(&obj_path).map(|m| m.len()).unwrap_or(0);
                }
            }
        }
    }

    let mut seen_bundles: BTreeSet<[u8; 32]> = BTreeSet::new();
    let mut queue: Vec<[u8; 32]> = live_diff_refs.to_vec();
    while let Some(diff_hash) = queue.pop() {
        if !seen_bundles.insert(diff_hash) {
            continue;
        }
        if let Ok(bundle) = load_snapshot_bundle(workspace_root, &diff_hash) {
            for entry in bundle.entries.values() {
                stats.tracked_entries += 1;
                stats.raw_logical_bytes += entry.size;
                let entry_stored = if entry.stored_bytes > 0 {
                    entry.stored_bytes
                } else {
                    let hash = entry.delta_ref.unwrap_or(entry.blake3);
                    std::fs::metadata(object_path(workspace_root, &hash))
                        .map(|m| m.len())
                        .unwrap_or(0)
                };
                stats.stored_entry_bytes += entry_stored;
                if entry.delta_ref.is_some() {
                    stats.delta_entries += 1;
                } else {
                    stats.full_entries += 1;
                }
            }
            if let Some(parent) = bundle.parent_diff_ref {
                queue.push(parent);
            }
        }
    }

    if stats.raw_logical_bytes > 0 {
        let saved = stats
            .raw_logical_bytes
            .saturating_sub(stats.total_disk_bytes);
        stats.savings_pct = (saved as f64 / stats.raw_logical_bytes as f64) * 100.0;
    }

    Ok(stats)
}
