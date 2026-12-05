use aif::bridge::*;
use aif::bridge_v2::*;
use aif::config::*;
use aif::crypto::*;
use aif::interrupt::*;
use aif::larp::*;
use aif::orbital::*;
use aif::pr::*;
use aif::sidecar::*;
use aif::tui::*;
use aif::update::*;
use aif::v45::*;
use clap::{CommandFactory, Parser, Subcommand};
use std::collections::BTreeMap;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "aif", version)]
#[command(
    about = "AIF v4.5 Core Engine: Deterministic Encrypted Version Control, Thermodynamic Agent Memory & Cross-Project Bridges",
    long_about = None
)]
struct Cli {
    /// Emit machine-readable JSON output for agent harnesses and scripts
    #[arg(long, global = true)]
    json: bool,

    /// Lock the active project's `.ai` file as strictly read-only (`editable: false`)
    #[arg(long)]
    locked: bool,

    /// Unlock a read-only `.ai` file back to editable mode (requires `--confirm`)
    #[arg(long)]
    unlock: bool,

    /// Explicit confirmation flag when running `aif --unlock --confirm`
    #[arg(long)]
    confirm: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// List registered projects in ~/.aif/bridges.idx and local .ai databases
    List {
        /// List the entire global registry (~/.aif/bridges.idx and ~/.aif/projects/)
        #[arg(short, long)]
        global: bool,
    },
    /// Launch the interactive OpenCode-style terminal interface (also default when running bare `aif`)
    Tui {
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
    },
    /// Initialize a `.ai` v4.5 workspace inside `.aif/projects/<project>/`, local key store, sidecar store, and Bridge Nexus v2 UUID
    Init {
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
        /// Comma-separated custom precision tiers (1..=16), e.g. `16,8,2` or `16,6,5,4,2`
        #[arg(long)]
        tiers: Option<String>,
        /// Generate a dedicated isolated 256-bit key instead of sharing the device key
        #[arg(long)]
        isolated_key: bool,
    },
    /// View or customize the integer precision tier folders (`int16/`, `int8/`, `int6/`, `int5/`, `int4/`, `int2/`, etc.)
    Tiers {
        /// Comma-separated bit depths in 1..=16 (e.g. `16,6,5,4,2` or `int16,int6,int4,int2`)
        #[arg(long)]
        set: Option<String>,
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
    },
    /// Save a v4.5 Causal Lineage DAG checkpoint + capture `.aif/objects/` BLAKE3+zstd diff sidecar
    Checkpoint {
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
        #[arg(short, long, default_value = "Workspace checkpoint")]
        summary: String,
        #[arg(short, long)]
        content: Option<String>,
        #[arg(short, long, default_value_t = 0.85)]
        importance: f64,
        /// Optional custom integer bit depth (`1..=16`, e.g. `4`, `5`, `6`, `8`, `16`)
        #[arg(long)]
        bits: Option<u8>,
        #[arg(short, long)]
        tags: Option<String>,
        /// Target an active `/larp` Ephemeral24h sandbox instead of the main `.ai` store
        #[arg(long)]
        sandbox: Option<String>,
        /// Skip capturing workspace file diff sidecar
        #[arg(long)]
        no_diff: bool,
    },
    /// Collapse a node (or HEAD) into zero-decay True Vacuum (`gravity = ∞`, `decay = 0.0`, still editable unless `--locked` is passed)
    Tv {
        /// Optional node hash (or prefix) to collapse; defaults to HEAD
        node_hash: Option<String>,
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
        /// Also lock this TrueVacuum node strictly read-only (`editable: false`)
        #[arg(long)]
        locked: bool,
        /// Hawking Evaporation: downgrade/unlock a TrueVacuum node back to Standard state
        #[arg(long)]
        evaporate: Option<String>,
        /// Required explicit confirmation flag for Hawking Evaporation
        #[arg(long)]
        confirm: bool,
    },
    /// Fork a fresh `.ai` v4.5 lineage cleanly from a checkpoint and optionally sync workspace files
    Naif {
        /// Checkpoint node hash (or prefix) to fork from
        node_hash: String,
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
        /// Output forked `.ai` file path
        #[arg(short, long)]
        out: Option<String>,
        /// Restore/sync workspace files to this checkpoint's `diff_ref` (auto-stashes dirty files first)
        #[arg(long)]
        sync_files: bool,
    },
    /// Spawn a persona-scoped 24-hour `/larp` sub-agent sandbox with parent-curated context
    Larp {
        /// Sub-agent mission or roleplay task (e.g. `make an adversarial review`)
        mission: Vec<String>,
        /// Optional explicit sandbox identifier (defaults to slug derived from mission)
        #[arg(short, long)]
        name: Option<String>,
        /// Optional persona override (e.g. adversarial-reviewer, security-paranoid, perf-maniac)
        #[arg(long)]
        persona: Option<String>,
        /// Tiny narrow aspect to lock the sub-agent onto
        #[arg(long)]
        focus: Option<String>,
        /// Parent-written custom briefing note injected directly into the sub-agent prompt
        #[arg(short = 'c', long)]
        context: Option<String>,
        /// Keyword filter for pulling ONLY matching blocks from the parent's `.ai` memory
        #[arg(short, long)]
        query: Option<String>,
        /// Comma-separated target file paths the sub-agent should focus on
        #[arg(long)]
        files: Option<String>,
        /// Comma-separated explicit block IDs from parent `.ai` memory to inject
        #[arg(long)]
        blocks: Option<String>,
        /// Skip auto-injecting locked True Vacuum rules into the sub-agent brief
        #[arg(long)]
        no_locked: bool,
        /// Maximum number of parent memory blocks to inject (default: 6)
        #[arg(long, default_value_t = 6)]
        max_context: usize,
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
    },
    /// Review, inspect, merge, or drop `/larp` Ephemeral24h sandboxes
    Pr {
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
        #[command(subcommand)]
        action: Option<PrAction>,
    },
    /// Walk the causal DAG backwards for a concept, block, or file path; optionally revert safely
    Blame {
        /// Concept, keyword, block text, node hash, or workspace file path
        query: String,
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
        /// Surgically revert workspace to the state before `<node_hash>` (auto-stashes dirty state first)
        #[arg(long)]
        revert: Option<String>,
    },
    /// Manage Bridge Nexus v2 links, scoped bridge keys, tidal heat, and dead bridge pruning
    Bridge {
        #[arg(short, long)]
        query: Option<String>,
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
        #[arg(long)]
        reindex: bool,
        #[command(subcommand)]
        action: Option<BridgeAction>,
    },
    /// Graft a bridged node (and optional sidecar diff patch) from another project into this workspace
    Cherrypick {
        /// Source project UUID or registered name
        project_uuid: String,
        /// Target bridged node hash (or prefix)
        node_hash: String,
        /// Also apply the bridged node's linked code diff sidecar into this workspace
        #[arg(long)]
        with_diff: bool,
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
    },
    /// Sweep expired 24h sandboxes and unreferenced `.aif/objects/` sidecar files
    Gc {
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
    },
    /// Fetch latest GitHub release / repo updates and migrate local `.ai` databases to the newest version
    Update {
        /// Check for updates and pending database migrations without modifying files
        #[arg(long)]
        check: bool,
        /// Only migrate local `.ai` databases without contacting GitHub
        #[arg(long)]
        migrate_only: bool,
        /// Skip upgrading the CLI binary / pulling repo files
        #[arg(long)]
        skip_binary: bool,
        /// Skip migrating local `.ai` databases
        #[arg(long)]
        skip_migrate: bool,
        /// GitHub repository in owner/name format
        #[arg(long, default_value = DEFAULT_GITHUB_REPO)]
        repo: String,
        /// Git branch to check/sync
        #[arg(long, default_value = "main")]
        branch: String,
    },
    /// Save a cognitive note into an orbital ring (v4 + v4.5 compatible)
    Note {
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
        #[arg(short, long, default_value_t = 0.8)]
        importance: f64,
        /// Optional custom integer bit depth (`1..=16`, e.g. `4`, `5`, `6`, `8`, `16`)
        #[arg(long)]
        bits: Option<u8>,
        #[arg(short, long)]
        summary: String,
        #[arg(short, long)]
        content: Option<String>,
        #[arg(short, long)]
        tags: Option<String>,
    },
    /// Recall memories and context blocks (auto-supports v3, v4, v4.5, and `/larp` sandboxes)
    Recall {
        path: Option<String>,
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
        /// Recall ONLY a `/larp` sub-agent sandbox's persona brief & curated context
        #[arg(long)]
        sandbox: Option<String>,
        #[arg(long)]
        core_and_bridge: bool,
        #[arg(long)]
        vars: bool,
        #[arg(long)]
        block: Option<String>,
        #[arg(short, long)]
        query: Option<String>,
        #[arg(long)]
        header: bool,
        #[arg(long)]
        all: bool,
    },
    /// Write immediate working state to volatile scratch buffer
    Scratch {
        text: String,
    },
    /// Dynamically reweight a block's importance and migrate its ring (honors TrueVacuum guard)
    Reweight {
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
        #[arg(short, long)]
        block: String,
        #[arg(short, long)]
        importance: f64,
    },
    /// Apply thermodynamic decay (and tidal heating sync) across blocks
    Optimize {
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
        #[arg(short, long)]
        path: Option<String>,
        #[arg(short, long, default_value_t = 0.05)]
        delta: f64,
        #[arg(short, long)]
        keywords: Option<String>,
    },
    /// Run signal trap in foreground watching for sudden termination
    Watch {
        #[arg(short, long)]
        project: Option<String>,
        #[arg(short, long)]
        model: Option<String>,
    },
}

#[derive(Subcommand)]
enum PrAction {
    /// List active `/larp` Ephemeral24h sandboxes
    List,
    /// Inspect surviving `INT16_CORE` memories + linked workspace diff of a sandbox
    Inspect { id: String },
    /// Promote surviving sandbox memories (and optional diff) into main lineage (`merge_parent_hash`)
    Merge {
        id: String,
        /// Optional comma-separated block IDs to cherry-pick from the sandbox
        #[arg(long)]
        blocks: Option<String>,
        /// Also apply the sandbox's linked diff_ref to the workspace
        #[arg(long)]
        apply_diff: bool,
    },
    /// Reject and delete an Ephemeral24h sandbox
    Drop { id: String },
}

#[derive(Subcommand)]
enum BridgeAction {
    /// Create a typed & weighted Bridge Nexus v2 link + scoped ChaCha20-Poly1305 bridge key
    Link {
        /// Source project UUID or name in `~/.aif/bridges.idx`
        source_project: String,
        /// Source checkpoint node hash (or prefix)
        node_hash: String,
        /// Bridge type: SharedTruth | ArchitecturalPattern | DependencySchema | EnterpriseRule
        bridge_type: String,
        /// Coupling strength in 0.0..=1.0 (automatically ∞ for TrueVacuum nodes)
        #[arg(long, default_value_t = 0.85)]
        coupling: f32,
        /// Allow `/cherrypick --with-diff` to pull linked workspace sidecar diff
        #[arg(long)]
        with_diff: bool,
    },
    /// List Bridge Nexus v2 links and registered projects
    List,
    /// Inspect tidal heating decay-protection status across all bridges
    Heat,
    /// Prune dead bridges whose source project or capsule no longer exists
    Prune,
}

fn resolve_project_file(ws_root: &Path, project: &str) -> PathBuf {
    resolve_existing_or_new_project_file(ws_root, project)
}

fn default_project_name(config: &AifConfig) -> String {
    if config.default_project != "default_project" {
        return config.default_project.clone();
    }
    std::env::current_dir()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .map(|s| sanitize_identifier(&s))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "default_project".to_string())
}

fn emit_json<T: serde::Serialize>(val: &T) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", serde_json::to_string_pretty(val)?);
    Ok(())
}

fn collect_live_diff_refs(ws: &Path, main_file: &Path, keys: &DerivedKeys) -> Vec<[u8; 32]> {
    let mut refs = Vec::new();
    if main_file.exists() {
        if let Ok((hdr, _)) = read_header_v45(main_file, keys) {
            for n in hdr.dag_nodes {
                if let Some(dr) = n.diff_ref {
                    refs.push(dr);
                }
            }
        }
    }
    if let Ok(sandboxes) = list_sandboxes(ws, keys, None) {
        for sb in sandboxes {
            if let Ok((hdr, _)) = read_header_v45(Path::new(&sb.path), keys) {
                for n in hdr.dag_nodes {
                    if let Some(dr) = n.diff_ref {
                        refs.push(dr);
                    }
                }
            }
        }
    }
    refs
}

fn main() {
    if let Err(e) = run() {
        eprintln!("[-] Error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let json_mode = cli.json;
    let config = load_config();
    let ws_root = std::env::current_dir()?;
    let aif_home = get_aif_home_dir();
    let idx_path = get_bridges_idx_path();

    let command = match cli.command {
        Some(cmd) => cmd,
        None => {
            if cli.locked || cli.unlock {
                let proj = default_project_name(&config);
                let mdl = config.default_model.clone();
                let key = load_or_create_key(&proj, &mdl)?;
                let keys = derive_keys(&key);
                let file_path = resolve_project_file(&ws_root, &proj);
                let target_locked = cli.locked && !cli.unlock;
                let report =
                    set_file_readonly_lock(&file_path, target_locked, cli.confirm, &keys)?;
                if json_mode {
                    emit_json(&serde_json::json!({
                        "status": if report.readonly_locked { "locked" } else { "unlocked" },
                        "project_id": report.project_id,
                        "file_path": report.file_path,
                        "readonly_locked": report.readonly_locked,
                        "editable": report.editable,
                    }))?;
                } else if report.readonly_locked {
                    println!(
                        "[+] File read-only lock enabled for '{}' (`editable: false`). Unlock anytime with `aif --unlock --confirm`.",
                        report.file_path
                    );
                } else {
                    println!(
                        "[+] File unlocked for '{}' (`editable: true`).",
                        report.file_path
                    );
                }
                return Ok(());
            }
            if std::io::stdout().is_terminal() && std::io::stdin().is_terminal() && !json_mode {
                Commands::Tui {
                    project: None,
                    model: None,
                }
            } else {
                Cli::command().print_help()?;
                println!();
                return Ok(());
            }
        }
    };

    match command {
        Commands::Tui { project, model } => {
            let proj = project.unwrap_or_else(|| default_project_name(&config));
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);
            run_tui(&ws_root, &proj, &mdl, &aif_home, &idx_path, keys)?;
        }

        Commands::Init {
            project,
            model,
            tiers,
            isolated_key,
        } => {
            let proj = project.unwrap_or_else(|| default_project_name(&config));
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let tier_bits = match tiers {
                Some(ref spec) => parse_tiers_csv(spec).map_err(AifError::Format)?,
                None => normalize_tier_bits(&config.custom_tiers),
            };
            let key = if isolated_key {
                create_isolated_project_key(&proj, &mdl)?
            } else {
                load_or_create_key(&proj, &mdl)?
            };
            let keys = derive_keys(&key);

            let proj_dir = ensure_project_tier_dirs(&ws_root, &proj, &tier_bits)?;
            let file_path = resolve_project_file(&ws_root, &proj);

            init_sidecar_store(&ws_root)?;

            let (header, created_new) = if !file_path.exists() {
                let mut hdr = AifHeaderV45::new(&proj, &mdl);
                hdr.custom_tiers = tier_bits.clone();
                write_file_v45(&file_path, hdr.clone(), &BTreeMap::new(), &keys)?;
                let (saved, _) = read_header_v45(&file_path, &keys)?;
                (saved, true)
            } else {
                let (mut hdr, blks, _migrated) = read_or_migrate_v45(&file_path, &keys)?;
                if tiers.is_some() {
                    hdr.custom_tiers = tier_bits.clone();
                    write_file_v45(&file_path, hdr.clone(), &blks, &keys)?;
                }
                (hdr, false)
            };

            let reg = register_project_uuid(
                &idx_path,
                &header.project_uuid,
                &proj,
                &mdl,
                &ws_root,
                &file_path,
            )?;

            // Auto-sweep expired 24h sandboxes on init
            let swept = gc_expired_sandboxes(&ws_root, &keys, chrono::Utc::now().timestamp())
                .unwrap_or_default();

            let new_cfg = AifConfig {
                default_project: proj.clone(),
                default_model: mdl.clone(),
                storage_dir: Some(proj_dir.display().to_string()),
                custom_tiers: tier_bits.clone(),
            };
            let _ = save_config(&new_cfg);

            // Install git post-commit hook when inside a git repo
            let mut hook_installed = false;
            let git_hook_path = ws_root.join(".git").join("hooks").join("post-commit");
            if ws_root.join(".git").exists() && !git_hook_path.exists() {
                let hook_content = format!(
                    "#!/bin/sh\n# AIF v4.5 Auto-Commit Hook\nMSG=$(git log -1 --pretty=%s 2>/dev/null)\nif [ -n \"$MSG\" ]; then\n  aif checkpoint --project {} --summary \"Git commit: $MSG\" --tags \"git,commit\" >/dev/null 2>&1 || true\nfi\n",
                    new_cfg.default_project
                );
                if let Some(parent) = git_hook_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if std::fs::write(&git_hook_path, hook_content).is_ok() {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = std::fs::set_permissions(
                            &git_hook_path,
                            std::fs::Permissions::from_mode(0o755),
                        );
                    }
                    hook_installed = true;
                }
            }

            // Skip touching global shell RC files when AIF_HOME is explicitly overridden (tests/CI)
            if std::env::var("AIF_HOME").is_err() {
                let _ = auto_detect_and_inject_ide_rules();
            }

            let mut tier_folders = vec!["tv".to_string()];
            for b in &tier_bits {
                tier_folders.push(tier_folder_name(*b, false));
            }

            if json_mode {
                emit_json(&serde_json::json!({
                    "status": "ok",
                    "version": "4.5.0",
                    "created_new": created_new,
                    "project_id": proj,
                    "project_uuid": format_uuid(&reg.project_uuid),
                    "model_id": mdl,
                    "project_dir": proj_dir.display().to_string(),
                    "aif_file": file_path.display().to_string(),
                    "tier_folders": tier_folders,
                    "custom_tiers": tier_bits,
                    "sidecar_dir": ws_root.join(".aif/objects").display().to_string(),
                    "bridges_idx": idx_path.display().to_string(),
                    "git_hook_installed": hook_installed,
                    "expired_sandboxes_swept": swept.len(),
                }))?;
            } else {
                println!(
                    "[+] Initialized AIF v4.5 project '{}' (UUID: {}) at '{}'",
                    proj,
                    format_uuid(&reg.project_uuid),
                    file_path.display()
                );
                println!(
                    "[+] Tier folders: {} inside {}",
                    tier_folders.join(", "),
                    proj_dir.display()
                );
                println!("[+] Sidecar store ready at .aif/objects/ | Registry: {}", idx_path.display());
                if hook_installed {
                    println!("[+] Installed git post-commit checkpoint hook.");
                }
                if !swept.is_empty() {
                    println!("[+] Swept {} expired Ephemeral24h sandbox(es).", swept.len());
                }
            }
        }

        Commands::Tiers {
            set,
            project,
            model,
        } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);
            let file_path = resolve_project_file(&ws_root, &proj);

            let active_tiers = if let Some(ref spec) = set {
                let parsed = parse_tiers_csv(spec).map_err(AifError::Format)?;
                ensure_project_tier_dirs(&ws_root, &proj, &parsed)?;
                if file_path.exists() {
                    let (mut hdr, blks, _) = read_or_migrate_v45(&file_path, &keys)?;
                    if hdr.readonly_locked {
                        return Err(AifError::ReadOnlyLocked(
                            "This .ai file is read-only locked (`editable: false`). Run `aif --unlock --confirm` first.".into(),
                        )
                        .into());
                    }
                    hdr.custom_tiers = parsed.clone();
                    write_file_v45(&file_path, hdr, &blks, &keys)?;
                }
                let mut updated_cfg = config.clone();
                updated_cfg.custom_tiers = parsed.clone();
                let _ = save_config(&updated_cfg);
                parsed
            } else if file_path.exists() {
                read_header_v45(&file_path, &keys)
                    .map(|(h, _)| normalize_tier_bits(&h.custom_tiers))
                    .unwrap_or_else(|_| normalize_tier_bits(&config.custom_tiers))
            } else {
                normalize_tier_bits(&config.custom_tiers)
            };

            let mut folders = vec!["tv".to_string()];
            for b in &active_tiers {
                folders.push(tier_folder_name(*b, false));
            }
            let proj_dir = project_dir_path(&ws_root, &proj);

            if json_mode {
                emit_json(&serde_json::json!({
                    "status": "ok",
                    "project_id": proj,
                    "project_dir": proj_dir.display().to_string(),
                    "custom_tiers": active_tiers,
                    "tier_folders": folders,
                }))?;
            } else {
                println!(
                    "[+] Project '{}' precision folders ({}): {}",
                    proj,
                    proj_dir.display(),
                    folders.join(", ")
                );
            }
        }

        Commands::Checkpoint {
            project,
            model,
            summary,
            content,
            importance,
            bits,
            tags,
            sandbox,
            no_diff,
        } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);

            let (target_file, stability) = if let Some(ref sb_id) = sandbox {
                (sandbox_file_path(&ws_root, sb_id), StabilityClass::Ephemeral24h)
            } else {
                let _ = ensure_project_tier_dirs(&ws_root, &proj, &config.custom_tiers);
                (resolve_project_file(&ws_root, &proj), StabilityClass::Standard)
            };

            let parent_diff_ref = if target_file.exists() {
                read_header_v45(&target_file, &keys)
                    .ok()
                    .and_then(|(h, _)| {
                        h.head_node_hash
                            .and_then(|hh| h.dag_nodes.iter().find(|n| n.node_hash == hh))
                            .and_then(|n| n.diff_ref)
                    })
            } else {
                None
            };

            let diff_ref = if no_diff {
                None
            } else {
                let (dref, _) = capture_workspace_diff_sidecar(&ws_root, parent_diff_ref)?;
                Some(dref)
            };

            let tag_vec: Vec<String> = tags
                .map(|t| {
                    t.split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();

            let node = append_checkpoint_v45_with_bits(
                &target_file,
                &keys,
                &mdl,
                &summary,
                content.as_deref(),
                importance,
                tag_vec.clone(),
                diff_ref,
                None,
                stability,
                None,
                bits,
            )?;

            let mut tier_folder = None;
            // Keep bridges.idx and `.aif/projects/<project>/<tier>/` chat folders up to date
            if sandbox.is_none() {
                if let Ok((hdr, _)) = read_header_v45(&target_file, &keys) {
                    let effective_bits = bits
                        .map(|b| b.clamp(1, 16))
                        .unwrap_or_else(|| pick_tier_bits_for_importance(importance, &hdr.custom_tiers));
                    let folder = tier_folder_name(effective_bits, false);
                    let short_id = &hex::encode(node.node_hash)[..12];
                    let raw_text = content.as_deref().unwrap_or(&summary);
                    let chat_payload = serde_json::json!({
                        "node_hash": hex::encode(node.node_hash),
                        "project_id": proj,
                        "model": mdl,
                        "tier": folder,
                        "bit_depth": effective_bits,
                        "importance": importance,
                        "summary": summary,
                        "text": quantize_text_for_bits(raw_text, effective_bits),
                        "tags": tag_vec,
                        "created_at_utc": node.created_at_utc,
                    });
                    let _ = sync_chat_into_tier_folder(
                        &ws_root,
                        &proj,
                        short_id,
                        effective_bits,
                        false,
                        &chat_payload,
                    );
                    tier_folder = Some(folder);

                    let _ = register_project_uuid(
                        &idx_path,
                        &hdr.project_uuid,
                        &proj,
                        &mdl,
                        &ws_root,
                        &target_file,
                    );
                }
            }

            if json_mode {
                emit_json(&serde_json::json!({
                    "status": "ok",
                    "target_file": target_file.display().to_string(),
                    "tier_folder": tier_folder,
                    "node": node,
                }))?;
            } else {
                println!(
                    "[+] Checkpoint {} saved ({:?}{}) | model={} | diff_ref={}",
                    &hex::encode(node.node_hash)[..12],
                    node.stability_class,
                    tier_folder
                        .as_deref()
                        .map(|f| format!(", folder={}/", f))
                        .unwrap_or_default(),
                    node.model_slug,
                    node.diff_ref
                        .map(|h| hex::encode(h)[..12].to_string())
                        .unwrap_or_else(|| "none".to_string())
                );
            }
        }

        Commands::Tv {
            node_hash,
            project,
            model,
            locked,
            evaporate,
            confirm,
        } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);
            let file_path = resolve_project_file(&ws_root, &proj);

            if let Some(evap_hash) = evaporate {
                let node = evaporate_true_vacuum(&file_path, &evap_hash, confirm, &keys)?;
                let short_id = &hex::encode(node.node_hash)[..12];
                let payload = serde_json::json!({
                    "node_hash": hex::encode(node.node_hash),
                    "project_id": proj,
                    "tier": "int16",
                    "bit_depth": 16,
                    "summary": node.summary,
                    "stability_class": "Standard",
                    "editable": true,
                });
                let _ = sync_chat_into_tier_folder(&ws_root, &proj, short_id, 16, false, &payload);
                if json_mode {
                    emit_json(&serde_json::json!({
                        "status": "evaporated",
                        "editable": true,
                        "node": node,
                    }))?;
                } else {
                    println!(
                        "[+] Hawking Evaporation complete: node {} downgraded to Standard (`editable: true`).",
                        short_id
                    );
                }
            } else {
                let report = collapse_to_true_vacuum_with_lock(
                    &file_path,
                    node_hash.as_deref(),
                    locked,
                    &keys,
                )?;
                let short_id = &hex::encode(report.node.node_hash)[..12];
                let payload = serde_json::json!({
                    "node_hash": hex::encode(report.node.node_hash),
                    "project_id": proj,
                    "tier": "tv",
                    "bit_depth": 16,
                    "summary": report.node.summary,
                    "stability_class": "TrueVacuum",
                    "editable": report.editable,
                });
                let _ = sync_chat_into_tier_folder(&ws_root, &proj, short_id, 16, true, &payload);
                if json_mode {
                    emit_json(&report)?;
                } else {
                    println!(
                        "[+] True Vacuum Collapse: node {} pinned (gravity=∞, decay=0.0, folder=tv/, editable={}) [{}/{} TV nodes]",
                        short_id,
                        report.editable,
                        report.tv_node_count,
                        report.total_node_count
                    );
                    if let Some(ref warn) = report.bloat_warning {
                        eprintln!("[!] {}", warn);
                    }
                }
            }
        }

        Commands::Naif {
            node_hash,
            project,
            model,
            out,
            sync_files,
        } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);
            let src_file = resolve_project_file(&ws_root, &proj);

            let out_path = match out {
                Some(p) => PathBuf::from(p),
                None => {
                    let short: String = node_hash.chars().take(8).collect();
                    PathBuf::from(format!("{}_fork_{}.ai", sanitize_identifier(&proj), short))
                }
            };

            let (forked_hdr, target_node) =
                fork_lineage_v45(&src_file, &node_hash, &out_path, &keys)?;

            let rewind_report = if sync_files {
                if let Some(ref dref) = target_node.diff_ref {
                    Some(rewind_workspace_to_diff_ref(
                        &ws_root,
                        dref,
                        &format!("naif fork sync to {}", &hex::encode(target_node.node_hash)[..12]),
                    )?)
                } else {
                    None
                }
            } else {
                None
            };

            if json_mode {
                emit_json(&serde_json::json!({
                    "status": "forked",
                    "out_file": out_path.display().to_string(),
                    "fork_project_uuid": format_uuid(&forked_hdr.project_uuid),
                    "target_node_hash": hex::encode(target_node.node_hash),
                    "dag_nodes_copied": forked_hdr.dag_nodes.len(),
                    "file_sync": rewind_report,
                }))?;
            } else {
                println!(
                    "[+] Forked clean v4.5 lineage '{}' from node {} (UUID: {}, {} DAG nodes)",
                    out_path.display(),
                    &hex::encode(target_node.node_hash)[..12],
                    format_uuid(&forked_hdr.project_uuid),
                    forked_hdr.dag_nodes.len()
                );
                if let Some(ref rw) = rewind_report {
                    println!(
                        "[+] Synced workspace files to diff_ref {} (restored: {}, removed: {}, auto-stash: {})",
                        &hex::encode(rw.target_diff_ref)[..12],
                        rw.restored_files.len(),
                        rw.removed_files.len(),
                        rw.auto_stash_ref
                            .map(|h| hex::encode(h)[..12].to_string())
                            .unwrap_or_else(|| "clean".to_string())
                    );
                }
            }
        }

        Commands::Larp {
            mission,
            name,
            persona,
            focus,
            context,
            query,
            files,
            blocks,
            no_locked,
            max_context,
            project,
            model,
        } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);
            let main_file = resolve_project_file(&ws_root, &proj);

            let joined_mission = mission.join(" ").trim().to_string();
            let mission_opt = if joined_mission.is_empty() {
                None
            } else {
                Some(joined_mission)
            };

            let target_files: Vec<String> = files
                .map(|f| {
                    f.split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();

            let block_ids: Vec<String> = blocks
                .map(|b| {
                    b.split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();

            let req = LarpSpawnRequest {
                sandbox_id: name,
                mission: mission_opt,
                persona_override: persona,
                focus,
                parent_context: context,
                query,
                block_ids,
                target_files,
                include_locked_rules: !no_locked,
                max_context_blocks: max_context,
            };

            let report = spawn_larp_sandbox(
                &ws_root,
                Some(&main_file),
                &mdl,
                &keys,
                &req,
                None,
            )?;

            if json_mode {
                emit_json(&serde_json::json!({
                    "status": "sandbox_created",
                    "sandbox_id": report.sandbox_id,
                    "sandbox_path": report.sandbox_path,
                    "stability_class": "Ephemeral24h",
                    "ttl_secs": report.ttl_secs,
                    "persona": report.brief.persona,
                    "mission": report.brief.mission,
                    "focus": report.brief.focus,
                    "target_files": report.brief.target_files,
                    "curated_context_count": report.brief.curated_context.len(),
                    "curated_context": report.brief.curated_context,
                    "subagent_prompt": report.brief.subagent_prompt,
                    "node": report.node,
                }))?;
            } else {
                println!(
                    "[+] Spawned /larp sub-agent '{}' [{}] ({} curated parent block(s), expires in 24h)",
                    report.sandbox_id,
                    report.brief.persona.title,
                    report.brief.curated_context.len()
                );
                println!("    Sandbox : {}", report.sandbox_path);
                println!("    Focus   : {}", report.brief.focus);
                println!("\n--- Ready-to-Dispatch Sub-Agent Prompt ---\n{}", report.brief.subagent_prompt);
            }
        }

        Commands::Pr {
            project,
            model,
            action,
        } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);
            let main_file = resolve_project_file(&ws_root, &proj);

            match action.unwrap_or(PrAction::List) {
                PrAction::List => {
                    let list = list_sandboxes(&ws_root, &keys, None)?;
                    if json_mode {
                        emit_json(&list)?;
                    } else if list.is_empty() {
                        println!("[*] No active /larp sandboxes in .aif/sandboxes/");
                    } else {
                        println!("[*] Active Ephemeral24h sandboxes ({}):", list.len());
                        for sb in list {
                            let role_tag = sb
                                .persona_id
                                .as_deref()
                                .map(|p| format!(" [{}]", p))
                                .unwrap_or_default();
                            println!(
                                "  - {}{} | nodes={} | INT16={} | ttl={}s | diff={}",
                                sb.sandbox_id,
                                role_tag,
                                sb.node_count,
                                sb.surviving_int16_count,
                                sb.ttl_remaining_secs,
                                sb.latest_diff_ref
                                    .map(|h| hex::encode(h)[..12].to_string())
                                    .unwrap_or_else(|| "none".to_string())
                            );
                        }
                    }
                }
                PrAction::Inspect { id } => {
                    let insp = inspect_sandbox(&ws_root, &id, &keys)?;
                    if json_mode {
                        emit_json(&insp)?;
                    } else {
                        println!("=== Sandbox PR Inspect: {} ===", insp.sandbox_id);
                        if let Some(ref brief) = insp.larp_brief {
                            println!("Persona : {} [{}]", brief.persona.title, brief.persona.id);
                            println!("Mission : {}", brief.mission);
                            println!("Focus   : {}", brief.focus);
                            println!("Curated : {} parent context slice(s)", brief.curated_context.len());
                        }
                        println!("Surviving INT16_CORE memories: {}", insp.surviving_memories.len());
                        for m in &insp.surviving_memories {
                            println!("  [{}] ({:.2}) {}: {}", m.block_id, m.importance, m.summary, m.text);
                        }
                        if !insp.text_diffs.is_empty() {
                            println!("\n--- Linked Workspace Text Diffs ---");
                            for (path, diff) in &insp.text_diffs {
                                println!("File: {}\n{}", path, diff);
                            }
                        }
                        if !insp.binary_changes.is_empty() {
                            println!("\n--- Linked Binary Document Changes ---");
                            for bc in &insp.binary_changes {
                                println!("  [{}] {} ({} bytes)", bc.status, bc.rel_path, bc.size);
                            }
                        }
                    }
                }
                PrAction::Merge {
                    id,
                    blocks,
                    apply_diff,
                } => {
                    let filter: Option<Vec<String>> = blocks.map(|b| {
                        b.split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect()
                    });
                    let report = merge_sandbox(
                        &ws_root,
                        &main_file,
                        &id,
                        &keys,
                        &mdl,
                        filter.as_deref(),
                        apply_diff,
                    )?;
                    if json_mode {
                        emit_json(&report)?;
                    } else {
                        println!(
                            "[+] Merged sandbox '{}' into '{}' -> node {} (merge_parent={})",
                            report.sandbox_id,
                            main_file.display(),
                            &hex::encode(report.merged_node.node_hash)[..12],
                            report
                                .merged_node
                                .merge_parent_hash
                                .map(|h| hex::encode(h)[..12].to_string())
                                .unwrap_or_else(|| "none".to_string())
                        );
                    }
                }
                PrAction::Drop { id } => {
                    let removed = drop_sandbox(&ws_root, &id)?;
                    if json_mode {
                        emit_json(&serde_json::json!({
                            "status": "dropped",
                            "sandbox_id": id,
                            "removed_path": removed.display().to_string(),
                        }))?;
                    } else {
                        println!("[+] Dropped sandbox '{}' ({})", id, removed.display());
                    }
                }
            }
        }

        Commands::Blame {
            query,
            project,
            model,
            revert,
        } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);
            let file_path = resolve_project_file(&ws_root, &proj);

            if let Some(revert_prefix) = revert {
                let (hdr, _, _) = read_or_migrate_v45(&file_path, &keys)?;
                let target_node = hdr
                    .find_node(&revert_prefix)
                    .ok_or_else(|| {
                        AifError::NotFound(format!("Node '{}' not found for revert", revert_prefix))
                    })?
                    .clone();

                // Surgically roll back to parent node's diff_ref (undoing target_node),
                // or target_node's own diff_ref if it is genesis.
                let restore_diff_ref = target_node
                    .parent_hash
                    .and_then(|ph| hdr.dag_nodes.iter().find(|n| n.node_hash == ph))
                    .and_then(|parent| parent.diff_ref)
                    .or(target_node.diff_ref)
                    .ok_or_else(|| {
                        AifError::NotFound(
                            "Neither target node nor its parent has an associated diff_ref sidecar".into(),
                        )
                    })?;

                let rewind = rewind_workspace_to_diff_ref(
                    &ws_root,
                    &restore_diff_ref,
                    &format!("blame revert {}", &hex::encode(target_node.node_hash)[..12]),
                )?;

                let revert_node = append_checkpoint_v45(
                    &file_path,
                    &keys,
                    &mdl,
                    &format!("Reverted node {}", &hex::encode(target_node.node_hash)[..12]),
                    Some(&format!(
                        "Surgical blame revert of node {} (restored diff_ref {}, auto_stash {:?})",
                        hex::encode(target_node.node_hash),
                        hex::encode(restore_diff_ref),
                        rewind.auto_stash_ref.map(hex::encode)
                    )),
                    0.90,
                    vec!["revert".to_string()],
                    Some(restore_diff_ref),
                    None,
                    StabilityClass::Standard,
                    None,
                )?;

                if json_mode {
                    emit_json(&serde_json::json!({
                        "status": "reverted",
                        "reverted_node_hash": hex::encode(target_node.node_hash),
                        "revert_audit_node": revert_node,
                        "rewind": rewind,
                    }))?;
                } else {
                    println!(
                        "[+] Reverted node {} -> restored diff_ref {} (auto-stash: {})",
                        &hex::encode(target_node.node_hash)[..12],
                        &hex::encode(restore_diff_ref)[..12],
                        rewind
                            .auto_stash_ref
                            .map(|h| hex::encode(h)[..12].to_string())
                            .unwrap_or_else(|| "clean".to_string())
                    );
                }
                return Ok(());
            }

            // Walk DAG for both memory matches AND sidecar file path matches
            let mut matches = blame_dag_v45(&file_path, &query, &keys)?;
            let (hdr, _, _) = read_or_migrate_v45(&file_path, &keys)?;
            let q_lower = query.to_lowercase();
            let mut seen: std::collections::BTreeSet<[u8; 32]> =
                matches.iter().map(|n| n.node_hash).collect();

            for node in hdr.dag_nodes.iter().rev() {
                if seen.contains(&node.node_hash) {
                    continue;
                }
                if let Some(ref dref) = node.diff_ref {
                    if let Ok(bundle) = load_snapshot_bundle(&ws_root, dref) {
                        let path_hit = bundle
                            .text_diffs
                            .keys()
                            .any(|p| p.to_lowercase().contains(&q_lower))
                            || bundle
                                .binary_changes
                                .iter()
                                .any(|b| b.rel_path.to_lowercase().contains(&q_lower))
                            || bundle
                                .entries
                                .keys()
                                .any(|p| p.to_lowercase().contains(&q_lower));
                        if path_hit {
                            seen.insert(node.node_hash);
                            matches.push(node.clone());
                        }
                    }
                }
            }

            if json_mode {
                emit_json(&serde_json::json!({
                    "query": query,
                    "matches": matches,
                }))?;
            } else if matches.is_empty() {
                println!("[*] No causal DAG nodes matched '{}'.", query);
            } else {
                println!("[*] Causal Lineage Blame for '{}' ({} matches):", query, matches.len());
                for n in matches {
                    println!(
                        "  {} | {:?} | model={} | ts={} | diff={} | {}",
                        &hex::encode(n.node_hash)[..12],
                        n.stability_class,
                        n.model_slug,
                        n.created_at_utc,
                        n.diff_ref
                            .map(|h| hex::encode(h)[..12].to_string())
                            .unwrap_or_else(|| "none".to_string()),
                        n.summary
                    );
                }
            }
        }

        Commands::Bridge {
            query,
            project,
            model,
            reindex,
            action,
        } => {
            let proj = project.clone().unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let file_path = resolve_project_file(&ws_root, &proj);

            if let Some(act) = action {
                let key = load_or_create_key(&proj, &mdl)?;
                let keys = derive_keys(&key);

                match act {
                    BridgeAction::Link {
                        source_project,
                        node_hash,
                        bridge_type,
                        coupling,
                        with_diff,
                    } => {
                        let btype = BridgeType::parse(&bridge_type)
                            .map_err(|e| AifError::Format(e))?;
                        let idx = load_bridges_index(&idx_path)?;
                        let src_entry = resolve_project_in_index(&idx, &source_project)
                            .ok_or_else(|| {
                                AifError::NotFound(format!(
                                    "Source project '{}' not found in {}",
                                    source_project,
                                    idx_path.display()
                                ))
                            })?;
                        let src_key =
                            load_or_create_key(&src_entry.project_id, &src_entry.model_id)?;

                        let (bridge_rec, _subkey, capsule_path) = export_and_link_bridge_v2(
                            &aif_home,
                            &idx_path,
                            Path::new(&src_entry.workspace_dir),
                            Path::new(&src_entry.aif_file_path),
                            &src_key,
                            &node_hash,
                            &file_path,
                            &keys,
                            btype,
                            coupling,
                            with_diff,
                        )?;

                        if json_mode {
                            emit_json(&serde_json::json!({
                                "status": "linked",
                                "bridge": bridge_rec,
                                "capsule_path": capsule_path.display().to_string(),
                            }))?;
                        } else {
                            println!(
                                "[+] Linked Bridge Nexus v2 '{}' -> project {} node {} ({:?}, coupling={})",
                                bridge_rec.bridge_id,
                                format_uuid(&bridge_rec.target_project_uuid),
                                &hex::encode(bridge_rec.target_node_hash)[..12],
                                bridge_rec.bridge_type,
                                bridge_rec.coupling_strength
                            );
                        }
                    }
                    BridgeAction::List => {
                        let idx = load_bridges_index(&idx_path)?;
                        let local_bridges = if file_path.exists() {
                            read_header_v45(&file_path, &keys)
                                .map(|(h, _)| h.bridges)
                                .unwrap_or_default()
                        } else {
                            Vec::new()
                        };

                        if json_mode {
                            emit_json(&serde_json::json!({
                                "local_bridges": local_bridges,
                                "registered_projects": idx.projects.values().collect::<Vec<_>>(),
                            }))?;
                        } else {
                            println!("[*] Outgoing Bridges ({}):", local_bridges.len());
                            for b in &local_bridges {
                                println!(
                                    "  - {} | target_uuid={} | node={} | {:?} | coupling={} | diff={}",
                                    b.bridge_id,
                                    format_uuid(&b.target_project_uuid),
                                    &hex::encode(b.target_node_hash)[..12],
                                    b.bridge_type,
                                    b.coupling_strength,
                                    b.include_diff_ref
                                );
                            }
                            println!("[*] Registered Projects in {} ({}):", idx_path.display(), idx.projects.len());
                            for p in idx.projects.values() {
                                println!("  - {} ({}) -> {}", p.project_id, format_uuid(&p.project_uuid), p.workspace_dir);
                            }
                        }
                    }
                    BridgeAction::Heat => {
                        let heat = inspect_bridge_heat(&idx_path, &file_path, &keys, None)?;
                        if json_mode {
                            emit_json(&heat)?;
                        } else {
                            println!("[*] Bridge Tidal Heating Status ({}):", heat.len());
                            for h in heat {
                                println!(
                                    "  - {} | active={} | coupling={} | last_heat={:?} | path={:?}",
                                    h.bridge_id,
                                    h.tidal_active,
                                    h.coupling_strength,
                                    h.last_tidal_heat_utc,
                                    h.target_resolved_path
                                );
                            }
                        }
                    }
                    BridgeAction::Prune => {
                        let pruned = prune_dead_bridges(&aif_home, &idx_path, &file_path, &keys)?;
                        if json_mode {
                            emit_json(&serde_json::json!({
                                "status": "pruned",
                                "removed_bridge_ids": pruned,
                            }))?;
                        } else {
                            println!("[+] Pruned {} dead bridge(s).", pruned.len());
                        }
                    }
                }
                return Ok(());
            }

            // Legacy v4 bridge query / reindex fallback
            let legacy_bridge_path = get_bridge_path();
            if reindex {
                let key = load_or_create_key(&proj, &mdl)?;
                let keys = derive_keys(&key);
                if file_path.exists() {
                    if let Ok((hdr, _)) = read_header_v45(&file_path, &keys) {
                        register_project_uuid(
                            &idx_path,
                            &hdr.project_uuid,
                            &proj,
                            &mdl,
                            &ws_root,
                            &file_path,
                        )?;
                    } else {
                        register_project_in_bridge(&legacy_bridge_path, &proj, &mdl, &file_path, &keys)?;
                    }
                }
                if json_mode {
                    emit_json(&serde_json::json!({ "status": "reindexed", "project": proj }))?;
                } else {
                    println!("[+] Reindexed project '{}' into bridge nexus.", proj);
                }
                return Ok(());
            }

            let results = query_bridge_unpack(&legacy_bridge_path, query.as_deref(), project.as_deref())?;
            if json_mode {
                emit_json(&results)?;
            } else {
                println!("[*] Bridge Nexus matched {} core blocks:", results.len());
                for (p_id, ptr, val) in results {
                    println!("\nProject: {} | Block: {} (Offset: {}, Size: {})", p_id, ptr.block_id, ptr.offset, ptr.size);
                    println!("Tags: {:?}", ptr.topic_tags);
                    println!("Data: {}", serde_json::to_string_pretty(&val)?);
                }
            }
        }

        Commands::Cherrypick {
            project_uuid,
            node_hash,
            with_diff,
            project,
            model,
        } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);
            let file_path = resolve_project_file(&ws_root, &proj);

            let res = cherrypick_from_bridge(
                &aif_home,
                &idx_path,
                &ws_root,
                &file_path,
                &keys,
                &project_uuid,
                &node_hash,
                with_diff,
                &mdl,
            )?;

            if json_mode {
                emit_json(&res)?;
            } else {
                println!(
                    "[+] Cherrypicked node {} from {} -> new node {} ({} cluster(s){})",
                    &res.source_node_hash[..12],
                    res.source_project_uuid,
                    &hex::encode(res.grafted_node.node_hash)[..12],
                    res.grafted_block_count,
                    if res.diff_applied.is_some() {
                        ", workspace diff applied"
                    } else {
                        ""
                    }
                );
            }
        }

        Commands::Gc { project, model } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);
            let main_file = resolve_project_file(&ws_root, &proj);

            let swept_sandboxes =
                gc_expired_sandboxes(&ws_root, &keys, chrono::Utc::now().timestamp())?;
            let live_refs = collect_live_diff_refs(&ws_root, &main_file, &keys);
            let swept_objects = gc_unreferenced_sidecar_objects(&ws_root, &live_refs)?;
            let storage_stats = compute_sidecar_storage_stats(&ws_root, &live_refs)?;

            if json_mode {
                emit_json(&serde_json::json!({
                    "status": "gc_complete",
                    "purged_sandboxes": swept_sandboxes.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
                    "purged_sidecar_objects": swept_objects,
                    "sidecar_storage": storage_stats,
                }))?;
            } else {
                println!(
                    "[+] GC complete: purged {} expired sandbox(es) and {} unreferenced sidecar object(s).",
                    swept_sandboxes.len(),
                    swept_objects
                );
                println!(
                    "    Diff store: {} object(s) ({} bytes on disk) | {} delta / {} full entries | {:.1}% space saved",
                    storage_stats.unique_objects_on_disk,
                    storage_stats.total_disk_bytes,
                    storage_stats.delta_entries,
                    storage_stats.full_entries,
                    storage_stats.savings_pct
                );
            }
        }

        Commands::Update {
            check,
            migrate_only,
            skip_binary,
            skip_migrate,
            repo,
            branch,
        } => {
            let opts = UpdateOptions {
                repo,
                branch,
                check_only: check,
                migrate_only,
                skip_binary,
                skip_migrate,
                sync_repo: true,
            };
            let report = run_update(&ws_root, &idx_path, &config.default_model, &opts);

            if json_mode {
                emit_json(&report)?;
            } else {
                println!(
                    "[*] AIF Updater (current: v{} | repo: {})",
                    report.current_version, report.repo
                );
                if let Some(ref rel) = report.latest_release {
                    println!(
                        "  Latest release: {} ({})",
                        rel.tag_name,
                        if rel.html_url.is_empty() {
                            "github"
                        } else {
                            &rel.html_url
                        }
                    );
                }
                if let Some(ref c) = report.latest_commit {
                    println!("  Latest commit : {} — {}", c.short_sha, c.message);
                }
                println!("  Status        : {}", report.binary_action_note);
                println!(
                    "[*] Database migrations ({} checked: {} migrated, {} already latest):",
                    report.migrations.len(),
                    report.migrated_count,
                    report.already_latest_count
                );
                for m in &report.migrations {
                    println!(
                        "  - [{}] {} ({} -> {}){}",
                        m.status,
                        m.file_path,
                        m.previous_format,
                        m.new_format,
                        m.note
                            .as_ref()
                            .map(|n| format!(" | {}", n))
                            .unwrap_or_default()
                    );
                }
            }
        }

        Commands::Note {
            project,
            model,
            importance,
            bits,
            summary,
            content,
            tags,
        } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);
            let _ = ensure_project_tier_dirs(&ws_root, &proj, &config.custom_tiers);
            let file_path = resolve_project_file(&ws_root, &proj);

            let topic_tags: Vec<String> = tags
                .map(|t| {
                    t.split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();

            let node = append_checkpoint_v45_with_bits(
                &file_path,
                &keys,
                &mdl,
                &summary,
                content.as_deref(),
                importance,
                topic_tags.clone(),
                None,
                None,
                StabilityClass::Standard,
                None,
                bits,
            )?;

            let mut tier_folder = tier_folder_name(
                bits.map(|b| b.clamp(1, 16))
                    .unwrap_or_else(|| pick_tier_bits_for_importance(importance, &config.custom_tiers)),
                false,
            );
            if let Ok((hdr, _)) = read_header_v45(&file_path, &keys) {
                let effective_bits = bits
                    .map(|b| b.clamp(1, 16))
                    .unwrap_or_else(|| pick_tier_bits_for_importance(importance, &hdr.custom_tiers));
                tier_folder = tier_folder_name(effective_bits, false);
                let short_id = &hex::encode(node.node_hash)[..12];
                let raw_text = content.as_deref().unwrap_or(&summary);
                let chat_payload = serde_json::json!({
                    "node_hash": hex::encode(node.node_hash),
                    "project_id": proj,
                    "model": mdl,
                    "tier": tier_folder,
                    "bit_depth": effective_bits,
                    "importance": importance,
                    "summary": summary,
                    "text": quantize_text_for_bits(raw_text, effective_bits),
                    "tags": topic_tags,
                    "created_at_utc": node.created_at_utc,
                });
                let _ = sync_chat_into_tier_folder(
                    &ws_root,
                    &proj,
                    short_id,
                    effective_bits,
                    false,
                    &chat_payload,
                );
                let _ = register_project_uuid(
                    &idx_path,
                    &hdr.project_uuid,
                    &proj,
                    &mdl,
                    &ws_root,
                    &file_path,
                );
            }

            if json_mode {
                emit_json(&serde_json::json!({
                    "status": "ok",
                    "tier_folder": tier_folder,
                    "node": node,
                }))?;
            } else {
                println!(
                    "[+] Note saved as DAG node {} in folder '{}/' (importance: {:.2})",
                    &hex::encode(node.node_hash)[..12],
                    tier_folder,
                    importance
                );
            }
        }

        Commands::Recall {
            path,
            project,
            model,
            sandbox,
            core_and_bridge,
            vars,
            block,
            query,
            header,
            all: _,
        } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);

            // Lightweight auto-sweep of expired 24h sandboxes on recall
            let _ = gc_expired_sandboxes(&ws_root, &keys, chrono::Utc::now().timestamp());

            // Sub-agent isolated recall mode: load ONLY the parent-curated /larp sandbox brief + checkpoints
            if let Some(ref sb_id) = sandbox {
                let sb_path = sandbox_file_path(&ws_root, sb_id);
                if !sb_path.exists() {
                    return Err(AifError::NotFound(format!(
                        "Sandbox '{}' not found at {}",
                        sb_id,
                        sb_path.display()
                    ))
                    .into());
                }
                let insp = inspect_sandbox(&ws_root, sb_id, &keys)?;
                if json_mode {
                    emit_json(&serde_json::json!({
                        "sandbox_id": insp.sandbox_id,
                        "isolated": true,
                        "larp_brief": insp.larp_brief,
                        "surviving_memories": insp.surviving_memories,
                        "head_node_hash": insp.head_node_hash.map(hex::encode),
                    }))?;
                } else if let Some(ref brief) = insp.larp_brief {
                    println!("{}", brief.subagent_prompt);
                    let extra: Vec<_> = insp
                        .surviving_memories
                        .iter()
                        .filter(|m| m.block_id != "larp_brief")
                        .collect();
                    if !extra.is_empty() {
                        println!("--- Sandbox Findings ({}) ---", extra.len());
                        for m in extra {
                            println!("  [{}] {}: {}", m.block_id, m.summary, m.text);
                        }
                    }
                } else {
                    println!("=== Isolated Sandbox Recall: {} ===", insp.sandbox_id);
                    for m in &insp.surviving_memories {
                        println!("  [{}] {}: {}", m.block_id, m.summary, m.text);
                    }
                }
                return Ok(());
            }

            let file_path = path
                .map(PathBuf::from)
                .unwrap_or_else(|| resolve_project_file(&ws_root, &proj));

            if !file_path.exists() {
                if core_and_bridge {
                    if json_mode {
                        emit_json(&serde_json::json!({ "core_blocks": [], "bridges": [] }))?;
                    } else {
                        println!("[*] No project file '{}' found yet. Run `aif init` first.", file_path.display());
                    }
                    return Ok(());
                }
                return Err(AifError::NotFound(format!(
                    "Target file '{}' does not exist.",
                    file_path.display()
                ))
                .into());
            }

            let magic = detect_file_magic(&file_path)?;
            if magic == *MAGIC_V45 {
                if header {
                    let (hdr, _) = read_header_v45(&file_path, &keys)?;
                    emit_json(&hdr)?;
                    return Ok(());
                }
                if let Some(target_block) = block {
                    let (val, entry) = read_block_v45(&file_path, &target_block, &keys)?;
                    if json_mode {
                        emit_json(&serde_json::json!({ "block_id": target_block, "entry": entry, "data": val }))?;
                    } else {
                        println!(
                            "[+] Block '{}' [{}] ({:?}, Score: {:.2}):",
                            target_block,
                            entry.ring.as_str(),
                            entry.stability_class,
                            entry.importance
                        );
                        println!("{}", serde_json::to_string_pretty(&val)?);
                    }
                    return Ok(());
                }

                let (hdr, blocks) = read_all_blocks_v45(&file_path, &keys)?;
                let mut matched = Vec::new();
                for (b_id, (val, entry)) in blocks {
                    if core_and_bridge && entry.ring != OrbitalRing::Int16Core {
                        continue;
                    }
                    if vars && b_id != "vars" {
                        continue;
                    }
                    if let Some(ref q) = query {
                        let q_lower = q.to_lowercase();
                        let matches_tag = entry
                            .topic_tags
                            .iter()
                            .any(|t| t.to_lowercase().contains(&q_lower));
                        let matches_text = val.to_string().to_lowercase().contains(&q_lower);
                        if !matches_tag && !matches_text {
                            continue;
                        }
                    }
                    matched.push(serde_json::json!({
                        "block_id": b_id,
                        "ring": entry.ring.as_str(),
                        "stability_class": entry.stability_class,
                        "importance": entry.importance,
                        "data": val,
                    }));
                }

                if json_mode {
                    emit_json(&serde_json::json!({
                        "project_id": hdr.project_id,
                        "project_uuid": format_uuid(&hdr.project_uuid),
                        "head_node_hash": hdr.head_node_hash.map(hex::encode),
                        "blocks": matched,
                        "bridges": hdr.bridges,
                    }))?;
                } else {
                    println!(
                        "=== [AIF v4.5 Recall: {} | UUID: {} | DAG nodes: {}] ===",
                        hdr.project_id,
                        format_uuid(&hdr.project_uuid),
                        hdr.dag_nodes.len()
                    );
                    for item in &matched {
                        println!(
                            "\n[{}] Block '{}' ({:?}, Score: {}):",
                            item["ring"].as_str().unwrap_or(""),
                            item["block_id"].as_str().unwrap_or(""),
                            item["stability_class"],
                            item["importance"]
                        );
                        println!("{}", serde_json::to_string_pretty(&item["data"])?);
                    }
                    if core_and_bridge && !hdr.bridges.is_empty() {
                        println!("\n[*] Active Cross-Project Bridges: {}", hdr.bridges.len());
                        for b in &hdr.bridges {
                            println!(
                                "  -> {} (uuid={}, node={}, {:?})",
                                b.bridge_id,
                                format_uuid(&b.target_project_uuid),
                                &hex::encode(b.target_node_hash)[..12],
                                b.bridge_type
                            );
                        }
                    }
                }
                return Ok(());
            }

            // Legacy v3/v4 recall path
            let (hdr, blocks) = read_all_blocks(&file_path, &keys)?;
            if header {
                emit_json(&hdr)?;
                return Ok(());
            }
            for (b_id, (val, entry)) in blocks {
                if core_and_bridge && entry.ring != OrbitalRing::Int16Core {
                    continue;
                }
                if vars && b_id != "vars" {
                    continue;
                }
                println!("[{}] Block '{}' (Score: {:.2}):", entry.ring.as_str(), b_id, entry.importance);
                println!("{}", serde_json::to_string_pretty(&val)?);
            }
        }

        Commands::Scratch { text } => {
            let p = write_scratch(&text)?;
            if json_mode {
                emit_json(&serde_json::json!({
                    "status": "scratch_written",
                    "path": p.display().to_string(),
                }))?;
            } else {
                println!("[+] Scratch buffer written to '{}': \"{}\"", p.display(), text);
            }
        }

        Commands::Reweight {
            project,
            model,
            block,
            importance,
        } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let file_path = resolve_project_file(&ws_root, &proj);
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);

            if detect_file_magic(&file_path)? == *MAGIC_V45 {
                let updated = mutate_block_v45(&file_path, &block, None, Some(importance), &keys)?;
                if json_mode {
                    emit_json(&updated)?;
                } else {
                    println!(
                        "[+] Reweighted block '{}' to {:.2} ({}) in '{}'",
                        block,
                        importance,
                        updated.ring.as_str(),
                        file_path.display()
                    );
                }
            } else {
                reweight_block(&file_path, &block, importance, &keys)?;
                println!(
                    "[+] Reweighted block '{}' to importance {:.2} in '{}'",
                    block,
                    importance,
                    file_path.display()
                );
            }
        }

        Commands::Optimize {
            project,
            model,
            path,
            delta,
            keywords,
        } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let file_path = path
                .map(PathBuf::from)
                .unwrap_or_else(|| resolve_project_file(&ws_root, &proj));
            if !file_path.exists() {
                return Err(AifError::NotFound(format!(
                    "Target file '{}' does not exist.",
                    file_path.display()
                ))
                .into());
            }
            let key = load_or_create_key(&proj, &mdl)?;
            let keys = derive_keys(&key);
            let kw_vec: Vec<String> = keywords
                .map(|k| {
                    k.split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();

            if detect_file_magic(&file_path)? == *MAGIC_V45 {
                let _ = sync_tidal_heating_to_project(&idx_path, &file_path, &keys);
                let report = apply_thermodynamic_decay(
                    &file_path,
                    &keys,
                    chrono::Utc::now().timestamp(),
                    &kw_vec,
                )?;
                if json_mode {
                    emit_json(&report)?;
                } else {
                    println!(
                        "[+] Thermodynamic decay complete: TV preserved={}, tidal protected={}, pruned={}",
                        report.tv_preserved_count,
                        report.tidal_protected_count,
                        report.pruned_block_ids.len()
                    );
                }
            } else {
                let changed = optimize_file(&file_path, &keys, delta, &kw_vec)?;
                if json_mode {
                    emit_json(&serde_json::json!({ "modified": changed }))?;
                } else {
                    println!(
                        "[+] Optimization finished for '{}'. State modified: {}",
                        file_path.display(),
                        changed
                    );
                }
            }
        }

        Commands::List { global } => {
            use std::collections::BTreeSet;
            let idx = load_bridges_index(&idx_path).ok();
            let ws_canon = std::fs::canonicalize(&ws_root).unwrap_or_else(|_| ws_root.clone());

            let format_magic = |p: &Path| -> Option<String> {
                detect_file_magic(p).ok().map(|m| {
                    if m == *MAGIC_V45 {
                        "v4.5 (0x0405)".to_string()
                    } else if m == *MAGIC_V4 {
                        "v4.1 (AIF4)".to_string()
                    } else if m == *MAGIC_V3 {
                        "v3 (AIF3)".to_string()
                    } else {
                        format!("unknown ({:?})", m)
                    }
                })
            };

            let mut seen_paths: BTreeSet<PathBuf> = BTreeSet::new();
            let mut items: Vec<serde_json::Value> = Vec::new();

            if let Some(ref index) = idx {
                for entry in index.projects.values() {
                    let entry_ws = PathBuf::from(&entry.workspace_dir);
                    let entry_ws_canon = std::fs::canonicalize(&entry_ws).unwrap_or(entry_ws);
                    if !global && entry_ws_canon != ws_canon {
                        continue;
                    }
                    let aif_p = PathBuf::from(&entry.aif_file_path);
                    let aif_canon = std::fs::canonicalize(&aif_p).unwrap_or_else(|_| aif_p.clone());
                    seen_paths.insert(aif_canon);
                    let exists = aif_p.exists();
                    let fmt = if exists { format_magic(&aif_p) } else { None };
                    items.push(serde_json::json!({
                        "project_id": entry.project_id,
                        "project_uuid": format_uuid(&entry.project_uuid),
                        "model_id": entry.model_id,
                        "workspace_dir": entry.workspace_dir,
                        "aif_file_path": entry.aif_file_path,
                        "exists": exists,
                        "format_version": fmt,
                    }));
                }
            }

            let mut scan_dirs: Vec<(PathBuf, PathBuf)> = Vec::new();
            if global {
                let global_projects = aif_home.join("projects");
                if let Ok(entries) = std::fs::read_dir(&global_projects) {
                    for ent in entries.flatten() {
                        if ent.path().is_dir() {
                            scan_dirs.push((ent.path(), aif_home.clone()));
                        }
                    }
                }
            } else {
                scan_dirs.push((ws_root.clone(), ws_root.clone()));
                let local_projects = ws_root.join(".aif").join("projects");
                if let Ok(entries) = std::fs::read_dir(&local_projects) {
                    for ent in entries.flatten() {
                        if ent.path().is_dir() {
                            scan_dirs.push((ent.path(), ws_root.clone()));
                        }
                    }
                }
            }

            for (dir, base_ws) in scan_dirs {
                if let Ok(entries) = std::fs::read_dir(&dir) {
                    for ent in entries.flatten() {
                        let p = ent.path();
                        if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("ai") {
                            let canon = std::fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
                            if seen_paths.insert(canon) {
                                let proj_id = p
                                    .file_stem()
                                    .map(|s| s.to_string_lossy().to_string())
                                    .unwrap_or_else(|| config.default_project.clone());
                                let fmt = format_magic(&p);
                                items.push(serde_json::json!({
                                    "project_id": proj_id,
                                    "project_uuid": serde_json::Value::Null,
                                    "model_id": config.default_model,
                                    "workspace_dir": base_ws.display().to_string(),
                                    "aif_file_path": p.display().to_string(),
                                    "exists": true,
                                    "format_version": fmt,
                                }));
                            }
                        }
                    }
                }
            }

            if json_mode {
                emit_json(&serde_json::json!({
                    "global": global,
                    "idx_path": idx_path.display().to_string(),
                    "count": items.len(),
                    "projects": items,
                }))?;
            } else if items.is_empty() {
                println!(
                    "No AIF projects found ({}).",
                    if global {
                        idx_path.display().to_string()
                    } else {
                        ws_root.display().to_string()
                    }
                );
            } else {
                println!(
                    "AIF Projects ({}, {} found):",
                    if global { "global registry" } else { "local workspace" },
                    items.len()
                );
                for item in &items {
                    let pid = item["project_id"].as_str().unwrap_or("-");
                    let uuid = item["project_uuid"].as_str().unwrap_or("unregistered");
                    let mdl = item["model_id"].as_str().unwrap_or("-");
                    let ws = item["workspace_dir"].as_str().unwrap_or("-");
                    let aif_p = item["aif_file_path"].as_str().unwrap_or("-");
                    let exists = item["exists"].as_bool().unwrap_or(false);
                    let fmt = item["format_version"].as_str().unwrap_or("unreadable");
                    println!(
                        "  • {} ({}) [model: {}] [{} | {}]\n    ws:  {}\n    aif: {}",
                        pid,
                        uuid,
                        mdl,
                        if exists { "exists" } else { "missing" },
                        fmt,
                        ws,
                        aif_p
                    );
                }
            }
        }

        Commands::Watch { project, model } => {
            let proj = project.unwrap_or_else(|| config.default_project.clone());
            let mdl = model.unwrap_or_else(|| config.default_model.clone());
            let file_path = resolve_project_file(&ws_root, &proj);
            println!(
                "[*] Arming signal trap daemon for project '{}' ({})",
                proj,
                file_path.display()
            );
            install_signal_handler(proj, mdl, file_path);
            println!("[*] Waiting for interrupt signals (Ctrl+C to trigger pause flush)...");
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        }
    }

    Ok(())
}
