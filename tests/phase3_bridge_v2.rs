use aif::bridge_v2::*;
use aif::crypto::*;
use aif::orbital::*;
use aif::sidecar::*;
use aif::v45::*;
use std::path::PathBuf;

fn temp_test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "aif_v45_p3_{}_{}",
        name,
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

#[test]
fn test_phase3_bridge_v2_relocation_scoped_isolation_tidal_heat_and_cherrypick() {
    let root = temp_test_dir("bridge_v2_full");
    let aif_home = root.join("aif_home");
    let idx_path = aif_home.join("bridges.idx");

    let ws_a = root.join("project_a_original");
    let ws_a_moved = root.join("project_a_renamed_relocated");
    let ws_b = root.join("project_b_consumer");
    std::fs::create_dir_all(&ws_a).unwrap();
    std::fs::create_dir_all(&ws_b).unwrap();

    // Isolated project keys (Project A != Project B)
    let key_a = [11u8; 32];
    let keys_a = derive_keys(&key_a);
    let key_b = [22u8; 32];
    let keys_b = derive_keys(&key_b);

    let aif_a = ws_a.join("project_a.ai");
    let aif_b = ws_b.join("project_b.ai");
    let t0 = 1_700_000_000i64;

    // Project A creates a shared schema file + checkpoint (Node 1: BRIDGED)
    std::fs::write(ws_a.join("shared_schema.rs"), "pub struct Invoice { pub total_cents: i64 }\n").unwrap();
    let (diff_a1, _) = capture_workspace_diff_sidecar(&ws_a, None).unwrap();
    let node_a_bridged = append_checkpoint_v45(
        &aif_a,
        &keys_a,
        "deepseek-v4.1-flash",
        "Shared enterprise invoice schema",
        Some("Enterprise Rule: Invoice amounts MUST be stored as integer cents (i64)."),
        0.85,
        vec!["schema".into(), "enterprise".into()],
        Some(diff_a1),
        None,
        StabilityClass::Standard,
        Some(t0),
    )
    .unwrap();

    // Project A creates a PRIVATE unbridged node (Node 2: PRIVATE)
    let node_a_private = append_checkpoint_v45(
        &aif_a,
        &keys_a,
        "deepseek-v4.1-flash",
        "Confidential HR salary data",
        Some("PRIVATE_UNBRIDGED_SECRET_PAYROLL_TABLE_XYZ"),
        0.85,
        vec!["private".into()],
        None,
        None,
        StabilityClass::Standard,
        Some(t0 + 60),
    )
    .unwrap();

    // Project B creates its own genesis checkpoint
    let _node_b = append_checkpoint_v45(
        &aif_b,
        &keys_b,
        "minimax-m3.1-flash",
        "Project B consumer genesis",
        Some("Consumer workspace"),
        0.80,
        vec!["init".into()],
        None,
        None,
        StabilityClass::Standard,
        Some(t0 + 120),
    )
    .unwrap();

    // Link Project B -> Project A's bridged node via Bridge Nexus v2
    let (bridge_rec, scoped_subkey, _capsule_path) = export_and_link_bridge_v2(
        &aif_home,
        &idx_path,
        &ws_a,
        &aif_a,
        &key_a,
        &hex::encode(node_a_bridged.node_hash),
        &aif_b,
        &keys_b,
        BridgeType::EnterpriseRule,
        0.90,
        true,
    )
    .unwrap();

    // Retrieve Project A's persistent UUID
    let (hdr_a, _) = read_header_v45(&aif_a, &keys_a).unwrap();
    let proj_a_uuid = hdr_a.project_uuid;

    // ------------------------------------------------------------------------
    // TEST 1: Move/Rename Project A directory -> Project B resolves via UUID!
    // ------------------------------------------------------------------------
    std::fs::rename(&ws_a, &ws_a_moved).unwrap();
    let aif_a_moved = ws_a_moved.join("project_a.ai");
    register_project_uuid(
        &idx_path,
        &proj_a_uuid,
        &hdr_a.project_id,
        &hdr_a.model_id,
        &ws_a_moved,
        &aif_a_moved,
    )
    .unwrap();

    // Project B reads bridged cluster from moved Project A at t0 + 25 days (triggering Tidal Heating!)
    let t_query = t0 + 25 * 86_400;
    let (decrypted_bridge, resolved_ws) = read_bridged_cluster_scoped(
        &aif_home,
        &idx_path,
        &proj_a_uuid,
        &bridge_rec.bridge_id,
        Some(t_query),
    )
    .expect("Project B must resolve moved Project A via persistent project_uuid");

    assert_eq!(resolved_ws, std::fs::canonicalize(&ws_a_moved).unwrap());
    assert_eq!(decrypted_bridge.node.node_hash, node_a_bridged.node_hash);
    assert_eq!(decrypted_bridge.clusters.len(), 1);
    let bridged_text = decrypted_bridge.clusters[&node_a_bridged.block_ids[0]].0["text"]
        .as_str()
        .unwrap();
    assert!(bridged_text.contains("integer cents"));

    // ------------------------------------------------------------------------
    // TEST 2: Scoped Key Isolation Proof (Project B CANNOT decrypt unbridged clusters!)
    // ------------------------------------------------------------------------
    // Attempting to use scoped_subkey (or Project B's key_b) to open Project A's private `.ai` file
    // or decrypt Project A's unbridged private block MUST fail authentication!
    let scoped_derived = derive_keys(&scoped_subkey);
    assert!(
        read_block_v45(&aif_a_moved, &node_a_private.block_ids[0], &scoped_derived).is_err(),
        "Scoped bridge subkey MUST fail to decrypt unbridged private clusters in Project A!"
    );
    assert!(
        read_block_v45(&aif_a_moved, &node_a_private.block_ids[0], &keys_b).is_err(),
        "Project B master key MUST fail to decrypt Project A's private clusters!"
    );
    assert!(
        read_header_v45(&aif_a_moved, &scoped_derived).is_err(),
        "Scoped bridge subkey MUST NOT authenticate Project A's private header!"
    );

    // ------------------------------------------------------------------------
    // TEST 3: Tidal Heating Sympathetic Decay Protection
    // ------------------------------------------------------------------------
    // Sync tidal heating timestamps from bridges.idx into Project A, then decay at t0 + 30 days
    // (5 days after Project B queried it, within the 7-day tidal window!)
    let synced = sync_tidal_heating_to_project(&idx_path, &aif_a_moved, &keys_a).unwrap();
    assert_eq!(synced, 1);

    let t_decay = t0 + 30 * 86_400;
    let decay_rep = apply_thermodynamic_decay(&aif_a_moved, &keys_a, t_decay, &[]).unwrap();
    assert_eq!(decay_rep.tidal_protected_count, 1);

    // Bridged node stays protected at INT8_RING (>= 0.35)
    let (_, bridged_after) =
        read_block_v45(&aif_a_moved, &node_a_bridged.block_ids[0], &keys_a).unwrap();
    assert_eq!(
        bridged_after.ring,
        OrbitalRing::Int8Ring,
        "Tidal-heated bridged node must resist decaying below INT8_RING!"
    );
    assert!(bridged_after.importance >= TIDAL_HEATING_FLOOR);

    // Unbridged private node decayed all the way to INT2_CRUST (0.0)
    let (_, private_after) =
        read_block_v45(&aif_a_moved, &node_a_private.block_ids[0], &keys_a).unwrap();
    assert_eq!(private_after.ring, OrbitalRing::Int2Crust);
    assert_eq!(private_after.importance, 0.0);

    // ------------------------------------------------------------------------
    // TEST 4: Cross-project Cherrypick (--with-diff) grafts memory + file into Project B
    // ------------------------------------------------------------------------
    let cp = cherrypick_from_bridge(
        &aif_home,
        &idx_path,
        &ws_b,
        &aif_b,
        &keys_b,
        &format_uuid(&proj_a_uuid),
        &hex::encode(node_a_bridged.node_hash)[..12],
        true,
        "minimax-m3.1-flash",
    )
    .expect("Cherrypick with diff must succeed");

    assert_eq!(cp.grafted_block_count, 1);
    assert!(cp.diff_applied.is_some());
    assert!(ws_b.join("shared_schema.rs").exists());
    assert_eq!(
        std::fs::read_to_string(ws_b.join("shared_schema.rs")).unwrap(),
        "pub struct Invoice { pub total_cents: i64 }\n"
    );

    // Inspect bridge heat & test pruning dead bridges
    let heat = inspect_bridge_heat(&idx_path, &aif_b, &keys_b, Some(t_decay)).unwrap();
    assert_eq!(heat.len(), 1);
    assert!(heat[0].tidal_active);

    // Remove Project A folder -> bridge prune detects dead bridge and removes it
    std::fs::remove_dir_all(&ws_a_moved).unwrap();
    let pruned = prune_dead_bridges(&aif_home, &idx_path, &aif_b, &keys_b).unwrap();
    assert_eq!(pruned, vec![bridge_rec.bridge_id]);

    let _ = std::fs::remove_dir_all(root);
}
