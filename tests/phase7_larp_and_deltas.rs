use aif::*;
use std::path::{Path, PathBuf};
use std::process::Command;

fn temp_test_dir(label: &str) -> PathBuf {
    let ts = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("aif_v45_p7_{}_{}", label, ts));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_aif_json(cwd: &Path, aif_home: &Path, args: &[&str]) -> serde_json::Value {
    let bin = env!("CARGO_BIN_EXE_aif");
    let output = Command::new(bin)
        .current_dir(cwd)
        .env("AIF_HOME", aif_home)
        .arg("--json")
        .args(args)
        .output()
        .expect("failed to execute aif binary");
    assert!(
        output.status.success(),
        "aif {:?} failed:\nstdout: {}\nstderr: {}",
        args,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("expected valid json output from aif")
}

#[test]
fn test_larp_persona_detection_and_adversarial_reviewer() {
    let adv = resolve_larp_persona("make an adversarial review", None);
    assert_eq!(adv.id, "adversarial-reviewer");
    assert!(adv.title.to_lowercase().contains("adversarial"));
    assert!(adv.attitude.to_lowercase().contains("zero-mercy"));

    // Handles typo "adversial" as well
    let typo = resolve_larp_persona("make an adversial review", None);
    assert_eq!(typo.id, "adversarial-reviewer");

    let sec = resolve_larp_persona("pentest jwt auth endpoints for sqli", None);
    assert_eq!(sec.id, "security-paranoid");

    let perf = resolve_larp_persona("hunt slow allocs and latency spikes", None);
    assert_eq!(perf.id, "perf-maniac");

    let custom = resolve_larp_persona("check copy tone", Some("Grumpy Copy Editor"));
    assert_eq!(custom.title, "Grumpy Copy Editor");
}

#[test]
fn test_larp_parent_curated_context_and_isolated_recall_cli() {
    let root = temp_test_dir("larp_cli");
    let ws = root.join("ws");
    let aif_home = root.join("aif_home");
    std::fs::create_dir_all(&ws).unwrap();
    std::fs::create_dir_all(&aif_home).unwrap();
    std::fs::write(
        ws.join("auth.rs"),
        "pub fn verify(tok: &str) -> bool { !tok.is_empty() }\n",
    )
    .unwrap();
    std::fs::write(ws.join("theme.css"), "body { color: white; }\n").unwrap();

    // Initialize project & create 3 distinct parent memories (one locked rule, one auth note, one unrelated CSS note)
    run_aif_json(&ws, &aif_home, &["init", "--project", "larp_demo"]);
    run_aif_json(
        &ws,
        &aif_home,
        &[
            "checkpoint",
            "--project",
            "larp_demo",
            "-s",
            "Security invariant: never accept empty JWT tokens",
            "-i",
            "0.95",
            "-t",
            "auth,security",
        ],
    );
    run_aif_json(&ws, &aif_home, &["tv", "--project", "larp_demo"]);

    run_aif_json(
        &ws,
        &aif_home,
        &[
            "checkpoint",
            "--project",
            "larp_demo",
            "-s",
            "Auth middleware token expiry check in auth.rs",
            "-i",
            "0.85",
            "-t",
            "auth,jwt",
        ],
    );

    run_aif_json(
        &ws,
        &aif_home,
        &[
            "checkpoint",
            "--project",
            "larp_demo",
            "-s",
            "Unrelated button hover color tweak in theme.css",
            "-i",
            "0.80",
            "-t",
            "css,ui",
        ],
    );

    // Parent spawns an aggressive adversarial reviewer focused ONLY on auth.rs with `--query auth`
    let spawned = run_aif_json(
        &ws,
        &aif_home,
        &[
            "larp",
            "--project",
            "larp_demo",
            "--query",
            "auth",
            "--files",
            "auth.rs",
            "--focus",
            "Only token validation edge cases in auth.rs",
            "--context",
            "Rip apart empty/malformed token handling ruthlessly.",
            "make",
            "an",
            "adversarial",
            "review",
        ],
    );

    assert_eq!(spawned["status"], "sandbox_created");
    assert_eq!(spawned["persona"]["id"], "adversarial-reviewer");
    assert_eq!(
        spawned["focus"],
        "Only token validation edge cases in auth.rs"
    );
    let sb_id = spawned["sandbox_id"].as_str().unwrap().to_string();
    let prompt = spawned["subagent_prompt"].as_str().unwrap();
    assert!(prompt.contains("Ruthless Adversarial Reviewer"));
    assert!(prompt.contains("auth.rs"));
    assert!(prompt.contains("Rip apart empty/malformed token handling"));
    // Unrelated CSS note MUST NOT leak into the sub-agent's curated context!
    assert!(!prompt.contains("button hover color tweak"));

    // Sub-agent recalls strictly from its own sandbox via `aif recall --sandbox <id>`
    let recalled = run_aif_json(
        &ws,
        &aif_home,
        &["recall", "--project", "larp_demo", "--sandbox", &sb_id],
    );
    assert_eq!(recalled["isolated"], true);
    assert_eq!(
        recalled["larp_brief"]["persona"]["id"],
        "adversarial-reviewer"
    );
    let ctx_arr = recalled["larp_brief"]["curated_context"]
        .as_array()
        .unwrap();
    assert!(!ctx_arr.is_empty());
    assert!(ctx_arr
        .iter()
        .all(|c| !c["summary"].as_str().unwrap_or("").contains("theme.css")));

    // TUI `/larp make an adversarial review` also works seamlessly
    let tui_ws = root.join("tui_ws");
    let tui_home = root.join("tui_home");
    std::fs::create_dir_all(&tui_ws).unwrap();
    std::fs::create_dir_all(&tui_home).unwrap();
    let idx = tui_home.join("bridges.idx");
    let keys = derive_keys(&[77u8; 32]);
    let mut app = TuiApp::new(
        tui_ws,
        "larp_tui".to_string(),
        "test-model".to_string(),
        tui_home,
        idx,
        keys,
    )
    .expect("TuiApp::new should succeed");
    app.execute_command("/larp make an adversarial review");
    assert_eq!(app.active_tab, TuiTab::Sandboxes);
    assert!(app
        .sandboxes
        .iter()
        .any(|s| s.persona_id.as_deref() == Some("adversarial-reviewer")));

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_optimized_delta_compressed_code_diffs_and_exact_rewind() {
    let root = temp_test_dir("delta_diffs");
    let ws = root.as_path();
    let src_file = ws.join("engine.rs");

    // Generate a 500-line (~34 KB) realistic source file
    let mut lines_v1: Vec<String> = (0..500)
        .map(|i| {
            format!(
                "pub fn compute_orbital_step_{:03}(x: f64, y: f64) -> f64 {{ (x * {:.4}) + (y * {:.4}) }}\n",
                i,
                (i as f64) * 1.137,
                (i as f64) * 0.719
            )
        })
        .collect();
    let content_v1: String = lines_v1.concat();
    std::fs::write(&src_file, &content_v1).unwrap();

    // Snapshot v1 (full keyframe)
    let (ref_v1, bundle_v1) = capture_workspace_diff_sidecar(ws, None).unwrap();
    let entry_v1 = bundle_v1.entries.get("engine.rs").unwrap();
    assert!(entry_v1.delta_ref.is_none());
    assert_eq!(entry_v1.delta_depth, 0);

    // Mutate just 3 lines in v2
    lines_v1[10] =
        "pub fn compute_orbital_step_010(x: f64, y: f64) -> f64 { x.hypot(y) * 2.0 }\n".to_string();
    lines_v1[250] = "// optimized delta edit v2\n".to_string();
    lines_v1[490] =
        "pub fn compute_orbital_step_490(x: f64, y: f64) -> f64 { x - y }\n".to_string();
    let content_v2: String = lines_v1.concat();
    std::fs::write(&src_file, &content_v2).unwrap();

    // Snapshot v2 (should be delta-encoded!)
    let (ref_v2, bundle_v2) = capture_workspace_diff_sidecar(ws, Some(ref_v1)).unwrap();
    let entry_v2 = bundle_v2.entries.get("engine.rs").unwrap();
    assert!(
        entry_v2.delta_ref.is_some(),
        "expected v2 small edit to be stored as a compact delta object"
    );
    assert_eq!(entry_v2.delta_depth, 1);
    assert!(
        entry_v2.stored_bytes < entry_v1.stored_bytes / 3,
        "expected delta stored_bytes ({}) to be < 1/3 of full zstd blob ({})",
        entry_v2.stored_bytes,
        entry_v1.stored_bytes
    );
    // Confirm NO duplicate full blob was written for v2's blake3 hash
    assert!(!object_path(ws, &entry_v2.blake3).exists());

    // Mutate 2 more lines in v3 (chained delta depth 2!)
    lines_v1[42] = "// chained delta edit v3\n".to_string();
    lines_v1[300] =
        "pub fn compute_orbital_step_300(x: f64, y: f64) -> f64 { x * y + 1.0 }\n".to_string();
    let content_v3: String = lines_v1.concat();
    std::fs::write(&src_file, &content_v3).unwrap();

    let (ref_v3, bundle_v3) = capture_workspace_diff_sidecar(ws, Some(ref_v2)).unwrap();
    let entry_v3 = bundle_v3.entries.get("engine.rs").unwrap();
    assert!(entry_v3.delta_ref.is_some());
    assert_eq!(entry_v3.delta_depth, 2);

    // Rewind across delta chain: v3 -> v1 -> v2 -> v3 and assert exact byte-for-byte match!
    rewind_workspace_to_diff_ref(ws, &ref_v1, "test rewind v1").unwrap();
    assert_eq!(std::fs::read_to_string(&src_file).unwrap(), content_v1);

    rewind_workspace_to_diff_ref(ws, &ref_v2, "test rewind v2").unwrap();
    assert_eq!(std::fs::read_to_string(&src_file).unwrap(), content_v2);

    rewind_workspace_to_diff_ref(ws, &ref_v3, "test rewind v3").unwrap();
    assert_eq!(std::fs::read_to_string(&src_file).unwrap(), content_v3);

    // GC keeping only ref_v3 live MUST preserve delta chain + root base blob!
    let _ = gc_unreferenced_sidecar_objects(ws, &[ref_v3]).unwrap();
    let reconstructed = load_sidecar_file_bytes(ws, entry_v3).unwrap();
    assert_eq!(String::from_utf8(reconstructed).unwrap(), content_v3);

    // Storage stats report real delta compression savings
    let stats = compute_sidecar_storage_stats(ws, &[ref_v3]).unwrap();
    assert!(stats.delta_entries >= 2);
    assert!(
        stats.savings_pct > 50.0,
        "expected >50% savings, got {:.1}%",
        stats.savings_pct
    );

    let _ = std::fs::remove_dir_all(&root);
}
