use aif::sidecar::*;
use std::path::PathBuf;

fn temp_test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "aif_v45_p2_{}_{}",
        name,
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Generates realistic binary XLSX (PK zip header + binary bytes) and DOCX payloads for non-Git enterprise tests
fn sample_xlsx_v1() -> Vec<u8> {
    let mut v = b"PK\x03\x04\x14\x00\x06\x00\x08\x00\x00\x00!\x00".to_vec();
    v.extend_from_slice(b"xl/worksheets/sheet1.xml\x00Q1_REVENUE=1250000\x00\xFF\xFE\x01\x02");
    for i in 0..4096u32 {
        v.push((i % 251) as u8);
    }
    v
}

fn sample_xlsx_v2() -> Vec<u8> {
    let mut v = b"PK\x03\x04\x14\x00\x06\x00\x08\x00\x00\x00!\x00".to_vec();
    v.extend_from_slice(b"xl/worksheets/sheet1.xml\x00Q1_REVENUE=9999999_MUTATED\x00\xAA\xBB");
    for i in 0..2048u32 {
        v.push(((i * 7) % 251) as u8);
    }
    v
}

#[test]
fn test_phase2_hybrid_text_and_binary_rewind_byte_for_byte_and_auto_stash() {
    let ws = temp_test_dir("rewind_hybrid");
    std::fs::create_dir_all(ws.join("src")).unwrap();
    std::fs::create_dir_all(ws.join("docs")).unwrap();

    // Setup initial Rust + binary XLSX + binary DOCX files
    let rs_path = ws.join("src/engine.rs");
    let rs_v1 = "pub fn compute(x: i32) -> i32 {\n    x * 2\n}\n";
    std::fs::write(&rs_path, rs_v1).unwrap();

    let xlsx_path = ws.join("docs/financials.xlsx");
    let xlsx_v1 = sample_xlsx_v1();
    std::fs::write(&xlsx_path, &xlsx_v1).unwrap();

    let docx_path = ws.join("docs/policy.docx");
    let docx_v1: Vec<u8> = vec![0x50, 0x4B, 0x03, 0x04, 0x00, 0xDE, 0xAD, 0xBE, 0xEF, 0x42];
    std::fs::write(&docx_path, &docx_v1).unwrap();

    // Capture Checkpoint 1
    let (diff_ref_1, bundle_1) = capture_workspace_diff_sidecar(&ws, None).unwrap();
    assert_eq!(bundle_1.entries.len(), 3);
    assert_eq!(bundle_1.entries["src/engine.rs"].kind, SidecarFileKind::Text);
    assert_eq!(bundle_1.entries["docs/financials.xlsx"].kind, SidecarFileKind::Binary);
    assert_eq!(bundle_1.entries["docs/policy.docx"].kind, SidecarFileKind::Binary);

    // Verify exact path layout: .aif/objects/<first_2_hex>/<remaining_62_hex>.zst
    let obj_p = object_path(&ws, &diff_ref_1);
    assert!(obj_p.exists());
    let hex1 = hex::encode(diff_ref_1);
    assert!(obj_p.ends_with(format!(".aif/objects/{}/{}.zst", &hex1[..2], &hex1[2..])));

    // Mutate Rust file, mutate XLSX binary, delete DOCX, and add a new file
    let rs_v2 = "pub fn compute(x: i32) -> i32 {\n    x * 42 + 7\n}\n";
    std::fs::write(&rs_path, rs_v2).unwrap();
    let xlsx_v2 = sample_xlsx_v2();
    std::fs::write(&xlsx_path, &xlsx_v2).unwrap();
    std::fs::remove_file(&docx_path).unwrap();
    let extra_path = ws.join("src/uncommitted_wip.rs");
    std::fs::write(&extra_path, "// precious dirty WIP work\n").unwrap();

    // Capture Checkpoint 2 against Checkpoint 1 to verify unified text diff + binary manifest
    let (_diff_ref_2, bundle_2) = capture_workspace_diff_sidecar(&ws, Some(diff_ref_1)).unwrap();
    let unified = bundle_2.text_diffs.get("src/engine.rs").expect("Expected unified text diff for engine.rs");
    assert!(unified.contains("-    x * 2"));
    assert!(unified.contains("+    x * 42 + 7"));
    assert!(bundle_2.binary_changes.iter().any(|b| b.rel_path == "docs/financials.xlsx" && b.status == "modified"));
    assert!(bundle_2.binary_changes.iter().any(|b| b.rel_path == "docs/policy.docx" && b.status == "deleted"));

    // Make an extra dirty uncommitted edit BEFORE rewinding to Checkpoint 1
    let dirty_edit = "// DIRTY UNCOMMITTED WORK THAT MUST BE AUTO-STASHED\n";
    std::fs::write(&rs_path, dirty_edit).unwrap();

    // Rewind workspace back to Checkpoint 1 via diff_ref_1
    let rewind = rewind_workspace_to_diff_ref(&ws, &diff_ref_1, "test rewind to ckpt 1").unwrap();
    let stash_ref = rewind.auto_stash_ref.expect("Dirty workspace MUST be auto-stashed before rewind");

    // Verify byte-for-byte restoration of Rust, XLSX, DOCX and cleanup of extra file
    assert_eq!(std::fs::read_to_string(&rs_path).unwrap(), rs_v1);
    assert_eq!(std::fs::read(&xlsx_path).unwrap(), xlsx_v1);
    assert_eq!(std::fs::read(&docx_path).unwrap(), docx_v1);
    assert!(!extra_path.exists());

    // Verify auto-stashed dirty work can be recovered byte-for-byte!
    let _recover = rewind_workspace_to_diff_ref(&ws, &stash_ref, "recover stashed work").unwrap();
    assert_eq!(std::fs::read_to_string(&rs_path).unwrap(), dirty_edit);
    assert!(extra_path.exists());

    // Check peak RSS on Linux is well below 50MB (51200 kB)
    #[cfg(target_os = "linux")]
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                let kb: u64 = rest
                    .split_whitespace()
                    .next()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                assert!(kb < 51_200, "Peak RSS {} kB exceeded 50MB constraint!", kb);
            }
        }
    }

    let _ = std::fs::remove_dir_all(ws);
}

#[test]
fn test_phase2_ignore_rules_and_gc() {
    let ws = temp_test_dir("ignore_gc");
    std::fs::write(ws.join(".gitignore"), "dist/\n*.log\n").unwrap();
    std::fs::write(ws.join(".aifignore"), "secrets_local/\n").unwrap();

    std::fs::create_dir_all(ws.join("dist")).unwrap();
    std::fs::create_dir_all(ws.join("target")).unwrap();
    std::fs::create_dir_all(ws.join("node_modules/pkg")).unwrap();
    std::fs::create_dir_all(ws.join("secrets_local")).unwrap();

    std::fs::write(ws.join("dist/bundle.js"), "ignored").unwrap();
    std::fs::write(ws.join("target/debug_bin"), "ignored").unwrap();
    std::fs::write(ws.join("node_modules/pkg/index.js"), "ignored").unwrap();
    std::fs::write(ws.join("secrets_local/token.txt"), "ignored").unwrap();
    std::fs::write(ws.join("debug.log"), "ignored").unwrap();
    std::fs::write(ws.join("main.rs"), "fn main() {}\n").unwrap();

    let (ref1, bundle1) = capture_workspace_diff_sidecar(&ws, None).unwrap();
    assert!(bundle1.entries.contains_key("main.rs"));
    assert!(!bundle1.entries.contains_key("dist/bundle.js"));
    assert!(!bundle1.entries.contains_key("target/debug_bin"));
    assert!(!bundle1.entries.contains_key("node_modules/pkg/index.js"));
    assert!(!bundle1.entries.contains_key("secrets_local/token.txt"));
    assert!(!bundle1.entries.contains_key("debug.log"));

    // Create an orphaned sidecar snapshot and verify GC sweeps unreferenced objects
    std::fs::write(ws.join("orphan.txt"), "temporary sandbox file").unwrap();
    let (orphan_ref, _) = capture_workspace_diff_sidecar(&ws, None).unwrap();
    assert!(object_path(&ws, &orphan_ref).exists());

    // Keep only ref1 live
    let removed = gc_unreferenced_sidecar_objects(&ws, &[ref1]).unwrap();
    assert!(removed >= 2, "GC should remove orphaned snapshot and its unreferenced blob");
    assert!(object_path(&ws, &ref1).exists());
    assert!(!object_path(&ws, &orphan_ref).exists());

    let _ = std::fs::remove_dir_all(ws);
}
