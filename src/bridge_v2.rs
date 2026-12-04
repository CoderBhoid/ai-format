use crate::crypto::*;
use crate::orbital::*;
use crate::sidecar::*;
use crate::v45::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Registry entry mapping persistent `project_uuid -> canonical_local_path` in `~/.aif/bridges.idx`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRegistryEntry {
    #[serde(with = "serde_uuid16")]
    pub project_uuid: [u8; 16],
    pub project_id: String,
    pub model_id: String,
    pub workspace_dir: String,
    pub aif_file_path: String,
    pub last_updated_utc: i64,
}

/// Persistent cross-project registry stored at `~/.aif/bridges.idx`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgesIndex {
    pub format_version: u16,
    /// Keyed by lowercase hyphenated UUID string
    pub projects: BTreeMap<String, ProjectRegistryEntry>,
    /// Keyed by `"<project_uuid>:<node_hash_hex>"` -> latest tidal heating Unix timestamp
    #[serde(default)]
    pub tidal_heat: BTreeMap<String, i64>,
}

impl Default for BridgesIndex {
    fn default() -> Self {
        Self {
            format_version: FORMAT_VERSION_V45,
            projects: BTreeMap::new(),
            tidal_heat: BTreeMap::new(),
        }
    }
}

/// Decrypted contents of a scoped bridge export capsule (read-only view of ONE bridged node)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScopedBridgePayload {
    pub bridge_id: String,
    #[serde(with = "serde_uuid16")]
    pub source_project_uuid: [u8; 16],
    pub source_project_id: String,
    pub node: DagNodeHeader,
    pub clusters: BTreeMap<String, (serde_json::Value, BlockEntryV45)>,
    #[serde(with = "serde_opt_hex32")]
    pub diff_ref: Option<[u8; 32]>,
}

/// Sealed on-disk capsule at `<source_workspace>/.aif/bridge_exports/<bridge_id>.aifb`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SealedBridgeCapsule {
    pub format_version: u16,
    pub bridge_id: String,
    #[serde(with = "serde_uuid16")]
    pub source_project_uuid: [u8; 16],
    #[serde(with = "serde_hex32")]
    pub node_hash: [u8; 32],
    pub nonce_hex: String,
    pub ciphertext_hex: String,
    pub include_diff_ref: bool,
    pub created_at_utc: i64,
}

/// Tidal heating status report for `aif bridge heat`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeHeatStatus {
    pub bridge_id: String,
    pub target_project_uuid: String,
    pub target_node_hash: String,
    pub bridge_type: BridgeType,
    #[serde(with = "serde_f32_inf")]
    pub coupling_strength: f32,
    pub last_tidal_heat_utc: Option<i64>,
    pub tidal_active: bool,
    pub target_resolved_path: Option<String>,
}

/// Result of grafting a bridged node via `aif cherrypick`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CherrypickResult {
    pub grafted_node: DagNodeHeader,
    pub source_project_uuid: String,
    pub source_node_hash: String,
    pub grafted_block_count: usize,
    pub diff_applied: Option<RewindReport>,
}

/// Resolves `~/.aif` directory (supports `AIF_HOME` override for isolated test environments)
pub fn get_aif_home_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("AIF_HOME") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    if let Some(home) = dirs::home_dir() {
        return home.join(".aif");
    }
    PathBuf::from(".aif_home")
}

/// Returns `~/.aif/bridges.idx`
pub fn get_bridges_idx_path() -> PathBuf {
    get_aif_home_dir().join("bridges.idx")
}

/// Returns scoped bridge subkey storage path `~/.aif/bridge_keys/<bridge_id>.bkey`
pub fn get_bridge_subkey_path(aif_home: &Path, bridge_id: &str) -> PathBuf {
    aif_home
        .join("bridge_keys")
        .join(format!("{}.bkey", sanitize_identifier(bridge_id)))
}

/// Returns sealed bridge capsule path `<workspace>/.aif/bridge_exports/<bridge_id>.aifb`
pub fn get_bridge_capsule_path(workspace_dir: &Path, bridge_id: &str) -> PathBuf {
    workspace_dir
        .join(".aif")
        .join("bridge_exports")
        .join(format!("{}.aifb", sanitize_identifier(bridge_id)))
}

/// Loads `~/.aif/bridges.idx` (or creates an empty default index if missing).
pub fn load_bridges_index(idx_path: &Path) -> Result<BridgesIndex, AifError> {
    if !idx_path.exists() {
        return Ok(BridgesIndex::default());
    }
    let bytes = std::fs::read(idx_path)?;
    if bytes.is_empty() {
        return Ok(BridgesIndex::default());
    }
    let idx: BridgesIndex = serde_json::from_slice(&bytes).unwrap_or_default();
    Ok(idx)
}

/// Atomically writes `~/.aif/bridges.idx` (temp file + rename).
pub fn save_bridges_index(idx_path: &Path, idx: &BridgesIndex) -> Result<(), AifError> {
    if let Some(parent) = idx_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = idx_path.with_extension(format!(
        "idx.tmp.{}.{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    let data = serde_json::to_vec_pretty(idx)?;
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, idx_path)?;
    Ok(())
}

/// Registers or updates a project's canonical local path in `bridges.idx` keyed by `project_uuid`.
/// Calling this after moving/renaming a project directory keeps all existing bridges alive!
pub fn register_project_uuid(
    idx_path: &Path,
    project_uuid: &[u8; 16],
    project_id: &str,
    model_id: &str,
    workspace_dir: &Path,
    aif_file_path: &Path,
) -> Result<ProjectRegistryEntry, AifError> {
    let mut idx = load_bridges_index(idx_path)?;
    let canon_ws = std::fs::canonicalize(workspace_dir).unwrap_or_else(|_| workspace_dir.to_path_buf());
    let canon_aif = std::fs::canonicalize(aif_file_path).unwrap_or_else(|_| aif_file_path.to_path_buf());
    let uuid_str = format_uuid(project_uuid);

    let entry = ProjectRegistryEntry {
        project_uuid: *project_uuid,
        project_id: project_id.to_string(),
        model_id: model_id.to_string(),
        workspace_dir: canon_ws.to_string_lossy().to_string(),
        aif_file_path: canon_aif.to_string_lossy().to_string(),
        last_updated_utc: chrono::Utc::now().timestamp(),
    };

    idx.projects.insert(uuid_str, entry.clone());
    save_bridges_index(idx_path, &idx)?;
    Ok(entry)
}

/// Resolves a project by UUID string or project_id name from `bridges.idx`.
pub fn resolve_project_in_index(
    idx: &BridgesIndex,
    uuid_or_name: &str,
) -> Option<ProjectRegistryEntry> {
    if let Ok(parsed) = parse_uuid(uuid_or_name) {
        let key = format_uuid(&parsed);
        if let Some(e) = idx.projects.get(&key) {
            return Some(e.clone());
        }
    }
    idx.projects
        .values()
        .find(|e| e.project_id == uuid_or_name || format_uuid(&e.project_uuid).starts_with(uuid_or_name))
        .cloned()
}

/// Computes deterministic `bridge_id` for a `(source_uuid, node_hash, bridge_type)` tuple.
pub fn compute_bridge_id(
    source_uuid: &[u8; 16],
    node_hash: &[u8; 32],
    bridge_type: BridgeType,
) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"aif-v4.5-bridge-id:");
    hasher.update(source_uuid);
    hasher.update(node_hash);
    hasher.update(format!("{:?}", bridge_type).as_bytes());
    let h = hasher.finalize();
    hex::encode(&h.as_bytes()[..16])
}

/// Saves a scoped bridge subkey with `0600` Unix permissions.
pub fn save_scoped_bridge_subkey(
    aif_home: &Path,
    bridge_id: &str,
    subkey: &[u8; 32],
) -> Result<PathBuf, AifError> {
    let path = get_bridge_subkey_path(aif_home, bridge_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, subkey)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(path)
}

/// Loads a scoped bridge subkey by `bridge_id`.
pub fn load_scoped_bridge_subkey(aif_home: &Path, bridge_id: &str) -> Result<[u8; 32], AifError> {
    let path = get_bridge_subkey_path(aif_home, bridge_id);
    if !path.exists() {
        return Err(AifError::NotFound(format!(
            "Scoped bridge subkey for '{}' not found",
            bridge_id
        )));
    }
    let bytes = std::fs::read(&path)?;
    if bytes.len() != 32 {
        return Err(AifError::Integrity("Invalid scoped bridge subkey length".into()));
    }
    let mut key = [0u8; 32];
    key.copy_from_slice(&bytes);
    Ok(key)
}

/// Seals ONLY the target node's clusters from Source Project A into a read-only AEAD bridge capsule
/// using a scoped subkey derived via BLAKE3 KDF from Project A's master key + `bridge_id`.
/// Returns `(bridge_record, scoped_subkey, capsule_path)`.
pub fn export_and_link_bridge_v2(
    aif_home: &Path,
    idx_path: &Path,
    source_workspace: &Path,
    source_aif_file: &Path,
    source_master_key: &[u8; 32],
    target_node_prefix: &str,
    dest_aif_file: &Path,
    dest_keys: &DerivedKeys,
    bridge_type: BridgeType,
    coupling_strength: f32,
    include_diff_ref: bool,
) -> Result<(ProjectBridge, [u8; 32], PathBuf), AifError> {
    let source_keys = derive_keys(source_master_key);
    let (src_hdr, src_blocks, _) = read_or_migrate_v45(source_aif_file, &source_keys)?;

    let src_node = src_hdr
        .find_node(target_node_prefix)
        .ok_or_else(|| {
            AifError::NotFound(format!(
                "Target node '{}' not found in source project '{}'",
                target_node_prefix, src_hdr.project_id
            ))
        })?
        .clone();

    // Register source project UUID -> canonical path in bridges.idx
    register_project_uuid(
        idx_path,
        &src_hdr.project_uuid,
        &src_hdr.project_id,
        &src_hdr.model_id,
        source_workspace,
        source_aif_file,
    )?;

    let bridge_id = compute_bridge_id(&src_hdr.project_uuid, &src_node.node_hash, bridge_type);
    let scoped_subkey = derive_scoped_bridge_key(source_master_key, bridge_id.as_bytes());

    // Extract ONLY blocks belonging to the bridged node (strict isolation!)
    let mut exported_clusters = BTreeMap::new();
    for bid in &src_node.block_ids {
        if let Some(pair) = src_blocks.get(bid) {
            exported_clusters.insert(bid.clone(), pair.clone());
        }
    }

    let payload = ScopedBridgePayload {
        bridge_id: bridge_id.clone(),
        source_project_uuid: src_hdr.project_uuid,
        source_project_id: src_hdr.project_id.clone(),
        node: src_node.clone(),
        clusters: exported_clusters,
        diff_ref: if include_diff_ref { src_node.diff_ref } else { None },
    };

    let payload_bytes = serde_json::to_vec(&payload)?;
    let (ciphertext, nonce) =
        encrypt_scoped_bridge_payload(&scoped_subkey, &payload_bytes, bridge_id.as_bytes())?;

    let capsule = SealedBridgeCapsule {
        format_version: FORMAT_VERSION_V45,
        bridge_id: bridge_id.clone(),
        source_project_uuid: src_hdr.project_uuid,
        node_hash: src_node.node_hash,
        nonce_hex: hex::encode(nonce),
        ciphertext_hex: hex::encode(&ciphertext),
        include_diff_ref,
        created_at_utc: chrono::Utc::now().timestamp(),
    };

    let capsule_path = get_bridge_capsule_path(source_workspace, &bridge_id);
    if let Some(parent) = capsule_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&capsule_path, serde_json::to_vec_pretty(&capsule)?)?;

    // Save scoped subkey (read-only grant) in ~/.aif/bridge_keys/
    save_scoped_bridge_subkey(aif_home, &bridge_id, &scoped_subkey)?;

    // Enforce INFINITY coupling strength if linked to a TrueVacuum node
    let effective_coupling = if src_node.stability_class == StabilityClass::TrueVacuum {
        f32::INFINITY
    } else {
        coupling_strength.clamp(0.0, 1.0)
    };

    let bridge_record = ProjectBridge {
        bridge_id: bridge_id.clone(),
        target_project_uuid: src_hdr.project_uuid,
        target_node_hash: src_node.node_hash,
        bridge_type,
        coupling_strength: effective_coupling,
        include_diff_ref,
        created_at_utc: chrono::Utc::now().timestamp(),
        last_queried_utc: None,
    };

    // Attach bridge record to destination project's `.ai` v4.5 header
    let (mut dest_hdr, dest_blocks, _) = read_or_migrate_v45(dest_aif_file, dest_keys)?;
    dest_hdr.bridges.retain(|b| b.bridge_id != bridge_id);
    dest_hdr.bridges.push(bridge_record.clone());
    write_file_v45(dest_aif_file, dest_hdr, &dest_blocks, dest_keys)?;

    Ok((bridge_record, scoped_subkey, capsule_path))
}

/// Queries and decrypts a bridged cluster using ONLY the scoped bridge subkey and `project_uuid`
/// resolved through `~/.aif/bridges.idx`. Automatically triggers **Tidal Heating** for the source node!
pub fn read_bridged_cluster_scoped(
    aif_home: &Path,
    idx_path: &Path,
    target_project_uuid: &[u8; 16],
    bridge_id: &str,
    now_utc: Option<i64>,
) -> Result<(ScopedBridgePayload, PathBuf), AifError> {
    let mut idx = load_bridges_index(idx_path)?;
    let uuid_str = format_uuid(target_project_uuid);
    let proj_entry = idx
        .projects
        .get(&uuid_str)
        .ok_or_else(|| {
            AifError::NotFound(format!(
                "Project UUID '{}' not registered in bridges.idx",
                uuid_str
            ))
        })?
        .clone();

    let source_ws = PathBuf::from(&proj_entry.workspace_dir);
    let capsule_path = get_bridge_capsule_path(&source_ws, bridge_id);
    if !capsule_path.exists() {
        return Err(AifError::NotFound(format!(
            "Sealed bridge capsule '{}' missing at {}",
            bridge_id,
            capsule_path.display()
        )));
    }

    let capsule: SealedBridgeCapsule = serde_json::from_slice(&std::fs::read(&capsule_path)?)?;
    let subkey = load_scoped_bridge_subkey(aif_home, bridge_id)?;

    let nonce_bytes = hex::decode(&capsule.nonce_hex)
        .map_err(|e| AifError::Integrity(format!("Invalid capsule nonce hex: {}", e)))?;
    if nonce_bytes.len() != 12 {
        return Err(AifError::Integrity("Invalid capsule nonce length".into()));
    }
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&nonce_bytes);

    let ciphertext = hex::decode(&capsule.ciphertext_hex)
        .map_err(|e| AifError::Integrity(format!("Invalid capsule ciphertext hex: {}", e)))?;

    let plaintext =
        decrypt_scoped_bridge_payload(&subkey, &nonce, &ciphertext, bridge_id.as_bytes())
            .map_err(|e| AifError::Integrity(format!("Scoped bridge decryption failed: {}", e)))?;

    let payload: ScopedBridgePayload = serde_json::from_slice(&plaintext)?;

    // Trigger Tidal Heating timestamp in bridges.idx so source node resists temporal rot
    let ts = now_utc.unwrap_or_else(|| chrono::Utc::now().timestamp());
    let heat_key = format!("{}:{}", uuid_str, hex::encode(payload.node.node_hash));
    idx.tidal_heat.insert(heat_key, ts);
    save_bridges_index(idx_path, &idx)?;

    Ok((payload, source_ws))
}

/// Syncs recorded Tidal Heating timestamps from `~/.aif/bridges.idx` into a project's `.ai` v4.5
/// file so actively bridged nodes resist decaying below `INT8_RING` during thermodynamic decay.
pub fn sync_tidal_heating_to_project(
    idx_path: &Path,
    project_aif_file: &Path,
    keys: &DerivedKeys,
) -> Result<usize, AifError> {
    let idx = load_bridges_index(idx_path)?;
    let (mut hdr, mut blocks, _) = read_or_migrate_v45(project_aif_file, keys)?;
    let uuid_str = format_uuid(&hdr.project_uuid);
    let mut updated = 0usize;

    for node in hdr.dag_nodes.iter_mut() {
        let heat_key = format!("{}:{}", uuid_str, hex::encode(node.node_hash));
        if let Some(&boost_ts) = idx.tidal_heat.get(&heat_key) {
            if node.tidal_boost_utc.map(|old| boost_ts > old).unwrap_or(true) {
                node.tidal_boost_utc = Some(boost_ts);
                updated += 1;
                for bid in &node.block_ids {
                    if let Some((_, entry)) = blocks.get_mut(bid) {
                        entry.tidal_boost_utc = Some(boost_ts);
                    }
                }
            }
        }
    }

    if updated > 0 {
        write_file_v45(project_aif_file, hdr, &blocks, keys)?;
    }
    Ok(updated)
}

/// Grafts a bridged cluster (and optionally its linked code diff via `--with-diff`) from another
/// project into the current workspace (`aif cherrypick`).
pub fn cherrypick_from_bridge(
    aif_home: &Path,
    idx_path: &Path,
    dest_workspace: &Path,
    dest_aif_file: &Path,
    dest_keys: &DerivedKeys,
    source_uuid_or_name: &str,
    node_hash_prefix: &str,
    with_diff: bool,
    model_slug: &str,
) -> Result<CherrypickResult, AifError> {
    let idx = load_bridges_index(idx_path)?;
    let source_entry = resolve_project_in_index(&idx, source_uuid_or_name).ok_or_else(|| {
        AifError::NotFound(format!(
            "Source project '{}' not found in bridges.idx",
            source_uuid_or_name
        ))
    })?;

    let (dest_hdr, _, _) = read_or_migrate_v45(dest_aif_file, dest_keys)?;
    let needle = node_hash_prefix.trim().to_lowercase();

    let bridge = dest_hdr
        .bridges
        .iter()
        .find(|b| {
            b.target_project_uuid == source_entry.project_uuid
                && hex::encode(b.target_node_hash).starts_with(&needle)
        })
        .ok_or_else(|| {
            AifError::NotFound(format!(
                "No authorized bridge link found for project '{}' node '{}'. Run `aif bridge link` first.",
                source_uuid_or_name, node_hash_prefix
            ))
        })?
        .clone();

    let (payload, source_ws) = read_bridged_cluster_scoped(
        aif_home,
        idx_path,
        &bridge.target_project_uuid,
        &bridge.bridge_id,
        None,
    )?;

    let diff_applied = if with_diff {
        if let Some(ref dref) = payload.diff_ref {
            Some(apply_external_diff_ref(
                &source_ws,
                dref,
                dest_workspace,
                &format!("cherrypick from {}", payload.source_project_id),
            )?)
        } else {
            return Err(AifError::NotFound(
                "Bridged node has no diff_ref or include_diff_ref was false".into(),
            ));
        }
    } else {
        None
    };

    // Capture destination workspace diff ref if files were grafted
    let new_diff_ref = if diff_applied.is_some() {
        let parent_dref = dest_hdr
            .head_node_hash
            .and_then(|h| dest_hdr.dag_nodes.iter().find(|n| n.node_hash == h))
            .and_then(|n| n.diff_ref);
        let (d, _) = capture_workspace_diff_sidecar(dest_workspace, parent_dref)?;
        Some(d)
    } else {
        None
    };

    // Combine grafted clusters into a checkpoint in destination `.ai`
    let mut combined_text = String::new();
    for (bid, (val, _)) in &payload.clusters {
        combined_text.push_str(&format!(
            "[Grafted {}:{}]\n{}\n",
            payload.source_project_id,
            bid,
            val.get("text")
                .and_then(|v| v.as_str())
                .unwrap_or(&val.to_string())
        ));
    }

    let summary = format!(
        "Cherrypicked {} from project {} ({})",
        &hex::encode(payload.node.node_hash)[..12],
        payload.source_project_id,
        format_uuid(&payload.source_project_uuid)
    );

    let grafted_node = append_checkpoint_v45(
        dest_aif_file,
        dest_keys,
        model_slug,
        &summary,
        Some(combined_text.trim()),
        0.92,
        vec![
            "cherrypick".to_string(),
            format!("src:{}", payload.source_project_id),
        ],
        new_diff_ref,
        None,
        StabilityClass::Standard,
        None,
    )?;

    Ok(CherrypickResult {
        grafted_node,
        source_project_uuid: format_uuid(&payload.source_project_uuid),
        source_node_hash: hex::encode(payload.node.node_hash),
        grafted_block_count: payload.clusters.len(),
        diff_applied,
    })
}

/// Inspects tidal heating status of all outgoing bridges from a project (`aif bridge heat`).
pub fn inspect_bridge_heat(
    idx_path: &Path,
    project_aif_file: &Path,
    keys: &DerivedKeys,
    now_utc: Option<i64>,
) -> Result<Vec<BridgeHeatStatus>, AifError> {
    let idx = load_bridges_index(idx_path)?;
    let (hdr, _, _) = read_or_migrate_v45(project_aif_file, keys)?;
    let now = now_utc.unwrap_or_else(|| chrono::Utc::now().timestamp());

    let mut statuses = Vec::new();
    for b in &hdr.bridges {
        let uuid_str = format_uuid(&b.target_project_uuid);
        let node_hex = hex::encode(b.target_node_hash);
        let heat_key = format!("{}:{}", uuid_str, node_hex);
        let last_heat = idx.tidal_heat.get(&heat_key).copied().or(b.last_queried_utc);
        let tidal_active = b.coupling_strength.is_infinite()
            || last_heat
                .map(|t| now - t <= TIDAL_HEATING_WINDOW_SECS)
                .unwrap_or(false);
        let resolved_path = idx
            .projects
            .get(&uuid_str)
            .map(|p| p.workspace_dir.clone());

        statuses.push(BridgeHeatStatus {
            bridge_id: b.bridge_id.clone(),
            target_project_uuid: uuid_str,
            target_node_hash: node_hex,
            bridge_type: b.bridge_type,
            coupling_strength: b.coupling_strength,
            last_tidal_heat_utc: last_heat,
            tidal_active,
            target_resolved_path: resolved_path,
        });
    }

    Ok(statuses)
}

/// Prunes dead bridges whose target project path or sealed capsule no longer exists (`aif bridge prune`).
pub fn prune_dead_bridges(
    aif_home: &Path,
    idx_path: &Path,
    project_aif_file: &Path,
    keys: &DerivedKeys,
) -> Result<Vec<String>, AifError> {
    let idx = load_bridges_index(idx_path)?;
    let (mut hdr, blocks, _) = read_or_migrate_v45(project_aif_file, keys)?;

    let mut removed = Vec::new();
    hdr.bridges.retain(|b| {
        let uuid_str = format_uuid(&b.target_project_uuid);
        let alive = match idx.projects.get(&uuid_str) {
            Some(entry) => {
                let ws = PathBuf::from(&entry.workspace_dir);
                ws.exists() && get_bridge_capsule_path(&ws, &b.bridge_id).exists()
            }
            None => false,
        };
        if !alive {
            removed.push(b.bridge_id.clone());
            let subkey_path = get_bridge_subkey_path(aif_home, &b.bridge_id);
            let _ = std::fs::remove_file(subkey_path);
        }
        alive
    });

    if !removed.is_empty() {
        write_file_v45(project_aif_file, hdr, &blocks, keys)?;
    }

    Ok(removed)
}
