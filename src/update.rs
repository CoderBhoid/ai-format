use crate::bridge_v2::*;
use crate::config::*;
use crate::crypto::*;
use crate::orbital::*;
use crate::sidecar::*;
use crate::v45::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const DEFAULT_GITHUB_REPO: &str = "CoderBhoid/ai-format";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Parsed GitHub release metadata from `/releases/latest`
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub html_url: String,
    pub published_at: Option<String>,
    pub asset_urls: Vec<String>,
}

/// Parsed latest commit metadata from `/commits/<branch>`
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RepoCommitInfo {
    pub sha: String,
    pub short_sha: String,
    pub message: String,
    pub date: Option<String>,
}

/// Migration status for a single discovered `.ai` database file
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DatabaseMigrationItem {
    pub file_path: String,
    pub previous_format: String,
    pub new_format: String,
    pub status: String, // "migrated" | "already_latest" | "skipped" | "error"
    pub backup_path: Option<String>,
    pub note: Option<String>,
}

/// Complete report returned by `aif update`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateReport {
    pub current_version: String,
    pub repo: String,
    pub latest_release: Option<ReleaseInfo>,
    pub latest_commit: Option<RepoCommitInfo>,
    pub update_available: bool,
    pub binary_updated: bool,
    pub repo_files_synced: bool,
    pub binary_action_note: String,
    pub migrations: Vec<DatabaseMigrationItem>,
    pub migrated_count: usize,
    pub already_latest_count: usize,
}

#[derive(Debug, Clone)]
pub struct UpdateOptions {
    pub repo: String,
    pub branch: String,
    pub check_only: bool,
    pub migrate_only: bool,
    pub skip_binary: bool,
    pub skip_migrate: bool,
    pub sync_repo: bool,
}

impl Default for UpdateOptions {
    fn default() -> Self {
        Self {
            repo: DEFAULT_GITHUB_REPO.to_string(),
            branch: "main".to_string(),
            check_only: false,
            migrate_only: false,
            skip_binary: false,
            skip_migrate: false,
            sync_repo: true,
        }
    }
}

/// Compares two semantic version strings (accepts leading `v` and optional `-prerelease`).
/// Returns `Ordering::Greater` if `a > b`.
pub fn compare_semver(a: &str, b: &str) -> std::cmp::Ordering {
    fn parse_core(s: &str) -> ([u64; 3], bool) {
        let trimmed = s.trim().trim_start_matches(['v', 'V']);
        let (core, has_pre) = match trimmed.split_once('-') {
            Some((c, _)) => (c, true),
            None => (trimmed, false),
        };
        let mut nums = [0u64; 3];
        for (i, part) in core.split('.').take(3).enumerate() {
            nums[i] = part.parse::<u64>().unwrap_or(0);
        }
        (nums, has_pre)
    }

    let (va, pre_a) = parse_core(a);
    let (vb, pre_b) = parse_core(b);
    match va.cmp(&vb) {
        std::cmp::Ordering::Equal => {
            // Release (no prerelease suffix) ranks higher than prerelease of same core version
            match (pre_a, pre_b) {
                (false, true) => std::cmp::Ordering::Greater,
                (true, false) => std::cmp::Ordering::Less,
                _ => std::cmp::Ordering::Equal,
            }
        }
        other => other,
    }
}

/// Parses raw JSON returned by GitHub's `/repos/<owner>/<repo>/releases/latest` endpoint.
pub fn parse_github_release_json(raw: &str) -> Result<ReleaseInfo, AifError> {
    let val: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| AifError::Format(format!("Invalid release JSON: {}", e)))?;

    let tag_name = val
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AifError::NotFound("No tag_name in GitHub release payload".into()))?
        .to_string();

    let name = val
        .get("name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(&tag_name)
        .to_string();

    let html_url = val
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();

    let published_at = val
        .get("published_at")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let asset_urls = val
        .get("assets")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|a| a.get("browser_download_url").and_then(|u| u.as_str()))
                .map(|s| s.to_string())
                .collect()
        })
        .unwrap_or_default();

    Ok(ReleaseInfo {
        tag_name,
        name,
        html_url,
        published_at,
        asset_urls,
    })
}

/// Parses raw JSON returned by GitHub's `/repos/<owner>/<repo>/commits/<branch>` endpoint.
pub fn parse_github_commit_json(raw: &str) -> Result<RepoCommitInfo, AifError> {
    let val: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| AifError::Format(format!("Invalid commit JSON: {}", e)))?;

    let sha = val
        .get("sha")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AifError::NotFound("No commit sha in GitHub response".into()))?
        .to_string();

    let short_sha = sha.chars().take(7).collect();
    let message = val
        .get("commit")
        .and_then(|c| c.get("message"))
        .and_then(|m| m.as_str())
        .unwrap_or("")
        .lines()
        .next()
        .unwrap_or("")
        .to_string();

    let date = val
        .get("commit")
        .and_then(|c| c.get("committer"))
        .and_then(|cm| cm.get("date"))
        .and_then(|d| d.as_str())
        .map(|s| s.to_string());

    Ok(RepoCommitInfo {
        sha,
        short_sha,
        message,
        date,
    })
}

/// Minimal zero-bloat HTTPS GET helper delegating to system `curl` (or PowerShell on Windows).
fn http_get_text(url: &str) -> Result<String, AifError> {
    #[cfg(not(target_os = "windows"))]
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "10",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: aif-cli-updater",
            url,
        ])
        .output()
        .map_err(|e| AifError::Io(std::io::Error::new(e.kind(), format!("Failed to invoke curl: {}", e))))?;

    #[cfg(target_os = "windows")]
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "(Invoke-WebRequest -UseBasicParsing -Headers @{{'User-Agent'='aif-cli-updater'}} -Uri '{}' -TimeoutSec 10).Content",
                url
            ),
        ])
        .output()
        .map_err(|e| AifError::Io(std::io::Error::new(e.kind(), format!("Failed to invoke powershell: {}", e))))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AifError::Format(format!(
            "Network request failed for {}: {}",
            url,
            stderr.trim()
        )));
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn fetch_latest_github_release(repo: &str) -> Result<ReleaseInfo, AifError> {
    let url = format!("https://api.github.com/repos/{}/releases/latest", repo);
    let body = http_get_text(&url)?;
    parse_github_release_json(&body)
}

pub fn fetch_latest_github_commit(repo: &str, branch: &str) -> Result<RepoCommitInfo, AifError> {
    let url = format!("https://api.github.com/repos/{}/commits/{}", repo, branch);
    let body = http_get_text(&url)?;
    parse_github_commit_json(&body)
}

/// Checks whether the current directory is a Git checkout of the `ai-format` repo.
fn is_ai_format_git_repo(ws: &Path) -> bool {
    if !ws.join(".git").exists() || !ws.join("Cargo.toml").exists() {
        return false;
    }
    fs::read_to_string(ws.join("Cargo.toml"))
        .map(|s| s.contains("name = \"aif\""))
        .unwrap_or(false)
}

/// Pulls latest GitHub repo file changes when running inside a git checkout of `ai-format`.
fn sync_git_repo_changes(ws: &Path, branch: &str) -> Result<(bool, String), AifError> {
    let fetch = Command::new("git")
        .args(["fetch", "origin", branch])
        .current_dir(ws)
        .output()?;
    if !fetch.status.success() {
        return Ok((
            false,
            format!(
                "git fetch failed: {}",
                String::from_utf8_lossy(&fetch.stderr).trim()
            ),
        ));
    }

    let pull = Command::new("git")
        .args(["pull", "--ff-only", "origin", branch])
        .current_dir(ws)
        .output()?;
    if !pull.status.success() {
        return Ok((
            false,
            format!(
                "git pull --ff-only skipped (local edits or diverged history): {}",
                String::from_utf8_lossy(&pull.stderr).trim()
            ),
        ));
    }

    let out = String::from_utf8_lossy(&pull.stdout).trim().to_string();
    let changed = !out.contains("Already up to date");
    Ok((changed, out))
}

/// Runs the official platform installer script to upgrade the `aif` binary to the latest release.
fn run_release_installer(repo: &str, branch: &str) -> Result<String, AifError> {
    #[cfg(not(target_os = "windows"))]
    {
        let script_url = format!(
            "https://raw.githubusercontent.com/{}/{}/install.sh",
            repo, branch
        );
        let script = http_get_text(&script_url)?;
        let tmp_path = std::env::temp_dir().join(format!(
            "aif_install_{}.sh",
            chrono::Utc::now().timestamp_millis()
        ));
        fs::write(&tmp_path, script)?;
        let output = Command::new("sh").arg(&tmp_path).output()?;
        let _ = fs::remove_file(&tmp_path);
        if !output.status.success() {
            return Err(AifError::Format(format!(
                "Installer failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    #[cfg(target_os = "windows")]
    {
        let script_url = format!(
            "https://raw.githubusercontent.com/{}/{}/install.ps1",
            repo, branch
        );
        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", &format!("irm '{}' | iex", script_url)])
            .output()?;
        if !output.status.success() {
            return Err(AifError::Format(format!(
                "Installer failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}

/// Discovers `.ai` database files in the active workspace and all workspaces registered in `bridges.idx`.
pub fn discover_user_databases(workspace_root: &Path, idx_path: &Path) -> Vec<(PathBuf, String, String)> {
    let mut seen = BTreeSet::new();
    let mut found: Vec<(PathBuf, String, String)> = Vec::new();
    let cfg = load_config();

    // 1. Registered projects from ~/.aif/bridges.idx
    if let Ok(idx) = load_bridges_index(idx_path) {
        for entry in idx.projects.values() {
            let p = PathBuf::from(&entry.aif_file_path);
            let resolved = if p.is_absolute() {
                p
            } else {
                PathBuf::from(&entry.workspace_dir).join(&p)
            };
            if resolved.exists() {
                let canon = fs::canonicalize(&resolved).unwrap_or(resolved.clone());
                if seen.insert(canon) {
                    found.push((resolved, entry.project_id.clone(), entry.model_id.clone()));
                }
            }
        }
    }

    // 2. Direct `.ai` files in current workspace root
    if let Ok(entries) = fs::read_dir(workspace_root) {
        for ent in entries.flatten() {
            let path = ent.path();
            if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("ai") {
                let canon = fs::canonicalize(&path).unwrap_or(path.clone());
                if seen.insert(canon) {
                    let stem = path
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| cfg.default_project.clone());
                    found.push((path, stem, cfg.default_model.clone()));
                }
            }
        }
    }

    found
}

fn format_magic_label(magic: &[u8; 4]) -> String {
    if magic == MAGIC_V45 {
        "v4.5 (0x0405)".to_string()
    } else if magic == MAGIC_V4 {
        "v4.1 (AIF4)".to_string()
    } else if magic == MAGIC_V3 {
        "v3 (AIF3)".to_string()
    } else {
        format!("unknown ({:?})", magic)
    }
}

/// Deterministically migrates all discovered user `.ai` databases to the newest v4.5 (`0x0405`) format,
/// creating a timestamped `.bak` copy before modifying any legacy file.
pub fn migrate_user_databases(
    workspace_root: &Path,
    idx_path: &Path,
    default_model: &str,
    dry_run: bool,
) -> Vec<DatabaseMigrationItem> {
    let databases = discover_user_databases(workspace_root, idx_path);
    let mut results = Vec::new();
    let ts = chrono::Utc::now().timestamp();

    for (db_path, proj_id, model_id) in databases {
        let mdl = if model_id.is_empty() {
            default_model.to_string()
        } else {
            model_id
        };

        let magic = match detect_file_magic(&db_path) {
            Ok(m) => m,
            Err(e) => {
                results.push(DatabaseMigrationItem {
                    file_path: db_path.display().to_string(),
                    previous_format: "unreadable".to_string(),
                    new_format: "unchanged".to_string(),
                    status: "error".to_string(),
                    backup_path: None,
                    note: Some(e.to_string()),
                });
                continue;
            }
        };

        let prev_label = format_magic_label(&magic);
        let in_aif_projects = db_path
            .components()
            .collect::<Vec<_>>()
            .windows(2)
            .any(|w| w[0].as_os_str() == ".aif" && w[1].as_os_str() == "projects");
        let ws_root = if in_aif_projects {
            db_path
                .parent()
                .and_then(|p| p.parent())
                .and_then(|p| p.parent())
                .and_then(|p| p.parent())
                .unwrap_or(workspace_root)
                .to_path_buf()
        } else {
            db_path.parent().unwrap_or(workspace_root).to_path_buf()
        };
        let canonical_path = project_aif_path(&ws_root, &proj_id);
        let needs_relocate = !in_aif_projects && db_path != canonical_path;

        if magic == *MAGIC_V45 {
            if !needs_relocate {
                // Already v4.5 in canonical location — ensure sidecar store & registry entry are up to date
                if !dry_run {
                    let _ = init_sidecar_store(&ws_root);
                    if let Ok(key) = load_or_create_key(&proj_id, &mdl) {
                        let keys = derive_keys(&key);
                        if let Ok((hdr, _)) = read_header_v45(&db_path, &keys) {
                            let _ = register_project_uuid(
                                idx_path,
                                &hdr.project_uuid,
                                &proj_id,
                                &mdl,
                                &ws_root,
                                &db_path,
                            );
                        }
                    }
                }
                results.push(DatabaseMigrationItem {
                    file_path: db_path.display().to_string(),
                    previous_format: prev_label,
                    new_format: "v4.5 (0x0405)".to_string(),
                    status: "already_latest".to_string(),
                    backup_path: None,
                    note: None,
                });
                continue;
            }

            if dry_run {
                results.push(DatabaseMigrationItem {
                    file_path: db_path.display().to_string(),
                    previous_format: prev_label,
                    new_format: "v4.5 (0x0405)".to_string(),
                    status: "skipped".to_string(),
                    backup_path: None,
                    note: Some(
                        "Dry-run / check-only mode: relocation to .aif/projects/ ready to run"
                            .to_string(),
                    ),
                });
                continue;
            }

            let key = match load_or_create_key(&proj_id, &mdl) {
                Ok(k) => k,
                Err(e) => {
                    results.push(DatabaseMigrationItem {
                        file_path: db_path.display().to_string(),
                        previous_format: prev_label,
                        new_format: "unchanged".to_string(),
                        status: "error".to_string(),
                        backup_path: None,
                        note: Some(format!("Key load failed: {}", e)),
                    });
                    continue;
                }
            };
            let keys = derive_keys(&key);

            let backup_path = PathBuf::from(format!("{}.bak.{}", db_path.display(), ts));
            if let Err(e) = fs::copy(&db_path, &backup_path) {
                results.push(DatabaseMigrationItem {
                    file_path: db_path.display().to_string(),
                    previous_format: prev_label,
                    new_format: "unchanged".to_string(),
                    status: "error".to_string(),
                    backup_path: None,
                    note: Some(format!("Backup failed: {}", e)),
                });
                continue;
            }

            let cfg = load_config();
            let _ = ensure_project_tier_dirs(&ws_root, &proj_id, &cfg.custom_tiers);
            let _ = init_sidecar_store(&ws_root);
            if let Some(parent) = canonical_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Err(e) = fs::copy(&db_path, &canonical_path) {
                results.push(DatabaseMigrationItem {
                    file_path: db_path.display().to_string(),
                    previous_format: prev_label,
                    new_format: "unchanged".to_string(),
                    status: "error".to_string(),
                    backup_path: Some(backup_path.display().to_string()),
                    note: Some(format!("Relocation copy failed: {}", e)),
                });
                continue;
            }

            match read_header_v45(&canonical_path, &keys) {
                Ok((hdr, _)) => {
                    let _ = fs::remove_file(&db_path);
                    let _ = register_project_uuid(
                        idx_path,
                        &hdr.project_uuid,
                        &proj_id,
                        &mdl,
                        &ws_root,
                        &canonical_path,
                    );
                    results.push(DatabaseMigrationItem {
                        file_path: canonical_path.display().to_string(),
                        previous_format: prev_label,
                        new_format: "v4.5 (0x0405)".to_string(),
                        status: "migrated".to_string(),
                        backup_path: Some(backup_path.display().to_string()),
                        note: Some(format!(
                            "Relocated to {} ({} DAG node(s), {} block(s))",
                            canonical_path.display(),
                            hdr.dag_nodes.len(),
                            hdr.block_index_map.len()
                        )),
                    });
                }
                Err(e) => {
                    let _ = fs::remove_file(&canonical_path);
                    results.push(DatabaseMigrationItem {
                        file_path: db_path.display().to_string(),
                        previous_format: prev_label,
                        new_format: "unchanged".to_string(),
                        status: "error".to_string(),
                        backup_path: Some(backup_path.display().to_string()),
                        note: Some(format!("Relocation verification failed: {}", e)),
                    });
                }
            }
            continue;
        }

        if dry_run {
            results.push(DatabaseMigrationItem {
                file_path: db_path.display().to_string(),
                previous_format: prev_label,
                new_format: "v4.5 (0x0405)".to_string(),
                status: "skipped".to_string(),
                backup_path: None,
                note: Some("Dry-run / check-only mode: migration ready to run".to_string()),
            });
            continue;
        }

        // Load key & create safety backup before migrating
        let key = match load_or_create_key(&proj_id, &mdl) {
            Ok(k) => k,
            Err(e) => {
                results.push(DatabaseMigrationItem {
                    file_path: db_path.display().to_string(),
                    previous_format: prev_label,
                    new_format: "unchanged".to_string(),
                    status: "error".to_string(),
                    backup_path: None,
                    note: Some(format!("Key load failed: {}", e)),
                });
                continue;
            }
        };
        let keys = derive_keys(&key);

        let backup_path = PathBuf::from(format!("{}.bak.{}", db_path.display(), ts));
        if let Err(e) = fs::copy(&db_path, &backup_path) {
            results.push(DatabaseMigrationItem {
                file_path: db_path.display().to_string(),
                previous_format: prev_label,
                new_format: "unchanged".to_string(),
                status: "error".to_string(),
                backup_path: None,
                note: Some(format!("Backup failed: {}", e)),
            });
            continue;
        }

        let target_path = if needs_relocate {
            let cfg = load_config();
            let _ = ensure_project_tier_dirs(&ws_root, &proj_id, &cfg.custom_tiers);
            let _ = init_sidecar_store(&ws_root);
            if let Some(parent) = canonical_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Err(e) = fs::copy(&db_path, &canonical_path) {
                results.push(DatabaseMigrationItem {
                    file_path: db_path.display().to_string(),
                    previous_format: prev_label,
                    new_format: "unchanged".to_string(),
                    status: "error".to_string(),
                    backup_path: Some(backup_path.display().to_string()),
                    note: Some(format!("Relocation copy failed: {}", e)),
                });
                continue;
            }
            canonical_path.clone()
        } else {
            db_path.clone()
        };

        match read_or_migrate_v45(&target_path, &keys) {
            Ok((hdr, _blocks, _migrated)) => {
                let _ = init_sidecar_store(&ws_root);
                if needs_relocate {
                    let _ = fs::remove_file(&db_path);
                }
                let _ = register_project_uuid(
                    idx_path,
                    &hdr.project_uuid,
                    &proj_id,
                    &mdl,
                    &ws_root,
                    &target_path,
                );
                results.push(DatabaseMigrationItem {
                    file_path: target_path.display().to_string(),
                    previous_format: prev_label,
                    new_format: "v4.5 (0x0405)".to_string(),
                    status: "migrated".to_string(),
                    backup_path: Some(backup_path.display().to_string()),
                    note: Some(format!(
                        "{} ({} DAG node(s), {} block(s))",
                        if needs_relocate {
                            "Upgraded and relocated cleanly"
                        } else {
                            "Upgraded cleanly"
                        },
                        hdr.dag_nodes.len(),
                        hdr.block_index_map.len()
                    )),
                });
            }
            Err(e) => {
                if needs_relocate {
                    let _ = fs::remove_file(&target_path);
                } else {
                    // Restore backup on unexpected migration error
                    let _ = fs::copy(&backup_path, &db_path);
                }
                results.push(DatabaseMigrationItem {
                    file_path: db_path.display().to_string(),
                    previous_format: prev_label,
                    new_format: "unchanged".to_string(),
                    status: "error".to_string(),
                    backup_path: Some(backup_path.display().to_string()),
                    note: Some(format!("Migration failed (backup restored): {}", e)),
                });
            }
        }
    }

    results
}

/// Runs the full `aif update` pipeline:
/// 1. Checks GitHub Releases + latest repo commit (unless `--migrate-only`).
/// 2. Syncs repo changes (if inside a git checkout of `ai-format`) or runs the release installer.
/// 3. Migrates all user `.ai` databases in workspace & `bridges.idx` to v4.5 with `.bak` backups.
pub fn run_update(
    workspace_root: &Path,
    idx_path: &Path,
    default_model: &str,
    opts: &UpdateOptions,
) -> UpdateReport {
    let mut latest_release = None;
    let mut latest_commit = None;
    let mut update_available = false;
    let mut binary_updated = false;
    let mut repo_files_synced = false;
    let mut binary_action_note = String::new();

    if !opts.migrate_only {
        match fetch_latest_github_release(&opts.repo) {
            Ok(rel) => {
                update_available =
                    compare_semver(&rel.tag_name, CURRENT_VERSION) == std::cmp::Ordering::Greater;
                latest_release = Some(rel);
            }
            Err(e) => {
                binary_action_note = format!("Release check skipped ({})", e);
            }
        }

        if let Ok(commit) = fetch_latest_github_commit(&opts.repo, &opts.branch) {
            latest_commit = Some(commit);
        }

        if opts.check_only {
            if binary_action_note.is_empty() {
                binary_action_note = if update_available {
                    format!(
                        "New release {} available (current: v{}). Run `aif update` to install.",
                        latest_release
                            .as_ref()
                            .map(|r| r.tag_name.as_str())
                            .unwrap_or("latest"),
                        CURRENT_VERSION
                    )
                } else {
                    format!("Already on latest release (v{}).", CURRENT_VERSION)
                };
            }
        } else if !opts.skip_binary {
            if opts.sync_repo && is_ai_format_git_repo(workspace_root) {
                match sync_git_repo_changes(workspace_root, &opts.branch) {
                    Ok((changed, msg)) => {
                        repo_files_synced = changed;
                        binary_action_note = if changed {
                            format!("Synced GitHub repo changes ({}). Rebuild with `cargo install --path .`.", msg)
                        } else {
                            format!("GitHub repo already up to date ({}).", msg)
                        };
                    }
                    Err(e) => {
                        binary_action_note = format!("Repo sync failed: {}", e);
                    }
                }
            } else if update_available {
                match run_release_installer(&opts.repo, &opts.branch) {
                    Ok(out) => {
                        binary_updated = true;
                        binary_action_note = if out.is_empty() {
                            "Updated aif binary to latest GitHub release.".to_string()
                        } else {
                            out
                        };
                    }
                    Err(e) => {
                        binary_action_note = format!("Binary upgrade failed: {}", e);
                    }
                }
            } else if binary_action_note.is_empty() {
                binary_action_note = format!("Binary is up to date (v{}).", CURRENT_VERSION);
            }
        } else {
            binary_action_note = "Binary upgrade skipped (--skip-binary).".to_string();
        }
    } else {
        binary_action_note = "Skipped remote check (--migrate-only).".to_string();
    }

    let migrations = if opts.skip_migrate {
        Vec::new()
    } else {
        migrate_user_databases(workspace_root, idx_path, default_model, opts.check_only)
    };

    let migrated_count = migrations.iter().filter(|m| m.status == "migrated").count();
    let already_latest_count = migrations
        .iter()
        .filter(|m| m.status == "already_latest")
        .count();

    UpdateReport {
        current_version: CURRENT_VERSION.to_string(),
        repo: opts.repo.clone(),
        latest_release,
        latest_commit,
        update_available,
        binary_updated,
        repo_files_synced,
        binary_action_note,
        migrations,
        migrated_count,
        already_latest_count,
    }
}
