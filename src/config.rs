use crate::crypto::sanitize_identifier;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub fn default_custom_tiers() -> Vec<u8> {
    vec![16, 8, 2]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AifConfig {
    pub default_project: String,
    pub default_model: String,
    pub storage_dir: Option<String>,
    /// Customizable bit-depth tiers stored under `.aif/projects/<project>/` alongside `tv/`.
    /// Defaults to `[16, 8, 2]` (`int16/`, `int8/`, `int2/`), and supports any `1..=16` (e.g. `int4`, `int5`, `int6`).
    #[serde(default = "default_custom_tiers")]
    pub custom_tiers: Vec<u8>,
}

impl Default for AifConfig {
    fn default() -> Self {
        Self {
            default_project: "default_project".to_string(),
            default_model: "gemini-3.5-flash".to_string(),
            storage_dir: None,
            custom_tiers: default_custom_tiers(),
        }
    }
}

/// Normalizes a list of custom bit-depths into sorted descending unique values in `1..=16`.
pub fn normalize_tier_bits(bits: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = bits.iter().map(|b| (*b).clamp(1, 16)).collect();
    out.sort_unstable_by(|a, b| b.cmp(a));
    out.dedup();
    if out.is_empty() {
        return default_custom_tiers();
    }
    out
}

/// Parses a comma-separated tier specification like `"16,6,5,4,2"` or `"int16,int6,int4,int2"`.
pub fn parse_tiers_csv(csv: &str) -> Result<Vec<u8>, String> {
    let mut parsed = Vec::new();
    for raw in csv.split(',') {
        let token = raw.trim().to_lowercase();
        if token.is_empty() || token == "tv" || token == "true_vacuum" {
            continue;
        }
        let num_str = token.strip_prefix("int").unwrap_or(&token);
        let val: u8 = num_str.parse().map_err(|_| {
            format!(
                "Invalid tier '{}'. Use integers 1..=16 (e.g. 16,6,5,4,2 or int16,int6,int4,int2).",
                raw.trim()
            )
        })?;
        if !(1..=16).contains(&val) {
            return Err(format!("Tier bit-depth {} out of range (expected 1..=16).", val));
        }
        parsed.push(val);
    }
    if parsed.is_empty() {
        return Err("Provide at least one integer tier between 1 and 16 (e.g. 16,8,4,2).".into());
    }
    Ok(normalize_tier_bits(&parsed))
}

/// Returns the folder name for a memory tier (`tv` for True Vacuum, or `int<N>` for bit depth `1..=16`).
pub fn tier_folder_name(bits: u8, is_true_vacuum: bool) -> String {
    if is_true_vacuum {
        "tv".to_string()
    } else {
        format!("int{}", bits.clamp(1, 16))
    }
}

/// Canonical project directory inside `.aif/projects/<project_name>/`.
pub fn project_dir_path(workspace_root: &Path, project: &str) -> PathBuf {
    workspace_root
        .join(".aif")
        .join("projects")
        .join(sanitize_identifier(project))
}

/// Canonical `.ai` file path inside `.aif/projects/<project_name>/<project_name>.ai`.
pub fn project_aif_path(workspace_root: &Path, project: &str) -> PathBuf {
    let safe = sanitize_identifier(project);
    project_dir_path(workspace_root, &safe).join(format!("{}.ai", safe))
}

/// Resolves the active project's `.ai` file path:
/// - Prefers `.aif/projects/<project>/<project>.ai`
/// - Falls back to legacy `<workspace>/<project>.ai` ONLY if the legacy file already exists
///   and the new `.aif/projects/` path has not been created yet.
pub fn resolve_existing_or_new_project_file(workspace_root: &Path, project: &str) -> PathBuf {
    let canonical = project_aif_path(workspace_root, project);
    if canonical.exists() {
        return canonical;
    }
    let legacy = workspace_root.join(format!("{}.ai", sanitize_identifier(project)));
    if legacy.exists() {
        return legacy;
    }
    canonical
}

/// Creates `.aif/projects/<project>/` along with `tv/` and every configured `int<N>/` tier folder
/// (defaulting to `tv/`, `int16/`, `int8/`, `int2/`, plus any user-customized tiers like `int4/`, `int5/`, `int6/`).
pub fn ensure_project_tier_dirs(
    workspace_root: &Path,
    project: &str,
    custom_tiers: &[u8],
) -> std::io::Result<PathBuf> {
    let proj_dir = project_dir_path(workspace_root, project);
    std::fs::create_dir_all(proj_dir.join("tv"))?;
    for bits in normalize_tier_bits(custom_tiers) {
        std::fs::create_dir_all(proj_dir.join(tier_folder_name(bits, false)))?;
    }
    Ok(proj_dir)
}

/// Writes a chat/checkpoint record into `.aif/projects/<project>/<tv|intN>/<chat_id>.aif.json`
/// and removes stale copies of `chat_id` from other tier folders when a note changes tier.
pub fn sync_chat_into_tier_folder(
    workspace_root: &Path,
    project: &str,
    chat_id: &str,
    bits: u8,
    is_true_vacuum: bool,
    payload: &serde_json::Value,
) -> std::io::Result<PathBuf> {
    let proj_dir = project_dir_path(workspace_root, project);
    let target_folder = tier_folder_name(bits, is_true_vacuum);
    let target_dir = proj_dir.join(&target_folder);
    std::fs::create_dir_all(&target_dir)?;

    let safe_id = sanitize_identifier(chat_id);
    let file_name = format!("{}.aif.json", safe_id);

    // Clean up any previous tier folder copy if this entry migrated tiers
    if let Ok(entries) = std::fs::read_dir(&proj_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                    if name != target_folder && (name == "tv" || name.starts_with("int")) {
                        let stale = p.join(&file_name);
                        if stale.exists() {
                            let _ = std::fs::remove_file(stale);
                        }
                    }
                }
            }
        }
    }

    let dest = target_dir.join(file_name);
    let bytes = serde_json::to_vec_pretty(payload)?;
    std::fs::write(&dest, bytes)?;
    Ok(dest)
}

pub fn get_config_path() -> PathBuf {
    if Path::new(".aif_config.json").exists() {
        return PathBuf::from(".aif_config.json");
    }
    if let Some(home) = dirs::home_dir() {
        let p = home.join(".gemini").join("ai-format").join("config.json");
        if p.exists() {
            return p;
        }
    }
    PathBuf::from(".aif_config.json")
}

pub fn load_config() -> AifConfig {
    let path = get_config_path();
    if path.exists() {
        if let Ok(bytes) = std::fs::read(&path) {
            if let Ok(cfg) = serde_json::from_slice::<AifConfig>(&bytes) {
                return cfg;
            }
        }
    }
    AifConfig::default()
}

pub fn save_config(cfg: &AifConfig) -> std::io::Result<()> {
    let path = get_config_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_vec_pretty(cfg)?;
    std::fs::write(path, data)
}

const LIFECYCLE_BLOCK: &str = r#"
<!-- AIF_MEMORY_LIFECYCLE_START -->
## Mandatory Cognitive Memory Loop (AIF v4.5)
- Session Start: Run `aif recall --core-and-bridge` before editing files.
- In-Flight Safety: Run `aif scratch "<current step>"` before risky tasks to guard against abrupt interrupts.
- Checkpoints: After meaningful work, run `aif checkpoint --model "<your-model-id>" --summary "<what changed>"`.
- Command Triggers:
  - `/tv` -> `aif tv` (zero-decay True Vacuum — never decays, still editable by agents; add `--locked` via `aif tv --locked` to also make read-only; downgrade via `aif tv --evaporate <hash> --confirm`).
  - `/aif --locked` -> `aif --locked` (lock the `.ai` file strictly read-only, `editable: false`; unlock via `aif --unlock --confirm`).
  - `/naif` -> `aif naif <hash> --sync-files` (fork clean `.ai` lineage and safely sync files with auto-stash).
  - `/larp` -> `aif larp "<mission>" [--persona <role>] [--focus <aspect>] [--query <kw>] [--files <paths>]` (spawn a laser-focused 24h sub-agent persona with parent-curated context; sub-agent reads `aif recall --sandbox <id>`).
  - `/pr` -> `aif pr list|inspect|merge|drop` (review/merge sub-agent sandbox findings into main).
  - `/blame` -> `aif blame <query-or-path> [--revert <hash>]` (trace causal DAG and safely revert).
  - `/bridge` & `/cherrypick` -> `aif bridge link|list|heat|prune` and `aif cherrypick <uuid> <hash> [--with-diff]`.
<!-- AIF_MEMORY_LIFECYCLE_END -->
"#;

/// Inspects workspace and home directory for AI harness configuration files and injects AIF v4.5 memory loop rules
pub fn auto_detect_and_inject_ide_rules() -> Vec<String> {
    let mut modified = Vec::new();

    let mut candidate_paths = Vec::new();

    // 1. Workspace-level candidate paths
    candidate_paths.push(("AGENTS.md Workspace", PathBuf::from("AGENTS.md")));
    candidate_paths.push(("Agent Workspace", PathBuf::from(".agents").join("AGENTS.md")));
    candidate_paths.push(("Claude Code Workspace", PathBuf::from("CLAUDE.md")));
    candidate_paths.push(("Gemini CLI Workspace", PathBuf::from("GEMINI.md")));
    candidate_paths.push(("Cursor Workspace", PathBuf::from(".cursorrules")));
    candidate_paths.push(("Windsurf Workspace", PathBuf::from(".windsurfrules")));
    candidate_paths.push((
        "Copilot Workspace",
        PathBuf::from(".github").join("copilot-instructions.md"),
    ));

    // 2. Global / Home-level candidate paths
    if let Some(home) = dirs::home_dir() {
        candidate_paths.push(("Global AGENTS.md", home.join(".gemini").join("config").join("AGENTS.md")));
        candidate_paths.push(("Global GEMINI.md", home.join(".gemini").join("GEMINI.md")));
        candidate_paths.push(("Cursor Global", home.join(".cursorrules")));
        candidate_paths.push(("Claude Code Global", home.join(".claude").join("CLAUDE.md")));
        candidate_paths.push(("Windsurf Global", home.join(".codeium").join("windsurf").join("memories").join("global_rules.md")));
    }

    for (name, path) in candidate_paths {
        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if !content.contains("AIF_MEMORY_LIFECYCLE_START") && !content.contains("aif recall --core-and-bridge") {
                    let mut updated = content;
                    if !updated.ends_with('\n') {
                        updated.push('\n');
                    }
                    updated.push_str(LIFECYCLE_BLOCK);
                    if std::fs::write(&path, updated).is_ok() {
                        modified.push(format!("{} ({})", name, path.display()));
                    }
                }
            }
        }
    }

    modified
}
