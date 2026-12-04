use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

fn temp_test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "aif_v45_p4_cli_{}_{}",
        name,
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn run_aif(cwd: &Path, aif_home: &Path, args: &[&str]) -> (bool, String, String) {
    let bin = env!("CARGO_BIN_EXE_aif");
    let out = Command::new(bin)
        .current_dir(cwd)
        .env("AIF_HOME", aif_home)
        .args(args)
        .output()
        .expect("Failed to execute aif binary");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn run_aif_json(cwd: &Path, aif_home: &Path, args: &[&str]) -> Value {
    let mut full_args = args.to_vec();
    full_args.push("--json");
    let (ok, stdout, stderr) = run_aif(cwd, aif_home, &full_args);
    assert!(
        ok,
        "aif {:?} failed!\nstdout:\n{}\nstderr:\n{}",
        full_args, stdout, stderr
    );
    serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("Invalid JSON from aif {:?}: {}\nraw:\n{}", full_args, e, stdout))
}

#[test]
fn test_phase4_cli_end_to_end_pipeline() {
    let root = temp_test_dir("e2e");
    let aif_home = root.join("aif_home");
    let ws1 = root.join("ws_alpha");
    let ws2 = root.join("ws_beta");
    std::fs::create_dir_all(&ws1).unwrap();
    std::fs::create_dir_all(&ws2).unwrap();

    // 0. Version check
    let (ok, ver_out, _) = run_aif(&ws1, &aif_home, &["--version"]);
    assert!(ok);
    assert!(ver_out.contains("4.5.0"), "Expected version 4.5.0, got: {}", ver_out);

    // 1. `aif init`
    let init_res = run_aif_json(
        &ws1,
        &aif_home,
        &["init", "--project", "alpha", "--model", "deepseek-v4.1-flash"],
    );
    assert_eq!(init_res["status"], "ok");
    let alpha_uuid = init_res["project_uuid"].as_str().unwrap().to_string();
    assert!(ws1.join(".aif/projects/alpha/alpha.ai").exists());
    assert!(ws1.join(".aif/projects/alpha/tv").is_dir());
    assert!(ws1.join(".aif/projects/alpha/int16").is_dir());
    assert!(ws1.join(".aif/projects/alpha/int8").is_dir());
    assert!(ws1.join(".aif/projects/alpha/int2").is_dir());
    assert!(ws1.join(".aif/objects").exists());

    // 1b. Customize precision tiers (`int6`, `int5`, `int4`) via `aif tiers --set`
    let tiers_res = run_aif_json(&ws1, &aif_home, &["tiers", "--set", "16,6,5,4,2"]);
    assert_eq!(tiers_res["status"], "ok");
    assert!(ws1.join(".aif/projects/alpha/int6").is_dir());
    assert!(ws1.join(".aif/projects/alpha/int5").is_dir());
    assert!(ws1.join(".aif/projects/alpha/int4").is_dir());

    // 2. Write file v1 & `aif checkpoint`
    let app_rs = ws1.join("app.rs");
    let v1_code = "fn main() { println!(\"v1\"); }\n";
    std::fs::write(&app_rs, v1_code).unwrap();

    let ckpt1 = run_aif_json(
        &ws1,
        &aif_home,
        &[
            "checkpoint",
            "--model",
            "deepseek-v4.1-flash",
            "--summary",
            "Initial v1 engine",
            "--content",
            "Core architecture invariant: deterministic event loop",
        ],
    );
    let node1_hash = ckpt1["node"]["node_hash"].as_str().unwrap().to_string();
    assert!(ckpt1["node"]["diff_ref"].is_string());

    // 2b. Save a custom 4-bit note into `.aif/projects/alpha/int4/`
    let ckpt_int4 = run_aif_json(
        &ws1,
        &aif_home,
        &[
            "note",
            "--bits",
            "4",
            "--summary",
            "Compact 4-bit decision note",
            "--content",
            "Keep cache keys short and predictable.",
        ],
    );
    assert_eq!(ckpt_int4["tier_folder"], "int4");
    let int4_node = ckpt_int4["node"]["node_hash"].as_str().unwrap();
    assert!(ws1
        .join(".aif/projects/alpha/int4")
        .join(format!("{}.aif.json", &int4_node[..12]))
        .exists());

    // 3. `aif larp` -> mutate file v2 -> sandbox checkpoint
    let larp_res = run_aif_json(
        &ws1,
        &aif_home,
        &["larp", "--name", "exp_cache", "--model", "local-7b"],
    );
    assert_eq!(larp_res["stability_class"], "Ephemeral24h");
    assert!(ws1.join(".aif/sandboxes/exp_cache.ai").exists());

    let v2_code = "fn main() { println!(\"v2 with cache\"); }\n";
    std::fs::write(&app_rs, v2_code).unwrap();
    let _sb_ckpt = run_aif_json(
        &ws1,
        &aif_home,
        &[
            "checkpoint",
            "--sandbox",
            "exp_cache",
            "--model",
            "local-7b",
            "--summary",
            "Implemented bounded LRU cache",
        ],
    );

    // 4. `aif pr list` -> `aif pr inspect` -> `aif pr merge`
    let pr_list = run_aif_json(&ws1, &aif_home, &["pr", "list"]);
    assert_eq!(pr_list.as_array().unwrap().len(), 1);
    assert_eq!(pr_list[0]["sandbox_id"], "exp_cache");

    let pr_insp = run_aif_json(&ws1, &aif_home, &["pr", "inspect", "exp_cache"]);
    assert!(!pr_insp["surviving_memories"].as_array().unwrap().is_empty());
    assert!(
        pr_insp["text_diffs"]["app.rs"]
            .as_str()
            .unwrap()
            .contains("+fn main() { println!(\"v2 with cache\"); }")
    );

    let pr_merge = run_aif_json(&ws1, &aif_home, &["pr", "merge", "exp_cache"]);
    let merged_node_hash = pr_merge["merged_node"]["node_hash"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        pr_merge["merged_node"]["merge_parent_hash"].is_string(),
        "Merged node must record merge_parent_hash"
    );
    assert!(
        !ws1.join(".aif/sandboxes/exp_cache.ai").exists(),
        "Merged sandbox must be cleaned up"
    );

    // 5. `aif tv` (collapse merged milestone to True Vacuum)
    let tv_res = run_aif_json(&ws1, &aif_home, &["tv", &merged_node_hash]);
    assert_eq!(tv_res["node"]["stability_class"], "TrueVacuum");
    assert_eq!(tv_res["node"]["gravity_weight"], "INFINITY");
    assert_eq!(tv_res["node"]["decay_rate"], 0.0);

    // Verify Hawking Evaporation rejects without --confirm
    let (evap_no_confirm_ok, _, _) =
        run_aif(&ws1, &aif_home, &["tv", "--evaporate", &merged_node_hash]);
    assert!(!evap_no_confirm_ok, "Evaporation without --confirm MUST fail");

    // 6. `aif naif` fork from node1_hash with `--sync-files` (restores v1_code cleanly!)
    let naif_res = run_aif_json(
        &ws1,
        &aif_home,
        &["naif", &node1_hash[..12], "--out", "fork_v1.ai", "--sync-files"],
    );
    assert_eq!(naif_res["status"], "forked");
    assert!(ws1.join("fork_v1.ai").exists());
    assert_eq!(
        std::fs::read_to_string(&app_rs).unwrap(),
        v1_code,
        "`aif naif --sync-files` must restore workspace to checkpoint v1"
    );
    assert!(
        naif_res["file_sync"]["auto_stash_ref"].is_string(),
        "Dirty/changed workspace must be auto-stashed before sync"
    );

    // 7. `aif blame` for file path & concept
    let blame_res = run_aif_json(&ws1, &aif_home, &["blame", "app.rs"]);
    let blame_matches = blame_res["matches"].as_array().unwrap();
    assert!(
        blame_matches.len() >= 2,
        "Blame must trace both v1 and merged checkpoints touching app.rs"
    );

    // 8. Cross-project CLI Bridge Nexus v2 + Cherrypick (--with-diff) into ws2
    let _init_beta = run_aif_json(
        &ws2,
        &aif_home,
        &["init", "--project", "beta", "--model", "minimax-m3.1-flash"],
    );
    let _ckpt_beta = run_aif_json(
        &ws2,
        &aif_home,
        &["checkpoint", "--summary", "Beta genesis", "--no-diff"],
    );

    let link_res = run_aif_json(
        &ws2,
        &aif_home,
        &[
            "bridge",
            "link",
            &alpha_uuid,
            &merged_node_hash[..12],
            "SharedTruth",
            "--with-diff",
        ],
    );
    assert_eq!(link_res["status"], "linked");
    // Because merged_node_hash is TrueVacuum, coupling strength MUST be INFINITY!
    assert_eq!(link_res["bridge"]["coupling_strength"], "INFINITY");

    let heat_res = run_aif_json(&ws2, &aif_home, &["bridge", "heat"]);
    assert_eq!(heat_res.as_array().unwrap().len(), 1);
    assert_eq!(heat_res[0]["tidal_active"], true);

    let cp_res = run_aif_json(
        &ws2,
        &aif_home,
        &[
            "cherrypick",
            &alpha_uuid,
            &merged_node_hash[..12],
            "--with-diff",
        ],
    );
    assert!(cp_res["diff_applied"].is_object());
    assert_eq!(
        std::fs::read_to_string(ws2.join("app.rs")).unwrap(),
        v2_code,
        "Cherrypick --with-diff must graft merged v2 file into beta workspace"
    );

    // 9. `aif blame --revert` surgical rollback test
    let v3_bad = "fn main() { panic!(\"bad regression\"); }\n";
    std::fs::write(&app_rs, v3_bad).unwrap();
    let bad_ckpt = run_aif_json(
        &ws1,
        &aif_home,
        &["checkpoint", "--summary", "Bad regression turn"],
    );
    let bad_hash = bad_ckpt["node"]["node_hash"].as_str().unwrap().to_string();
    let rev_res = run_aif_json(
        &ws1,
        &aif_home,
        &["blame", "app.rs", "--revert", &bad_hash[..12]],
    );
    assert_eq!(rev_res["status"], "reverted");
    assert_eq!(
        std::fs::read_to_string(&app_rs).unwrap(),
        v2_code,
        "`aif blame --revert` must roll back bad regression turn to parent diff_ref (v2_code)"
    );

    // 10. `aif larp` + `aif pr drop`
    let _drop_sb = run_aif_json(&ws1, &aif_home, &["larp", "--name", "throwaway_exp"]);
    assert!(ws1.join(".aif/sandboxes/throwaway_exp.ai").exists());
    let drop_res = run_aif_json(&ws1, &aif_home, &["pr", "drop", "throwaway_exp"]);
    assert_eq!(drop_res["status"], "dropped");
    assert!(!ws1.join(".aif/sandboxes/throwaway_exp.ai").exists());

    // 11. `aif gc`
    let gc_res = run_aif_json(&ws1, &aif_home, &["gc"]);
    assert_eq!(gc_res["status"], "gc_complete");

    // 12. Recall v4.5 JSON
    let recall_res = run_aif_json(&ws1, &aif_home, &["recall", "--core-and-bridge"]);
    assert!(!recall_res["blocks"].as_array().unwrap().is_empty());

    let _ = std::fs::remove_dir_all(root);
}
