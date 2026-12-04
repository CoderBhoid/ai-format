use aif::crypto::*;
use aif::orbital::*;
use aif::update::*;
use aif::v45::*;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn unique_test_dir(label: &str) -> PathBuf {
    let ts = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("aif_update_test_{}_{}", label, ts));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn semver_and_github_payload_parsing() {
    assert_eq!(compare_semver("v4.6.0", "4.5.0"), Ordering::Greater);
    assert_eq!(compare_semver("v4.5.0", "4.5.0"), Ordering::Equal);
    assert_eq!(compare_semver("4.4.9", "4.5.0"), Ordering::Less);
    assert_eq!(compare_semver("4.5.0", "4.5.0-rc1"), Ordering::Greater);

    let rel_json = r#"{
        "tag_name": "v4.6.0",
        "name": "AIF v4.6.0",
        "html_url": "https://github.com/CoderBhoid/ai-format/releases/tag/v4.6.0",
        "published_at": "2026-08-01T00:00:00Z",
        "assets": [
            { "browser_download_url": "https://example.com/aif-linux-x86_64.tar.gz" }
        ]
    }"#;
    let rel = parse_github_release_json(rel_json).unwrap();
    assert_eq!(rel.tag_name, "v4.6.0");
    assert_eq!(rel.asset_urls.len(), 1);

    let commit_json = r#"{
        "sha": "1234567890abcdef1234567890abcdef12345678",
        "commit": {
            "message": "feat: add aif update\n\ndetails here",
            "committer": { "date": "2026-08-01T12:00:00Z" }
        }
    }"#;
    let commit = parse_github_commit_json(commit_json).unwrap();
    assert_eq!(commit.short_sha, "1234567");
    assert_eq!(commit.message, "feat: add aif update");
}

#[test]
fn migrate_user_databases_upgrades_v41_with_backup_and_is_idempotent() {
    let ws = unique_test_dir("migrate");
    let home = ws.join("aif_home");
    fs::create_dir_all(&home).unwrap();
    let idx_path = home.join("bridges.idx");

    // Point AIF_HOME to temp dir so key files are isolated
    std::env::set_var("AIF_HOME", &home);

    let proj = "legacy_db";
    let model = "default";
    let key = load_or_create_key(proj, model).unwrap();
    let keys = derive_keys(&key);

    // Create a genuine legacy v4.1 `.ai` file
    let db_path = ws.join(format!("{}.ai", proj));
    let header = AifHeader {
        format_version: "4.1".to_string(),
        project_id: proj.to_string(),
        model_id: model.to_string(),
        global_metadata: serde_json::json!({}),
        block_index_map: BTreeMap::new(),
        graph_links: Vec::new(),
    };
    let mut blocks = BTreeMap::new();
    let entry = BlockEntry {
        ring: OrbitalRing::Int16Core,
        offset: 0,
        size: 0,
        salt: String::new(),
        mac_tag: String::new(),
        importance: 0.92,
        timestamp: chrono::Utc::now().timestamp(),
        topic_tags: vec!["legacy".to_string()],
        metadata: serde_json::json!({"summary": "Important legacy invariant"}),
    };
    blocks.insert(
        "blk_legacy_1".to_string(),
        (
            serde_json::json!({"summary": "Important legacy invariant", "content": "Preserve me across v4.5 update"}),
            entry,
        ),
    );
    write_file_v4(&db_path, header, &blocks, &keys).unwrap();
    assert_eq!(detect_file_magic(&db_path).unwrap(), *MAGIC_V4);

    // 1. Dry-run check mode leaves file untouched
    let dry_items = migrate_user_databases(&ws, &idx_path, model, true);
    assert_eq!(dry_items.len(), 1);
    assert_eq!(dry_items[0].status, "skipped");
    assert_eq!(detect_file_magic(&db_path).unwrap(), *MAGIC_V4);

    // 2. Real update --migrate-only upgrades file to v4.5 with backup
    let opts = UpdateOptions {
        migrate_only: true,
        ..UpdateOptions::default()
    };
    let report = run_update(&ws, &idx_path, model, &opts);
    assert_eq!(report.migrated_count, 1);
    assert_eq!(report.already_latest_count, 0);
    assert_eq!(detect_file_magic(&db_path).unwrap(), *MAGIC_V45);

    let backup_path = report.migrations[0].backup_path.as_ref().unwrap();
    assert!(PathBuf::from(backup_path).exists(), "Timestamped .bak backup must exist");

    // Verify encrypted payload survived migration intact
    let (_hdr, migrated_blocks) = read_all_blocks_v45(&db_path, &keys).unwrap();
    let (val, _) = migrated_blocks.get("blk_legacy_1").unwrap();
    assert_eq!(val["content"], "Preserve me across v4.5 update");

    // 3. Second run is idempotent ("already_latest")
    let report2 = run_update(&ws, &idx_path, model, &opts);
    assert_eq!(report2.migrated_count, 0);
    assert_eq!(report2.already_latest_count, 1);

    // 4. Verify compiled `aif update --migrate-only --json` CLI invocation
    let bin = env!("CARGO_BIN_EXE_aif");
    let out = Command::new(bin)
        .args(["update", "--migrate-only", "--json"])
        .current_dir(&ws)
        .env("AIF_HOME", &home)
        .output()
        .expect("aif binary should execute");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let parsed: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(parsed["already_latest_count"], 1);

    let _ = fs::remove_dir_all(&ws);
}
