use crate::crypto::DerivedKeys;
use crate::larp::{load_larp_brief, LarpBrief};
use crate::orbital::{AifError, OrbitalRing};
use crate::sidecar::*;
use crate::v45::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Summary of an active `/larp` Ephemeral24h sandbox
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxSummary {
    pub sandbox_id: String,
    pub path: String,
    pub node_count: usize,
    pub surviving_int16_count: usize,
    #[serde(with = "serde_opt_hex32")]
    pub head_node_hash: Option<[u8; 32]>,
    #[serde(with = "serde_opt_hex32")]
    pub latest_diff_ref: Option<[u8; 32]>,
    pub created_at_utc: i64,
    pub ttl_remaining_secs: i64,
    #[serde(default)]
    pub persona_id: Option<String>,
    #[serde(default)]
    pub persona_title: Option<String>,
    #[serde(default)]
    pub mission: Option<String>,
    #[serde(default)]
    pub focus: Option<String>,
}

/// Detailed inspection payload for `aif pr inspect <id>`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxInspection {
    pub sandbox_id: String,
    #[serde(with = "serde_opt_hex32")]
    pub head_node_hash: Option<[u8; 32]>,
    pub surviving_memories: Vec<SandboxMemoryItem>,
    #[serde(with = "serde_opt_hex32")]
    pub latest_diff_ref: Option<[u8; 32]>,
    pub text_diffs: std::collections::BTreeMap<String, String>,
    pub binary_changes: Vec<BinaryChangeRecord>,
    #[serde(default)]
    pub larp_brief: Option<LarpBrief>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxMemoryItem {
    pub block_id: String,
    pub ring: OrbitalRing,
    pub importance: f64,
    pub summary: String,
    pub text: String,
}

/// Result of merging a `/larp` sandbox into the main `.ai` lineage (`aif pr merge <id>`)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxMergeReport {
    pub sandbox_id: String,
    pub merged_node: DagNodeHeader,
    pub promoted_block_ids: Vec<String>,
    pub diff_applied: Option<RewindReport>,
}

/// Resolves `<workspace>/.aif/sandboxes/<id>.ai`
pub fn sandbox_file_path(workspace_root: &Path, sandbox_id: &str) -> PathBuf {
    let clean = crate::crypto::sanitize_identifier(sandbox_id.trim_end_matches(".ai"));
    workspace_root
        .join(".aif")
        .join("sandboxes")
        .join(format!("{}.ai", clean))
}

/// Lists all active `/larp` sandboxes in `<workspace>/.aif/sandboxes/`.
pub fn list_sandboxes(
    workspace_root: &Path,
    keys: &DerivedKeys,
    now_utc: Option<i64>,
) -> Result<Vec<SandboxSummary>, AifError> {
    let dir = workspace_root.join(".aif").join("sandboxes");
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let now = now_utc.unwrap_or_else(|| chrono::Utc::now().timestamp());
    let mut out = Vec::new();

    for entry in std::fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("ai") {
            continue;
        }
        let sandbox_id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();

        if let Ok((hdr, _)) = read_header_v45(&path, keys) {
            let surviving_int16 = hdr
                .block_index_map
                .values()
                .filter(|b| b.ring == OrbitalRing::Int16Core && !b.pruned)
                .count();
            let created_at = hdr
                .dag_nodes
                .first()
                .map(|n| n.created_at_utc)
                .unwrap_or(now);
            let latest_ts = hdr
                .dag_nodes
                .iter()
                .map(|n| n.created_at_utc)
                .max()
                .unwrap_or(created_at);
            let latest_diff_ref = hdr.dag_nodes.iter().rev().find_map(|n| n.diff_ref);
            let ttl_remaining_secs = (EPHEMERAL_24H_LIFETIME_SECS - (now - latest_ts)).max(0);
            let brief = load_larp_brief(workspace_root, &sandbox_id, keys);

            out.push(SandboxSummary {
                sandbox_id,
                path: path.to_string_lossy().to_string(),
                node_count: hdr.dag_nodes.len(),
                surviving_int16_count: surviving_int16,
                head_node_hash: hdr.head_node_hash,
                latest_diff_ref,
                created_at_utc: created_at,
                ttl_remaining_secs,
                persona_id: brief.as_ref().map(|b| b.persona.id.clone()),
                persona_title: brief.as_ref().map(|b| b.persona.title.clone()),
                mission: brief.as_ref().map(|b| b.mission.clone()),
                focus: brief.as_ref().map(|b| b.focus.clone()),
            });
        }
    }

    out.sort_by(|a, b| a.sandbox_id.cmp(&b.sandbox_id));
    Ok(out)
}

/// Inspects a `/larp` sandbox's surviving `INT16_CORE` memories + linked workspace code diff (`diff_ref`).
pub fn inspect_sandbox(
    workspace_root: &Path,
    sandbox_id: &str,
    keys: &DerivedKeys,
) -> Result<SandboxInspection, AifError> {
    let path = sandbox_file_path(workspace_root, sandbox_id);
    if !path.exists() {
        return Err(AifError::NotFound(format!(
            "Sandbox '{}' not found at {}",
            sandbox_id,
            path.display()
        )));
    }

    let (hdr, blocks, _) = read_or_migrate_v45(&path, keys)?;
    let mut surviving_memories = Vec::new();
    for (bid, (val, entry)) in &blocks {
        if entry.ring == OrbitalRing::Int16Core && !entry.pruned {
            let summary = val
                .get("summary")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let text = val
                .get("text")
                .and_then(|v| v.as_str())
                .unwrap_or(&val.to_string())
                .to_string();
            surviving_memories.push(SandboxMemoryItem {
                block_id: bid.clone(),
                ring: entry.ring,
                importance: entry.importance,
                summary,
                text,
            });
        }
    }

    let latest_diff_ref = hdr.dag_nodes.iter().rev().find_map(|n| n.diff_ref);
    let (text_diffs, binary_changes) = match latest_diff_ref {
        Some(ref dr) => match load_snapshot_bundle(workspace_root, dr) {
            Ok(bundle) => (bundle.text_diffs, bundle.binary_changes),
            Err(_) => (std::collections::BTreeMap::new(), Vec::new()),
        },
        None => (std::collections::BTreeMap::new(), Vec::new()),
    };

    let larp_brief = blocks
        .get("larp_brief")
        .and_then(|(val, _)| serde_json::from_value::<LarpBrief>(val.clone()).ok());

    Ok(SandboxInspection {
        sandbox_id: sandbox_id.to_string(),
        head_node_hash: hdr.head_node_hash,
        surviving_memories,
        latest_diff_ref,
        text_diffs,
        binary_changes,
        larp_brief,
    })
}

/// Promotes surviving `INT16_CORE` memories (and optional linked diff) from a `/larp` sandbox
/// into the main `.ai` v4.5 lineage, recording `merge_parent_hash`, and removes the merged sandbox.
pub fn merge_sandbox(
    workspace_root: &Path,
    main_aif_file: &Path,
    sandbox_id: &str,
    keys: &DerivedKeys,
    model_slug: &str,
    cherrypick_block_ids: Option<&[String]>,
    apply_diff: bool,
) -> Result<SandboxMergeReport, AifError> {
    let inspection = inspect_sandbox(workspace_root, sandbox_id, keys)?;
    let sandbox_path = sandbox_file_path(workspace_root, sandbox_id);

    let selected: Vec<&SandboxMemoryItem> = inspection
        .surviving_memories
        .iter()
        .filter(|m| match cherrypick_block_ids {
            Some(filter) if !filter.is_empty() => filter.iter().any(|id| id == &m.block_id),
            _ => true,
        })
        .collect();

    let mut combined_content = String::new();
    let mut promoted_block_ids = Vec::new();
    for item in &selected {
        promoted_block_ids.push(item.block_id.clone());
        combined_content.push_str(&format!("[{}:{}] {}\n", sandbox_id, item.block_id, item.text));
    }

    let diff_applied = if apply_diff {
        if let Some(ref dref) = inspection.latest_diff_ref {
            Some(apply_external_diff_ref(
                workspace_root,
                dref,
                workspace_root,
                &format!("pr merge sandbox {}", sandbox_id),
            )?)
        } else {
            None
        }
    } else {
        None
    };

    // Capture current workspace diff_ref for the merged checkpoint
    let parent_diff_ref = if main_aif_file.exists() {
        read_header_v45(main_aif_file, keys)
            .ok()
            .and_then(|(h, _)| {
                h.head_node_hash
                    .and_then(|hh| h.dag_nodes.iter().find(|n| n.node_hash == hh))
                    .and_then(|n| n.diff_ref)
            })
    } else {
        None
    };

    let (merged_diff_ref, _) = capture_workspace_diff_sidecar(workspace_root, parent_diff_ref)?;

    let summary = format!(
        "Merged sandbox '{}' ({} surviving INT16_CORE memories)",
        sandbox_id,
        promoted_block_ids.len()
    );

    let merged_node = append_checkpoint_v45(
        main_aif_file,
        keys,
        model_slug,
        &summary,
        Some(combined_content.trim()),
        0.90,
        vec!["pr-merge".to_string(), format!("sandbox:{}", sandbox_id)],
        Some(merged_diff_ref),
        inspection.head_node_hash,
        StabilityClass::Standard,
        None,
    )?;

    // Clean up promoted sandbox file
    let _ = std::fs::remove_file(&sandbox_path);

    Ok(SandboxMergeReport {
        sandbox_id: sandbox_id.to_string(),
        merged_node,
        promoted_block_ids,
        diff_applied,
    })
}

/// Drops/rejects a `/larp` sandbox without polluting the main `.ai` lineage.
pub fn drop_sandbox(workspace_root: &Path, sandbox_id: &str) -> Result<PathBuf, AifError> {
    let path = sandbox_file_path(workspace_root, sandbox_id);
    if !path.exists() {
        return Err(AifError::NotFound(format!(
            "Sandbox '{}' not found at {}",
            sandbox_id,
            path.display()
        )));
    }
    std::fs::remove_file(&path)?;
    Ok(path)
}
