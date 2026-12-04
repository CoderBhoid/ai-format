use aif::crypto::*;
use aif::orbital::*;
use aif::v45::*;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn temp_test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "aif_v45_p1_{}_{}",
        name,
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

#[test]
fn test_phase1_v45_dag_header_and_zero_plaintext_leak() {
    let dir = temp_test_dir("dag_header");
    let file_path = dir.join("project.ai");
    let master_key = [42u8; 32];
    let keys = derive_keys(&master_key);

    let secret_payload = "SUPER_SECRET_ENTERPRISE_SCHEMA_DO_NOT_LEAK_998877";
    let diff_ptr = blake3_hash(b"external-sidecar-diff-bundle");

    let node1 = append_checkpoint_v45(
        &file_path,
        &keys,
        "deepseek-v4.1-flash",
        "Genesis architecture checkpoint",
        Some(secret_payload),
        0.9,
        vec!["arch".into()],
        Some(diff_ptr),
        None,
        StabilityClass::Standard,
        Some(1_700_000_000),
    )
    .expect("Failed to append genesis checkpoint");

    assert_eq!(node1.format_version, FORMAT_VERSION_V45);
    assert_eq!(node1.parent_hash, None);
    assert_eq!(node1.merge_parent_hash, None);
    assert_eq!(node1.model_slug, "deepseek-v4.1-flash");
    assert_eq!(node1.diff_ref, Some(diff_ptr));
    assert_eq!(node1.stability_class, StabilityClass::Standard);

    // Second checkpoint links parent_hash -> node1.node_hash
    let node2 = append_checkpoint_v45(
        &file_path,
        &keys,
        "minimax-m3.1-flash",
        "Follow-up turn checkpoint",
        Some("Implemented ChaCha20-Poly1305 AEAD framing."),
        0.8,
        vec!["crypto".into()],
        None,
        None,
        StabilityClass::Standard,
        Some(1_700_000_120),
    )
    .expect("Failed to append second checkpoint");

    assert_eq!(node2.parent_hash, Some(node1.node_hash));
    assert_ne!(node1.node_hash, node2.node_hash);

    // Verify raw disk file contains ZERO plaintext payload leaks
    let raw_bytes = std::fs::read(&file_path).unwrap();
    let raw_lossy = String::from_utf8_lossy(&raw_bytes);
    assert!(
        !raw_lossy.contains(secret_payload),
        "Encrypted .ai file MUST NOT leak plaintext payload to disk!"
    );

    // Verify Partial Envelope Unpacking decrypts the exact secret payload
    let (val, entry) = read_block_v45(&file_path, &node1.block_ids[0], &keys).unwrap();
    assert_eq!(val["text"].as_str().unwrap(), secret_payload);
    assert_eq!(entry.node_hash, Some(node1.node_hash));

    // Verify wrong key fails authentication
    let wrong_keys = derive_keys(&[99u8; 32]);
    assert!(read_block_v45(&file_path, &node1.block_ids[0], &wrong_keys).is_err());

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn test_phase1_v41_to_v45_deterministic_migration() {
    let dir = temp_test_dir("migration");
    let file_path = dir.join("legacy_v41.ai");
    let master_key = [55u8; 32];
    let keys = derive_keys(&master_key);

    // Write a legacy v4.1 file with MAGIC_V4
    let legacy_hdr = AifHeader {
        format_version: "AIF_V4.1".to_string(),
        project_id: "legacy_enterprise".to_string(),
        model_id: "claude-sonnet".to_string(),
        global_metadata: serde_json::json!({ "origin": "v4.1" }),
        block_index_map: BTreeMap::new(),
        graph_links: vec![GraphLink {
            source: "b2".into(),
            target: "b1".into(),
            relationship: "depends_on".into(),
            parent_file_hash: None,
        }],
    };
    let mut legacy_blocks = BTreeMap::new();
    let e1 = BlockEntry {
        ring: OrbitalRing::Int16Core,
        offset: 0,
        size: 0,
        salt: String::new(),
        mac_tag: String::new(),
        importance: 0.91,
        timestamp: 1_700_000_000,
        topic_tags: vec!["schema".into()],
        metadata: serde_json::json!({ "summary": "Legacy core schema" }),
    };
    legacy_blocks.insert(
        "b1".to_string(),
        (serde_json::json!({ "text": "Legacy v4.1 lossless schema payload" }), e1),
    );
    write_file_v4(&file_path, legacy_hdr, &legacy_blocks, &keys).unwrap();
    assert_eq!(detect_file_magic(&file_path).unwrap(), *MAGIC_V4);

    // Deterministic auto-migration to v4.5
    let (v45_hdr, v45_blocks, migrated) = read_or_migrate_v45(&file_path, &keys).unwrap();
    assert!(migrated, "Legacy v4.1 file must be auto-migrated");
    assert_eq!(detect_file_magic(&file_path).unwrap(), *MAGIC_V45);
    assert_eq!(v45_hdr.format_version, FORMAT_VERSION_V45);
    assert_eq!(v45_hdr.dag_nodes.len(), 1);
    assert!(v45_hdr.head_node_hash.is_some());
    assert_eq!(v45_hdr.graph_links.len(), 1);
    assert_eq!(
        v45_blocks["b1"].0["text"].as_str().unwrap(),
        "Legacy v4.1 lossless schema payload"
    );

    // Calling read_or_migrate_v45 a second time is a no-op (migrated == false)
    let (_, _, migrated_again) = read_or_migrate_v45(&file_path, &keys).unwrap();
    assert!(!migrated_again);

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn test_phase1_true_vacuum_zero_decay_365_days_and_immutability_guards() {
    let dir = temp_test_dir("true_vacuum");
    let file_path = dir.join("tv_store.ai");
    let keys = derive_keys(&[71u8; 32]);
    let t0 = 1_700_000_000i64;

    // Create 5 checkpoints so locking 1 node is 20% (no bloat warning), then locking 2nd is 40% (>25% warning!)
    let mut nodes = Vec::new();
    for i in 0..5 {
        let n = append_checkpoint_v45(
            &file_path,
            &keys,
            "local-7b",
            &format!("Turn {} summary", i),
            Some(&format!("Exact lossless architectural invariant #{}", i)),
            0.85,
            vec!["invariant".into()],
            None,
            None,
            StabilityClass::Standard,
            Some(t0 + i * 60),
        )
        .unwrap();
        nodes.push(n);
    }

    // Collapse node 0 to TrueVacuum (1/5 = 20% <= 25% -> no warning)
    let tv_hash_hex = hex::encode(nodes[0].node_hash);
    let tv_report1 = collapse_to_true_vacuum(&file_path, Some(&tv_hash_hex), &keys).unwrap();
    assert_eq!(tv_report1.node.stability_class, StabilityClass::TrueVacuum);
    assert!(tv_report1.node.gravity_weight.is_infinite());
    assert_eq!(tv_report1.node.decay_rate, 0.0);
    assert!(tv_report1.bloat_warning.is_none(), "20% TV ratio should not warn");

    // Simulate a 365-day time jump!
    let t_plus_365_days = t0 + 365 * 86_400;
    let decay_report = apply_thermodynamic_decay(&file_path, &keys, t_plus_365_days, &[]).unwrap();
    assert_eq!(decay_report.tv_preserved_count, 1);

    // Verify TV block has 0.0 decay and identical lossless text after 365 days
    let (tv_val, tv_entry) = read_block_v45(&file_path, &nodes[0].block_ids[0], &keys).unwrap();
    assert_eq!(tv_entry.stability_class, StabilityClass::TrueVacuum);
    assert_eq!(tv_entry.ring, OrbitalRing::Int16Core);
    assert_eq!(tv_entry.importance, 1.0);
    assert_eq!(tv_entry.decay_rate, 0.0);
    assert!(tv_entry.gravity_weight.is_infinite());
    assert_eq!(
        tv_val["text"].as_str().unwrap(),
        "Exact lossless architectural invariant #0"
    );

    // Verify Standard node #4 decayed heavily over 365 days
    let (_, std_entry) = read_block_v45(&file_path, &nodes[4].block_ids[0], &keys).unwrap();
    assert_eq!(std_entry.ring, OrbitalRing::Int2Crust);
    assert_eq!(std_entry.importance, 0.0);

    // Usual TrueVacuum (aif tv): agent CAN still edit in place while decay remains 0.0 in INT16_CORE
    let edited_tv = mutate_block_v45(
        &file_path,
        &nodes[0].block_ids[0],
        Some("Updated lossless architectural invariant #0"),
        Some(0.2),
        &keys,
    )
    .expect("Usual TrueVacuum block should remain editable while preserving zero decay");
    assert_eq!(edited_tv.ring, OrbitalRing::Int16Core);
    assert_eq!(edited_tv.importance, 1.0);
    assert_eq!(edited_tv.decay_rate, 0.0);

    // Explicit read-only lock variant (`aif tv --locked`): strictly blocks in-place mutation (`editable: false`)
    let locked_tv = collapse_to_true_vacuum_with_lock(&file_path, Some(&tv_hash_hex), true, &keys).unwrap();
    assert!(locked_tv.readonly_locked);
    assert!(!locked_tv.editable);
    let mut_err = mutate_block_v45(
        &file_path,
        &nodes[0].block_ids[0],
        Some("Attempted overwrite on --locked TV"),
        Some(0.2),
        &keys,
    );
    assert!(matches!(mut_err, Err(AifError::ReadOnlyLocked(_))));

    // File-wide read-only lock (`aif --locked`) blocks writes across the entire .ai file until unlocked
    let file_lock = set_file_readonly_lock(&file_path, true, false, &keys).unwrap();
    assert!(file_lock.readonly_locked);
    assert!(!file_lock.editable);
    let locked_write = append_checkpoint_v45(
        &file_path,
        &keys,
        "test-model",
        "Should fail while locked",
        None,
        0.8,
        vec![],
        None,
        None,
        StabilityClass::Standard,
        Some(t_plus_365_days),
    );
    assert!(matches!(locked_write, Err(AifError::ReadOnlyLocked(_))));
    assert!(matches!(
        set_file_readonly_lock(&file_path, false, false, &keys),
        Err(AifError::ConfirmationRequired(_))
    ));
    let file_unlock = set_file_readonly_lock(&file_path, false, true, &keys).unwrap();
    assert!(!file_unlock.readonly_locked);
    assert!(file_unlock.editable);

    // Anti-bloat guardrail: pinning a 2nd node out of 5 (40% > 25%) MUST emit bloat warning
    let tv_hash2 = hex::encode(nodes[1].node_hash);
    let tv_report2 = collapse_to_true_vacuum(&file_path, Some(&tv_hash2), &keys).unwrap();
    assert!(tv_report2.bloat_warning.is_some(), "40% TV ratio must trigger >25% warning");

    // Hawking Evaporation without --confirm MUST fail
    let no_confirm = evaporate_true_vacuum(&file_path, &tv_hash_hex, false, &keys);
    assert!(matches!(no_confirm, Err(AifError::ConfirmationRequired(_))));

    // Hawking Evaporation WITH --confirm succeeds, returns to Standard, logs audit entry, and unlocks mutation
    let evap_node = evaporate_true_vacuum(&file_path, &tv_hash_hex, true, &keys).unwrap();
    assert_eq!(evap_node.stability_class, StabilityClass::Standard);
    assert!(!evap_node.readonly_locked);
    assert!(evap_node.audit_log.iter().any(|l| l.contains("Hawking Evaporation")));

    let unlocked = mutate_block_v45(
        &file_path,
        &nodes[0].block_ids[0],
        Some("Updated after Hawking Evaporation"),
        Some(0.6),
        &keys,
    )
    .unwrap();
    assert_eq!(unlocked.ring, OrbitalRing::Int8Ring);

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn test_phase1_ephemeral_24h_decay_and_gc() {
    let dir = temp_test_dir("ephemeral24h");
    let keys = derive_keys(&[83u8; 32]);
    let t0 = 1_700_000_000i64;

    let (sandbox_path, node) =
        create_ephemeral_sandbox(&dir, "subagent_exp1", "local-3b", &keys, Some(t0)).unwrap();
    assert!(sandbox_path.exists());
    assert_eq!(node.stability_class, StabilityClass::Ephemeral24h);

    let block_id = &node.block_ids[0];

    // At +3h: INT16_CORE -> INT8_RING (0.90 * exp(-0.14 * 3) = ~0.591)
    let r3 = apply_thermodynamic_decay(&sandbox_path, &keys, t0 + 3 * 3600, &[]).unwrap();
    assert!(r3.pruned_block_ids.is_empty());
    let (_, e3) = read_block_v45(&sandbox_path, block_id, &keys).unwrap();
    assert_eq!(e3.ring, OrbitalRing::Int8Ring);

    // At +9h from t0 (re-seed fresh sandbox to test monotonic 24h curve directly from t0)
    let (sandbox_path2, node2) =
        create_ephemeral_sandbox(&dir, "subagent_exp2", "local-3b", &keys, Some(t0)).unwrap();
    let bid2 = &node2.block_ids[0];
    let r9 = apply_thermodynamic_decay(&sandbox_path2, &keys, t0 + 9 * 3600, &[]).unwrap();
    assert!(r9.pruned_block_ids.is_empty());
    let (_, e9) = read_block_v45(&sandbox_path2, bid2, &keys).unwrap();
    assert_eq!(e9.ring, OrbitalRing::Int2Crust);

    // At +24h from t0: decays below prune threshold (<0.05) and gets flagged pruned
    let (sandbox_path3, node3) =
        create_ephemeral_sandbox(&dir, "subagent_exp3", "local-3b", &keys, Some(t0)).unwrap();
    let bid3 = &node3.block_ids[0];
    let r24 = apply_thermodynamic_decay(&sandbox_path3, &keys, t0 + 24 * 3600, &[]).unwrap();
    assert!(
        r24.pruned_block_ids.contains(bid3),
        "Ephemeral24h block must reach prune threshold at 24h"
    );
    let (_, e24) = read_block_v45(&sandbox_path3, bid3, &keys).unwrap();
    assert!(e24.pruned);
    assert!(e24.importance < EPHEMERAL_PRUNE_THRESHOLD);

    // GC at +12h sweeps nothing
    let swept_early = gc_expired_sandboxes(&dir, &keys, t0 + 12 * 3600).unwrap();
    assert!(swept_early.is_empty());

    // GC at +24h sweeps all 3 expired Ephemeral24h sandboxes
    let swept_24h = gc_expired_sandboxes(&dir, &keys, t0 + 24 * 3600).unwrap();
    assert_eq!(swept_24h.len(), 3);
    assert!(!sandbox_path.exists());
    assert!(!sandbox_path2.exists());
    assert!(!sandbox_path3.exists());

    let _ = std::fs::remove_dir_all(dir);
}
