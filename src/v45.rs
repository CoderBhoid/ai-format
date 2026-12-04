use crate::crypto::*;
use crate::orbital::*;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Custom serde serializer/deserializer for `f32` that preserves `f32::INFINITY` losslessly in JSON.
pub mod serde_f32_inf {
    use super::*;

    pub fn serialize<S>(val: &f32, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if val.is_infinite() && val.is_sign_positive() {
            serializer.serialize_str("INFINITY")
        } else if val.is_infinite() && val.is_sign_negative() {
            serializer.serialize_str("-INFINITY")
        } else if val.is_nan() {
            serializer.serialize_str("NAN")
        } else {
            serializer.serialize_f32(*val)
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<f32, D::Error>
    where
        D: Deserializer<'de>,
    {
        let val = serde_json::Value::deserialize(deserializer)?;
        match val {
            serde_json::Value::String(s) => match s.as_str() {
                "INFINITY" | "Infinity" | "inf" | "+inf" => Ok(f32::INFINITY),
                "-INFINITY" | "-Infinity" | "-inf" => Ok(f32::NEG_INFINITY),
                "NAN" | "NaN" => Ok(f32::NAN),
                other => other.parse::<f32>().map_err(serde::de::Error::custom),
            },
            serde_json::Value::Number(n) => n
                .as_f64()
                .map(|v| v as f32)
                .ok_or_else(|| serde::de::Error::custom("Invalid f32 number")),
            _ => Err(serde::de::Error::custom("Expected float or INFINITY string")),
        }
    }
}

/// Custom serde module for `[u8; 32]` as lowercase hex string for readable JSON / CLI `--json`
pub mod serde_hex32 {
    use super::*;

    pub fn serialize<S>(val: &[u8; 32], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&hex::encode(val))
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[u8; 32], D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        let bytes = hex::decode(&s).map_err(serde::de::Error::custom)?;
        if bytes.len() != 32 {
            return Err(serde::de::Error::custom("Expected 32-byte hex hash"));
        }
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&bytes);
        Ok(arr)
    }
}

/// Custom serde module for `Option<[u8; 32]>` as optional hex string
pub mod serde_opt_hex32 {
    use super::*;

    pub fn serialize<S>(val: &Option<[u8; 32]>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match val {
            Some(bytes) => serializer.serialize_some(&hex::encode(bytes)),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<[u8; 32]>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let opt = Option::<String>::deserialize(deserializer)?;
        match opt {
            Some(s) => {
                let bytes = hex::decode(&s).map_err(serde::de::Error::custom)?;
                if bytes.len() != 32 {
                    return Err(serde::de::Error::custom("Expected 32-byte hex hash"));
                }
                let mut arr = [0u8; 32];
                arr.copy_from_slice(&bytes);
                Ok(Some(arr))
            }
            None => Ok(None),
        }
    }
}

/// Custom serde module for `[u8; 16]` as UUID string
pub mod serde_uuid16 {
    use super::*;

    pub fn serialize<S>(val: &[u8; 16], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format_uuid(val))
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[u8; 16], D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        parse_uuid(&s).map_err(serde::de::Error::custom)
    }
}

/// Thermodynamic stability class of a v4.5 `.ai` node or block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StabilityClass {
    TrueVacuum,
    Standard,
    Ephemeral24h,
}

impl Default for StabilityClass {
    fn default() -> Self {
        StabilityClass::Standard
    }
}

/// Default exponential decay rate per hour for Ephemeral24h sandboxes:
/// At t = 24h: S(24) = S0 * exp(-0.14 * 24) = S0 * 0.0347 < 0.05 (prune threshold).
pub const EPHEMERAL_24H_DECAY_RATE: f32 = 0.14;
pub const EPHEMERAL_24H_LIFETIME_SECS: i64 = 86_400;
pub const EPHEMERAL_PRUNE_THRESHOLD: f64 = 0.05;
pub const STANDARD_DEFAULT_DECAY_RATE: f32 = 0.05;
/// Tidal heating protection window (7 days in seconds): actively bridged nodes resist decaying below INT8_RING.
pub const TIDAL_HEATING_WINDOW_SECS: i64 = 7 * 86_400;
pub const TIDAL_HEATING_FLOOR: f64 = 0.35;
/// Anti-bloat True Vacuum threshold (25% of active workspace nodes)
pub const TRUE_VACUUM_BLOAT_RATIO: f32 = 0.25;

/// Typed Bridge v2 relationship classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BridgeType {
    SharedTruth,
    ArchitecturalPattern,
    DependencySchema,
    EnterpriseRule,
}

impl BridgeType {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_lowercase().replace(['-', '_'], "").as_str() {
            "sharedtruth" | "truth" => Ok(BridgeType::SharedTruth),
            "architecturalpattern" | "architecture" | "pattern" => Ok(BridgeType::ArchitecturalPattern),
            "dependencyschema" | "schema" | "dependency" => Ok(BridgeType::DependencySchema),
            "enterpriserule" | "enterprise" | "rule" => Ok(BridgeType::EnterpriseRule),
            _ => Err(format!(
                "Unknown bridge type '{}'. Expected: SharedTruth | ArchitecturalPattern | DependencySchema | EnterpriseRule",
                s
            )),
        }
    }
}

/// Typed & weighted Bridge v2 record stored inside `.ai` v4.5 headers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectBridge {
    pub bridge_id: String,
    #[serde(with = "serde_uuid16")]
    pub target_project_uuid: [u8; 16],
    #[serde(with = "serde_hex32")]
    pub target_node_hash: [u8; 32],
    pub bridge_type: BridgeType,
    #[serde(with = "serde_f32_inf")]
    pub coupling_strength: f32,
    pub include_diff_ref: bool,
    #[serde(default)]
    pub created_at_utc: i64,
    #[serde(default)]
    pub last_queried_utc: Option<i64>,
}

/// Read-only scoped bridge export envelope stored in source project's `.ai` v4.5 header/store.
/// Sealed with `derive_scoped_bridge_key(project_key, bridge_id)` so external projects can decrypt
/// ONLY this bridged cluster and never the rest of the private `.ai` file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScopedBridgeEnvelope {
    pub bridge_id: String,
    #[serde(with = "serde_hex32")]
    pub node_hash: [u8; 32],
    pub nonce_hex: String,
    pub ciphertext_hex: String,
    pub include_diff_ref: bool,
    #[serde(with = "serde_opt_hex32")]
    pub diff_ref: Option<[u8; 32]>,
    pub created_at_utc: i64,
}

/// Causal Lineage DAG Header (Git-style encrypted memory node) for `.ai` v4.5
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DagNodeHeader {
    pub format_version: u16,
    #[serde(with = "serde_hex32")]
    pub node_hash: [u8; 32],
    #[serde(with = "serde_opt_hex32")]
    pub parent_hash: Option<[u8; 32]>,
    #[serde(with = "serde_opt_hex32")]
    pub merge_parent_hash: Option<[u8; 32]>,
    pub model_slug: String,
    pub created_at_utc: i64,
    pub stability_class: StabilityClass,
    #[serde(with = "serde_f32_inf")]
    pub gravity_weight: f32,
    pub decay_rate: f32,
    #[serde(with = "serde_opt_hex32")]
    pub diff_ref: Option<[u8; 32]>,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub block_ids: Vec<String>,
    #[serde(default)]
    pub tidal_boost_utc: Option<i64>,
    #[serde(default)]
    pub audit_log: Vec<String>,
    /// When `true` (via `aif --locked` or `aif tv --locked`), this node is strictly read-only (`editable: false`).
    /// Usual `aif tv` nodes have `readonly_locked = false` so agents can still edit them while decay remains 0.0.
    #[serde(default)]
    pub readonly_locked: bool,
}

impl DagNodeHeader {
    /// Computes canonical BLAKE3 `node_hash` over all deterministic header fields + encrypted payload root.
    pub fn compute_canonical_hash(&self, encrypted_payload_root: &[u8; 32]) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"AIF_V45_DAG_NODE_V1");
        hasher.update(&self.format_version.to_le_bytes());
        match &self.parent_hash {
            Some(p) => {
                hasher.update(&[1u8]);
                hasher.update(p);
            }
            None => {
                hasher.update(&[0u8]);
            }
        }
        match &self.merge_parent_hash {
            Some(mp) => {
                hasher.update(&[1u8]);
                hasher.update(mp);
            }
            None => {
                hasher.update(&[0u8]);
            }
        }
        hasher.update(&(self.model_slug.len() as u32).to_le_bytes());
        hasher.update(self.model_slug.as_bytes());
        hasher.update(&self.created_at_utc.to_le_bytes());
        let sc_tag: u8 = match self.stability_class {
            StabilityClass::TrueVacuum => 0,
            StabilityClass::Standard => 1,
            StabilityClass::Ephemeral24h => 2,
        };
        hasher.update(&[sc_tag]);
        hasher.update(&self.gravity_weight.to_bits().to_le_bytes());
        hasher.update(&self.decay_rate.to_bits().to_le_bytes());
        match &self.diff_ref {
            Some(dr) => {
                hasher.update(&[1u8]);
                hasher.update(dr);
            }
            None => {
                hasher.update(&[0u8]);
            }
        }
        hasher.update(&(self.summary.len() as u32).to_le_bytes());
        hasher.update(self.summary.as_bytes());
        hasher.update(&(self.block_ids.len() as u32).to_le_bytes());
        for bid in &self.block_ids {
            hasher.update(&(bid.len() as u32).to_le_bytes());
            hasher.update(bid.as_bytes());
        }
        hasher.update(encrypted_payload_root);
        *hasher.finalize().as_bytes()
    }
}

/// v4.5 block index entry with thermodynamic metadata and AEAD binding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockEntryV45 {
    pub ring: OrbitalRing,
    pub offset: u64,
    pub size: u64,
    pub salt: String,
    pub mac_tag: String,
    pub importance: f64,
    pub timestamp: i64,
    #[serde(default)]
    pub topic_tags: Vec<String>,
    #[serde(default)]
    pub metadata: serde_json::Value,
    #[serde(default)]
    pub stability_class: StabilityClass,
    #[serde(default = "default_gravity", with = "serde_f32_inf")]
    pub gravity_weight: f32,
    #[serde(default = "default_decay")]
    pub decay_rate: f32,
    #[serde(default, with = "serde_opt_hex32")]
    pub node_hash: Option<[u8; 32]>,
    #[serde(default)]
    pub tidal_boost_utc: Option<i64>,
    #[serde(default)]
    pub pruned: bool,
    /// Explicit read-only lock (`editable: false`) set via `aif --locked` or `aif tv --locked`.
    #[serde(default)]
    pub readonly_locked: bool,
    /// Custom bit-depth precision (`1..=16`, e.g. `16`, `8`, `6`, `5`, `4`, `2`).
    #[serde(default = "default_bit_depth")]
    pub bit_depth: u8,
}

fn default_bit_depth() -> u8 {
    16
}

fn default_gravity() -> f32 {
    1.0
}

fn default_decay() -> f32 {
    STANDARD_DEFAULT_DECAY_RATE
}

impl BlockEntryV45 {
    pub fn from_v4(entry: &BlockEntry, node_hash: Option<[u8; 32]>) -> Self {
        Self {
            ring: entry.ring,
            offset: entry.offset,
            size: entry.size,
            salt: entry.salt.clone(),
            mac_tag: entry.mac_tag.clone(),
            importance: entry.importance,
            timestamp: entry.timestamp,
            topic_tags: entry.topic_tags.clone(),
            metadata: entry.metadata.clone(),
            stability_class: StabilityClass::Standard,
            gravity_weight: 1.0,
            decay_rate: STANDARD_DEFAULT_DECAY_RATE,
            node_hash,
            tidal_boost_utc: None,
            pruned: false,
            readonly_locked: false,
            bit_depth: default_bits_for_ring(entry.ring),
        }
    }

    pub fn to_v4(&self) -> BlockEntry {
        BlockEntry {
            ring: self.ring,
            offset: self.offset,
            size: self.size,
            salt: self.salt.clone(),
            mac_tag: self.mac_tag.clone(),
            importance: self.importance,
            timestamp: self.timestamp,
            topic_tags: self.topic_tags.clone(),
            metadata: self.metadata.clone(),
        }
    }
}

/// Complete `.ai` v4.5 authenticated binary header
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AifHeaderV45 {
    pub format_version: u16,
    pub project_id: String,
    #[serde(with = "serde_uuid16")]
    pub project_uuid: [u8; 16],
    pub model_id: String,
    #[serde(with = "serde_opt_hex32")]
    pub head_node_hash: Option<[u8; 32]>,
    #[serde(default)]
    pub dag_nodes: Vec<DagNodeHeader>,
    #[serde(default)]
    pub block_index_map: BTreeMap<String, BlockEntryV45>,
    #[serde(default)]
    pub graph_links: Vec<GraphLink>,
    #[serde(default)]
    pub bridges: Vec<ProjectBridge>,
    #[serde(default)]
    pub scoped_exports: BTreeMap<String, ScopedBridgeEnvelope>,
    /// File-wide read-only lock (`editable: false`) set via `aif --locked`.
    #[serde(default)]
    pub readonly_locked: bool,
    /// User-customizable integer precision tiers (e.g. `[16, 8, 2]` or `[16, 6, 5, 4, 2]`).
    #[serde(default = "default_custom_tiers_v45")]
    pub custom_tiers: Vec<u8>,
    #[serde(default)]
    pub global_metadata: serde_json::Value,
}

fn default_custom_tiers_v45() -> Vec<u8> {
    vec![16, 8, 2]
}

impl AifHeaderV45 {
    pub fn new(project_id: &str, model_id: &str) -> Self {
        Self {
            format_version: FORMAT_VERSION_V45,
            project_id: project_id.to_string(),
            project_uuid: generate_project_uuid(),
            model_id: model_id.to_string(),
            head_node_hash: None,
            dag_nodes: Vec::new(),
            block_index_map: BTreeMap::new(),
            graph_links: Vec::new(),
            bridges: Vec::new(),
            scoped_exports: BTreeMap::new(),
            readonly_locked: false,
            custom_tiers: default_custom_tiers_v45(),
            global_metadata: serde_json::json!({
                "created_at": chrono::Utc::now().to_rfc3339(),
                "format": "AIF_V45"
            }),
        }
    }

    pub fn find_node(&self, hash_prefix: &str) -> Option<&DagNodeHeader> {
        let needle = hash_prefix.trim().to_lowercase();
        self.dag_nodes
            .iter()
            .find(|n| hex::encode(n.node_hash).starts_with(&needle))
    }

    pub fn find_node_mut(&mut self, hash_prefix: &str) -> Option<&mut DagNodeHeader> {
        let needle = hash_prefix.trim().to_lowercase();
        self.dag_nodes
            .iter_mut()
            .find(|n| hex::encode(n.node_hash).starts_with(&needle))
    }

    pub fn true_vacuum_ratio(&self) -> f32 {
        if self.dag_nodes.is_empty() {
            return 0.0;
        }
        let tv_count = self
            .dag_nodes
            .iter()
            .filter(|n| n.stability_class == StabilityClass::TrueVacuum)
            .count();
        tv_count as f32 / self.dag_nodes.len() as f32
    }
}

/// Computes deterministic encrypted payload root via BLAKE3 over sorted block MACs & sizes.
pub fn compute_encrypted_payload_root(block_map: &BTreeMap<String, BlockEntryV45>) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"AIF_V45_PAYLOAD_ROOT");
    for (bid, entry) in block_map {
        hasher.update(&(bid.len() as u32).to_le_bytes());
        hasher.update(bid.as_bytes());
        hasher.update(&entry.offset.to_le_bytes());
        hasher.update(&entry.size.to_le_bytes());
        hasher.update(entry.salt.as_bytes());
        hasher.update(entry.mac_tag.as_bytes());
    }
    *hasher.finalize().as_bytes()
}

/// Checks magic bytes of an `.ai` file without reading the full file into memory.
pub fn detect_file_magic(file_path: &Path) -> Result<[u8; 4], AifError> {
    let mut f = std::fs::File::open(file_path)?;
    let mut magic = [0u8; 4];
    f.read_exact(&mut magic)?;
    Ok(magic)
}

/// Reads ONLY the authenticated header of a v4.5 file (zero payload reads).
pub fn read_header_v45(file_path: &Path, keys: &DerivedKeys) -> Result<(AifHeaderV45, u64), AifError> {
    let mut file = BufReader::new(std::fs::File::open(file_path)?);
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)?;
    if magic != *MAGIC_V45 {
        return Err(AifError::Format(format!(
            "Expected AIF v4.5 magic (AIF\\x45), found {:?}",
            magic
        )));
    }

    let mut ver_bytes = [0u8; 2];
    file.read_exact(&mut ver_bytes)?;
    let fmt_ver = u16::from_be_bytes(ver_bytes);
    if fmt_ver != FORMAT_VERSION_V45 {
        return Err(AifError::Format(format!(
            "Unsupported v4.5 format version: 0x{:04x}",
            fmt_ver
        )));
    }

    let mut len_bytes = [0u8; 4];
    file.read_exact(&mut len_bytes)?;
    let header_len = u32::from_be_bytes(len_bytes) as usize;

    let mut header_mac = [0u8; 32];
    file.read_exact(&mut header_mac)?;

    let mut header_json_bytes = vec![0u8; header_len];
    file.read_exact(&mut header_json_bytes)?;

    let computed_mac = compute_hmac(&keys.mac_key, &header_json_bytes);
    if !constant_time_eq(&computed_mac, &header_mac) {
        return Err(AifError::Integrity(
            "v4.5 Header HMAC verification failed: tampered header or wrong key".into(),
        ));
    }

    let header: AifHeaderV45 = serde_json::from_slice(&header_json_bytes)?;
    // Payload offset: MAGIC(4) + VER(2) + LEN(4) + MAC(32) + header_len = 42 + header_len
    let payload_start = 42u64 + header_len as u64;
    Ok((header, payload_start))
}

/// Partial Envelope Unpacking for v4.5: seeks directly to one block, verifies AEAD tag + MAC, and decrypts.
pub fn read_block_v45(
    file_path: &Path,
    block_id: &str,
    keys: &DerivedKeys,
) -> Result<(serde_json::Value, BlockEntryV45), AifError> {
    let (header, payload_start) = read_header_v45(file_path, keys)?;
    let entry = header
        .block_index_map
        .get(block_id)
        .ok_or_else(|| AifError::NotFound(format!("Block '{}' not found in v4.5 file", block_id)))?
        .clone();

    let mut file = std::fs::File::open(file_path)?;
    file.seek(SeekFrom::Start(payload_start + entry.offset))?;

    let mut ciphertext = vec![0u8; entry.size as usize];
    file.read_exact(&mut ciphertext)?;

    let salt_bytes = hex::decode(&entry.salt)
        .map_err(|e| AifError::Integrity(format!("Invalid salt hex: {}", e)))?;
    let expected_mac = hex::decode(&entry.mac_tag)
        .map_err(|e| AifError::Integrity(format!("Invalid mac tag hex: {}", e)))?;

    let mut mac_input = Vec::with_capacity(salt_bytes.len() + ciphertext.len());
    mac_input.extend_from_slice(&salt_bytes);
    mac_input.extend_from_slice(&ciphertext);
    let computed_mac = compute_hmac(&keys.mac_key, &mac_input);
    if !constant_time_eq(&computed_mac, &expected_mac) {
        return Err(AifError::Integrity(format!(
            "v4.5 Block '{}' MAC validation failed",
            block_id
        )));
    }

    if salt_bytes.len() != 16 {
        return Err(AifError::Integrity("Invalid salt size (expected 16 bytes)".into()));
    }
    let mut salt_arr = [0u8; 16];
    salt_arr.copy_from_slice(&salt_bytes);

    let plaintext = decrypt_block_v45(&keys.enc_key, &salt_arr, &ciphertext, block_id.as_bytes())
        .map_err(|e| AifError::Integrity(format!("v4.5 Block '{}' AEAD failure: {}", block_id, e)))?;

    let val: serde_json::Value = serde_json::from_slice(&plaintext)?;
    Ok((val, entry))
}

/// Reads all blocks from a v4.5 file using a single file handle with sequential seeks (low RAM).
pub fn read_all_blocks_v45(
    file_path: &Path,
    keys: &DerivedKeys,
) -> Result<(AifHeaderV45, BTreeMap<String, (serde_json::Value, BlockEntryV45)>), AifError> {
    let (header, payload_start) = read_header_v45(file_path, keys)?;
    let mut file = std::fs::File::open(file_path)?;
    let mut blocks = BTreeMap::new();

    for (b_id, entry) in &header.block_index_map {
        file.seek(SeekFrom::Start(payload_start + entry.offset))?;
        let mut ciphertext = vec![0u8; entry.size as usize];
        file.read_exact(&mut ciphertext)?;

        let salt_bytes = hex::decode(&entry.salt)
            .map_err(|e| AifError::Integrity(format!("Invalid salt hex: {}", e)))?;
        let expected_mac = hex::decode(&entry.mac_tag)
            .map_err(|e| AifError::Integrity(format!("Invalid mac tag hex: {}", e)))?;

        let mut mac_input = Vec::with_capacity(salt_bytes.len() + ciphertext.len());
        mac_input.extend_from_slice(&salt_bytes);
        mac_input.extend_from_slice(&ciphertext);
        let computed_mac = compute_hmac(&keys.mac_key, &mac_input);
        if !constant_time_eq(&computed_mac, &expected_mac) {
            return Err(AifError::Integrity(format!(
                "v4.5 Block '{}' MAC validation failed",
                b_id
            )));
        }

        if salt_bytes.len() != 16 {
            return Err(AifError::Integrity("Invalid salt size".into()));
        }
        let mut salt_arr = [0u8; 16];
        salt_arr.copy_from_slice(&salt_bytes);

        let plaintext = decrypt_block_v45(&keys.enc_key, &salt_arr, &ciphertext, b_id.as_bytes())
            .map_err(|e| AifError::Integrity(format!("v4.5 Block '{}' AEAD failure: {}", b_id, e)))?;

        let val: serde_json::Value = serde_json::from_slice(&plaintext)?;
        blocks.insert(b_id.clone(), (val, entry.clone()));
    }

    Ok((header, blocks))
}

/// Atomically serializes and writes a complete `.ai` v4.5 file using ChaCha20-Poly1305 AEAD + Zstd.
/// Uses a temporary sibling file + rename to prevent corruption on crash/power loss.
pub fn write_file_v45(
    file_path: &Path,
    mut header: AifHeaderV45,
    blocks: &BTreeMap<String, (serde_json::Value, BlockEntryV45)>,
    keys: &DerivedKeys,
) -> Result<(usize, [u8; 32]), AifError> {
    header.format_version = FORMAT_VERSION_V45;
    let mut payload_bytes = Vec::new();
    let mut new_block_map = BTreeMap::new();

    for (b_id, (val, entry)) in blocks {
        let val_bytes = serde_json::to_vec(val)?;
        let (ciphertext, salt) = encrypt_block_v45(&keys.enc_key, &val_bytes, b_id.as_bytes())?;

        let mut mac_input = Vec::with_capacity(16 + ciphertext.len());
        mac_input.extend_from_slice(&salt);
        mac_input.extend_from_slice(&ciphertext);
        let block_mac = compute_hmac(&keys.mac_key, &mac_input);

        let mut updated_entry = entry.clone();
        updated_entry.offset = payload_bytes.len() as u64;
        updated_entry.size = ciphertext.len() as u64;
        updated_entry.salt = hex::encode(salt);
        updated_entry.mac_tag = hex::encode(block_mac);

        payload_bytes.extend_from_slice(&ciphertext);
        new_block_map.insert(b_id.clone(), updated_entry);
    }

    let payload_root = compute_encrypted_payload_root(&new_block_map);
    header.block_index_map = new_block_map;

    let header_json = serde_json::to_vec(&header)?;
    let header_len = header_json.len() as u32;
    let header_mac = compute_hmac(&keys.mac_key, &header_json);

    if let Some(parent) = file_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let tmp_path = file_path.with_extension(format!(
        "ai.tmp.{}.{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));

    let total_len = 42 + header_json.len() + payload_bytes.len();
    {
        let f = std::fs::File::create(&tmp_path)?;
        let mut writer = BufWriter::with_capacity(64 * 1024, f);
        writer.write_all(MAGIC_V45)?;
        writer.write_all(&FORMAT_VERSION_V45.to_be_bytes())?;
        writer.write_all(&header_len.to_be_bytes())?;
        writer.write_all(&header_mac)?;
        writer.write_all(&header_json)?;
        writer.write_all(&payload_bytes)?;
        writer.flush()?;
    }

    std::fs::rename(&tmp_path, file_path)?;
    Ok((total_len, payload_root))
}

/// Deterministically migrates a legacy `AIF\x03` or `AIF\x04` (v4.0/v4.1) file to `.ai` v4.5
/// without corrupting or losing any existing encrypted payloads.
/// Returns `Ok((header, blocks, true))` if migrated, or `Ok((header, blocks, false))` if already v4.5.
pub fn read_or_migrate_v45(
    file_path: &Path,
    keys: &DerivedKeys,
) -> Result<(AifHeaderV45, BTreeMap<String, (serde_json::Value, BlockEntryV45)>, bool), AifError> {
    let magic = detect_file_magic(file_path)?;
    if magic == *MAGIC_V45 {
        let (hdr, blks) = read_all_blocks_v45(file_path, keys)?;
        return Ok((hdr, blks, false));
    }

    if magic != *MAGIC_V4 && magic != *MAGIC_V3 {
        return Err(AifError::Format(format!("Unsupported .ai file magic: {:?}", magic)));
    }

    // Decrypt and verify all legacy blocks
    let (legacy_hdr, legacy_blocks) = read_all_blocks(file_path, keys)?;

    let project_uuid = derive_deterministic_project_uuid(&legacy_hdr.project_id, &legacy_hdr.model_id);
    let mut v45_blocks = BTreeMap::new();
    let mut block_ids = Vec::new();
    let mut latest_ts = 0i64;

    for (b_id, (val, entry)) in &legacy_blocks {
        block_ids.push(b_id.clone());
        if entry.timestamp > latest_ts {
            latest_ts = entry.timestamp;
        }
        v45_blocks.insert(b_id.clone(), (val.clone(), BlockEntryV45::from_v4(entry, None)));
    }

    if latest_ts == 0 {
        latest_ts = chrono::Utc::now().timestamp();
    }

    let mut migrated_hdr = AifHeaderV45 {
        format_version: FORMAT_VERSION_V45,
        project_id: legacy_hdr.project_id.clone(),
        project_uuid,
        model_id: legacy_hdr.model_id.clone(),
        head_node_hash: None,
        dag_nodes: Vec::new(),
        block_index_map: BTreeMap::new(),
        graph_links: legacy_hdr.graph_links.clone(),
        bridges: Vec::new(),
        scoped_exports: BTreeMap::new(),
        readonly_locked: false,
        custom_tiers: default_custom_tiers_v45(),
        global_metadata: legacy_hdr.global_metadata.clone(),
    };

    // Write once to compute encrypted payload root deterministically, then stamp genesis node hash
    let (_, payload_root) = write_file_v45(file_path, migrated_hdr.clone(), &v45_blocks, keys)?;

    let mut genesis_node = DagNodeHeader {
        format_version: FORMAT_VERSION_V45,
        node_hash: [0u8; 32],
        parent_hash: None,
        merge_parent_hash: None,
        model_slug: legacy_hdr.model_id.clone(),
        created_at_utc: latest_ts,
        stability_class: StabilityClass::Standard,
        gravity_weight: 1.0,
        decay_rate: STANDARD_DEFAULT_DECAY_RATE,
        diff_ref: None,
        summary: format!("Deterministic auto-migration from {} to AIF v4.5", legacy_hdr.format_version),
        block_ids,
        tidal_boost_utc: None,
        audit_log: vec![format!("Migrated from {}", legacy_hdr.format_version)],
        readonly_locked: false,
    };
    genesis_node.node_hash = genesis_node.compute_canonical_hash(&payload_root);

    for (_, (_, entry)) in v45_blocks.iter_mut() {
        entry.node_hash = Some(genesis_node.node_hash);
    }

    migrated_hdr.head_node_hash = Some(genesis_node.node_hash);
    migrated_hdr.dag_nodes.push(genesis_node);

    write_file_v45(file_path, migrated_hdr.clone(), &v45_blocks, keys)?;
    let (final_hdr, final_blocks) = read_all_blocks_v45(file_path, keys)?;
    Ok((final_hdr, final_blocks, true))
}

/// Appends a new Causal Lineage DAG checkpoint node to a v4.5 `.ai` file.
pub fn append_checkpoint_v45(
    file_path: &Path,
    keys: &DerivedKeys,
    model_slug: &str,
    summary: &str,
    content: Option<&str>,
    importance: f64,
    tags: Vec<String>,
    diff_ref: Option<[u8; 32]>,
    merge_parent_hash: Option<[u8; 32]>,
    stability_class: StabilityClass,
    now_utc: Option<i64>,
) -> Result<DagNodeHeader, AifError> {
    append_checkpoint_v45_with_bits(
        file_path,
        keys,
        model_slug,
        summary,
        content,
        importance,
        tags,
        diff_ref,
        merge_parent_hash,
        stability_class,
        now_utc,
        None,
    )
}

/// Appends a checkpoint node with an optional user-selected bit depth (`1..=16`, e.g. `int4`, `int5`, `int6`).
#[allow(clippy::too_many_arguments)]
pub fn append_checkpoint_v45_with_bits(
    file_path: &Path,
    keys: &DerivedKeys,
    model_slug: &str,
    summary: &str,
    content: Option<&str>,
    importance: f64,
    tags: Vec<String>,
    diff_ref: Option<[u8; 32]>,
    merge_parent_hash: Option<[u8; 32]>,
    stability_class: StabilityClass,
    now_utc: Option<i64>,
    custom_bits: Option<u8>,
) -> Result<DagNodeHeader, AifError> {
    let (mut header, mut blocks) = if file_path.exists() {
        let (h, b, _) = read_or_migrate_v45(file_path, keys)?;
        if h.readonly_locked {
            return Err(AifError::ReadOnlyLocked(
                "This .ai file is read-only locked (`editable: false`). Run `aif --unlock --confirm` before writing new checkpoints.".into(),
            ));
        }
        (h, b)
    } else {
        let proj = file_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("default_project");
        (AifHeaderV45::new(proj, model_slug), BTreeMap::new())
    };

    let ts = now_utc.unwrap_or_else(|| chrono::Utc::now().timestamp());
    let (gravity_weight, decay_rate, effective_imp, ring, bit_depth) = match stability_class {
        StabilityClass::TrueVacuum => (f32::INFINITY, 0.0, 1.0, OrbitalRing::Int16Core, 16u8),
        StabilityClass::Standard => {
            let bits = custom_bits
                .map(|b| b.clamp(1, 16))
                .unwrap_or_else(|| pick_tier_bits_for_importance(importance, &header.custom_tiers));
            let ring = if custom_bits.is_some() {
                ring_from_bits(bits)
            } else {
                OrbitalRing::from_importance(importance)
            };
            (1.0, STANDARD_DEFAULT_DECAY_RATE, importance, ring, bits)
        }
        StabilityClass::Ephemeral24h => {
            let bits = custom_bits
                .map(|b| b.clamp(1, 16))
                .unwrap_or_else(|| default_bits_for_ring(OrbitalRing::from_importance(importance)));
            let ring = if custom_bits.is_some() {
                ring_from_bits(bits)
            } else {
                OrbitalRing::from_importance(importance)
            };
            (0.5, EPHEMERAL_24H_DECAY_RATE, importance, ring, bits)
        }
    };

    let raw_text = content.unwrap_or(summary);
    let processed_text = if custom_bits.is_some() {
        quantize_text_for_bits(raw_text, bit_depth)
    } else {
        match ring {
            OrbitalRing::Int16Core => raw_text.to_string(),
            OrbitalRing::Int8Ring => prune_helper_words(raw_text),
            OrbitalRing::Int2Crust => deep_summary(raw_text),
        }
    };

    let block_id = format!("ckpt_{}_{}", ts, blocks.len());
    let block_entry = BlockEntryV45 {
        ring,
        offset: 0,
        size: 0,
        salt: String::new(),
        mac_tag: String::new(),
        importance: effective_imp,
        timestamp: ts,
        topic_tags: tags.clone(),
        metadata: serde_json::json!({
            "summary": summary,
            "model_slug": model_slug,
            "bit_depth": bit_depth,
            "tier_folder": crate::config::tier_folder_name(bit_depth, stability_class == StabilityClass::TrueVacuum),
        }),
        stability_class,
        gravity_weight,
        decay_rate,
        node_hash: None,
        tidal_boost_utc: None,
        pruned: false,
        readonly_locked: false,
        bit_depth,
    };

    let block_val = serde_json::json!({
        "summary": summary,
        "text": processed_text,
        "tags": tags,
        "model_slug": model_slug,
        "bit_depth": bit_depth,
        "created_at_utc": ts,
    });

    blocks.insert(block_id.clone(), (block_val, block_entry));

    // Write blocks to compute encrypted payload root, then stamp canonical BLAKE3 node_hash
    let (_, payload_root) = write_file_v45(file_path, header.clone(), &blocks, keys)?;

    let mut node = DagNodeHeader {
        format_version: FORMAT_VERSION_V45,
        node_hash: [0u8; 32],
        parent_hash: header.head_node_hash,
        merge_parent_hash,
        model_slug: model_slug.to_string(),
        created_at_utc: ts,
        stability_class,
        gravity_weight,
        decay_rate,
        diff_ref,
        summary: summary.to_string(),
        block_ids: vec![block_id.clone()],
        tidal_boost_utc: None,
        audit_log: Vec::new(),
        readonly_locked: false,
    };
    node.node_hash = node.compute_canonical_hash(&payload_root);

    if let Some((_, entry)) = blocks.get_mut(&block_id) {
        entry.node_hash = Some(node.node_hash);
    }

    header.head_node_hash = Some(node.node_hash);
    header.dag_nodes.push(node.clone());

    write_file_v45(file_path, header, &blocks, keys)?;
    Ok(node)
}

/// Result of a True Vacuum collapse (`aif tv` or `aif tv --locked`)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrueVacuumReport {
    pub node: DagNodeHeader,
    pub tv_node_count: usize,
    pub total_node_count: usize,
    pub tv_ratio: f32,
    pub readonly_locked: bool,
    pub editable: bool,
    pub bloat_warning: Option<String>,
}

/// Result of locking or unlocking a `.ai` file as read-only (`aif --locked` / `aif --unlock --confirm`)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileLockReport {
    pub project_id: String,
    pub file_path: String,
    pub readonly_locked: bool,
    pub editable: bool,
}

/// Locks or unlocks an entire `.ai` file as strictly read-only (`editable: false`).
/// Unlocking requires explicit `confirm = true`.
pub fn set_file_readonly_lock(
    file_path: &Path,
    locked: bool,
    confirm: bool,
    keys: &DerivedKeys,
) -> Result<FileLockReport, AifError> {
    if !locked && !confirm {
        return Err(AifError::ConfirmationRequired(
            "Unlocking a read-only .ai file requires explicit `--confirm` flag.".into(),
        ));
    }
    let (mut header, blocks, _) = read_or_migrate_v45(file_path, keys)?;
    header.readonly_locked = locked;
    header.global_metadata["editable"] = serde_json::Value::Bool(!locked);
    header.global_metadata["readonly_locked"] = serde_json::Value::Bool(locked);
    let project_id = header.project_id.clone();
    write_file_v45(file_path, header, &blocks, keys)?;

    Ok(FileLockReport {
        project_id,
        file_path: file_path.display().to_string(),
        readonly_locked: locked,
        editable: !locked,
    })
}

/// Locks or unlocks a single node (or HEAD) and its blocks as read-only (`editable: false`)
/// without altering its decay class.
pub fn set_node_readonly_lock(
    file_path: &Path,
    node_hash_prefix: Option<&str>,
    locked: bool,
    confirm: bool,
    keys: &DerivedKeys,
) -> Result<DagNodeHeader, AifError> {
    if !locked && !confirm {
        return Err(AifError::ConfirmationRequired(
            "Unlocking a read-only node requires explicit `--confirm` flag.".into(),
        ));
    }
    let (mut header, mut blocks, _) = read_or_migrate_v45(file_path, keys)?;
    let target_hash = match node_hash_prefix {
        Some(prefix) => header
            .find_node(prefix)
            .ok_or_else(|| AifError::NotFound(format!("Node matching '{}' not found", prefix)))?
            .node_hash,
        None => header
            .head_node_hash
            .ok_or_else(|| AifError::NotFound("No checkpoints in DAG to lock".into()))?,
    };

    let mut block_ids = Vec::new();
    let mut updated_node = None;
    for node in header.dag_nodes.iter_mut() {
        if node.node_hash == target_hash {
            node.readonly_locked = locked;
            node.audit_log.push(format!(
                "Read-only lock set to {} at {}",
                locked,
                chrono::Utc::now().to_rfc3339()
            ));
            block_ids = node.block_ids.clone();
            updated_node = Some(node.clone());
            break;
        }
    }
    let node_out = updated_node.ok_or_else(|| AifError::NotFound("Target node not found".into()))?;
    for bid in &block_ids {
        if let Some((_, entry)) = blocks.get_mut(bid) {
            entry.readonly_locked = locked;
        }
    }
    write_file_v45(file_path, header, &blocks, keys)?;
    Ok(node_out)
}

/// Collapses a target node (or current HEAD) into zero-decay `TrueVacuum` state (`aif tv`):
/// `stability_class = TrueVacuum`, `gravity_weight = f32::INFINITY`, `decay_rate = 0.0`,
/// all blocks pinned to `INT16_CORE` (lossless, zero decay) while remaining **editable** (`readonly_locked = false`).
/// Use `collapse_to_true_vacuum_with_lock(..., true, ...)` (`aif tv --locked`) to ALSO make it read-only (`editable: false`).
pub fn collapse_to_true_vacuum(
    file_path: &Path,
    node_hash_prefix: Option<&str>,
    keys: &DerivedKeys,
) -> Result<TrueVacuumReport, AifError> {
    collapse_to_true_vacuum_with_lock(file_path, node_hash_prefix, false, keys)
}

/// Collapses a target node (or current HEAD) into `TrueVacuum` (zero decay), and optionally
/// enforces a strict read-only lock (`readonly_locked = true`, `editable = false`) when `aif tv --locked` is used.
pub fn collapse_to_true_vacuum_with_lock(
    file_path: &Path,
    node_hash_prefix: Option<&str>,
    readonly_locked: bool,
    keys: &DerivedKeys,
) -> Result<TrueVacuumReport, AifError> {
    let (mut header, mut blocks, _) = read_or_migrate_v45(file_path, keys)?;

    let target_hash = match node_hash_prefix {
        Some(prefix) => header
            .find_node(prefix)
            .ok_or_else(|| AifError::NotFound(format!("Node matching '{}' not found", prefix)))?
            .node_hash,
        None => header
            .head_node_hash
            .ok_or_else(|| AifError::NotFound("No checkpoints in DAG to collapse to TrueVacuum".into()))?,
    };

    let mut pinned_block_ids = Vec::new();
    let mut updated_node_opt = None;

    for node in header.dag_nodes.iter_mut() {
        if node.node_hash == target_hash {
            node.stability_class = StabilityClass::TrueVacuum;
            node.gravity_weight = f32::INFINITY;
            node.decay_rate = 0.0;
            if readonly_locked {
                node.readonly_locked = true;
            }
            node.audit_log.push(format!(
                "TrueVacuum collapse (readonly_locked={}) at {}",
                node.readonly_locked,
                chrono::Utc::now().to_rfc3339()
            ));
            pinned_block_ids = node.block_ids.clone();
            updated_node_opt = Some(node.clone());
            break;
        }
    }

    let updated_node = updated_node_opt
        .ok_or_else(|| AifError::NotFound("Target node not found in DAG".into()))?;

    for bid in &pinned_block_ids {
        if let Some((_, entry)) = blocks.get_mut(bid) {
            entry.stability_class = StabilityClass::TrueVacuum;
            entry.gravity_weight = f32::INFINITY;
            entry.decay_rate = 0.0;
            entry.ring = OrbitalRing::Int16Core;
            entry.importance = 1.0;
            entry.pruned = false;
            if readonly_locked {
                entry.readonly_locked = true;
            }
        }
    }

    let total_node_count = header.dag_nodes.len();
    let tv_node_count = header
        .dag_nodes
        .iter()
        .filter(|n| n.stability_class == StabilityClass::TrueVacuum)
        .count();
    let tv_ratio = if total_node_count > 0 {
        tv_node_count as f32 / total_node_count as f32
    } else {
        0.0
    };

    let bloat_warning = if tv_ratio > TRUE_VACUUM_BLOAT_RATIO {
        Some(format!(
            "WARNING: {:.1}% ({}/{}) of workspace nodes are TrueVacuum (>25% threshold). Avoid pinning routine notes to prevent flat context bloat.",
            tv_ratio * 100.0,
            tv_node_count,
            total_node_count
        ))
    } else {
        None
    };

    let effective_locked = updated_node.readonly_locked;
    write_file_v45(file_path, header, &blocks, keys)?;

    Ok(TrueVacuumReport {
        node: updated_node,
        tv_node_count,
        total_node_count,
        tv_ratio,
        readonly_locked: effective_locked,
        editable: !effective_locked,
        bloat_warning,
    })
}

/// Hawking Evaporation (`aif tv --evaporate <node_hash> --confirm`):
/// Explicit user-confirmed downgrade of a `TrueVacuum` node back to `Standard` (and clears its read-only lock), logging an audit entry in the DAG.
pub fn evaporate_true_vacuum(
    file_path: &Path,
    node_hash_prefix: &str,
    confirm: bool,
    keys: &DerivedKeys,
) -> Result<DagNodeHeader, AifError> {
    if !confirm {
        return Err(AifError::ConfirmationRequired(
            "Hawking Evaporation requires explicit `--confirm` flag to downgrade/unlock a TrueVacuum node.".into(),
        ));
    }

    let (mut header, mut blocks, _) = read_or_migrate_v45(file_path, keys)?;
    let target_hash = header
        .find_node(node_hash_prefix)
        .ok_or_else(|| AifError::NotFound(format!("Node matching '{}' not found", node_hash_prefix)))?
        .node_hash;

    let mut block_ids = Vec::new();
    let mut evaporated_node = None;

    for node in header.dag_nodes.iter_mut() {
        if node.node_hash == target_hash {
            if node.stability_class != StabilityClass::TrueVacuum {
                return Err(AifError::Format(format!(
                    "Node {} is not in TrueVacuum state",
                    hex::encode(target_hash)
                )));
            }
            node.stability_class = StabilityClass::Standard;
            node.gravity_weight = 1.0;
            node.decay_rate = STANDARD_DEFAULT_DECAY_RATE;
            node.readonly_locked = false;
            node.audit_log.push(format!(
                "Hawking Evaporation confirmed at {} -> downgraded to Standard (editable)",
                chrono::Utc::now().to_rfc3339()
            ));
            block_ids = node.block_ids.clone();
            evaporated_node = Some(node.clone());
            break;
        }
    }

    let node_out = evaporated_node.ok_or_else(|| AifError::NotFound("Target node not found".into()))?;

    for bid in &block_ids {
        if let Some((_, entry)) = blocks.get_mut(bid) {
            entry.stability_class = StabilityClass::Standard;
            entry.gravity_weight = 1.0;
            entry.decay_rate = STANDARD_DEFAULT_DECAY_RATE;
            entry.readonly_locked = false;
        }
    }

    write_file_v45(file_path, header, &blocks, keys)?;
    Ok(node_out)
}

/// In-place mutation of a v4.5 block.
/// - Usual `TrueVacuum` blocks (`aif tv`) ARE editable in place (their decay simply stays `0.0` in `INT16_CORE`).
/// - Strictly rejects mutations when the `.ai` file, target node, or target block is read-only locked
///   (`readonly_locked = true` via `aif --locked` or `aif tv --locked`).
pub fn mutate_block_v45(
    file_path: &Path,
    block_id: &str,
    new_text: Option<&str>,
    new_importance: Option<f64>,
    keys: &DerivedKeys,
) -> Result<BlockEntryV45, AifError> {
    let (header, mut blocks, _) = read_or_migrate_v45(file_path, keys)?;

    if header.readonly_locked {
        return Err(AifError::ReadOnlyLocked(format!(
            "Cannot mutate block '{}': this .ai file is read-only locked (`editable: false`). Unlock via `aif --unlock --confirm`.",
            block_id
        )));
    }

    let (val, entry) = blocks
        .get_mut(block_id)
        .ok_or_else(|| AifError::NotFound(format!("Block '{}' not found", block_id)))?;

    if entry.readonly_locked {
        return Err(AifError::ReadOnlyLocked(format!(
            "Cannot mutate read-only locked block '{}' (`editable: false`). Fork via `aif naif` or unlock via `aif tv --evaporate <hash> --confirm`.",
            block_id
        )));
    }

    if let Some(node_h) = entry.node_hash {
        if let Some(n) = header.dag_nodes.iter().find(|n| n.node_hash == node_h) {
            if n.readonly_locked {
                return Err(AifError::ReadOnlyLocked(format!(
                    "Block '{}' belongs to read-only locked node {} (`editable: false`).",
                    block_id,
                    hex::encode(node_h)
                )));
            }
        }
    }

    if let Some(imp) = new_importance {
        if entry.stability_class == StabilityClass::TrueVacuum {
            // Usual TrueVacuum stays pinned in INT16_CORE with zero decay even when edited
            entry.importance = 1.0;
            entry.ring = OrbitalRing::Int16Core;
        } else {
            entry.importance = imp;
            entry.ring = OrbitalRing::from_importance(imp);
        }
    }
    if let Some(t) = new_text {
        val["text"] = serde_json::Value::String(match entry.ring {
            OrbitalRing::Int16Core => t.to_string(),
            OrbitalRing::Int8Ring => prune_helper_words(t),
            OrbitalRing::Int2Crust => deep_summary(t),
        });
    }

    let updated = entry.clone();
    write_file_v45(file_path, header, &blocks, keys)?;
    Ok(updated)
}

/// Summary report of thermodynamic temporal decay simulation/execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecaySimulationReport {
    pub evaluated_at_utc: i64,
    pub tv_preserved_count: usize,
    pub tidal_protected_count: usize,
    pub standard_decayed_count: usize,
    pub ephemeral_decayed_count: usize,
    pub pruned_block_ids: Vec<String>,
}

/// Applies thermodynamic decay physics at a given `now_utc` timestamp (enabling deterministic
/// 24-hour and 365-day time-jump verification in unit tests):
/// - `TrueVacuum`: 0.0 decay always (even across 365+ days).
/// - `Ephemeral24h`: exponential decay `S(t) = S_0 * exp(-decay_rate * elapsed_hours)`
///   degrading `INT16_CORE -> INT8_RING -> INT2_CRUST -> prune` within 24 hours.
/// - `Standard`: Ebbinghaus decay, with Tidal Heating clamping bridged nodes >= `INT8_RING`.
pub fn apply_thermodynamic_decay(
    file_path: &Path,
    keys: &DerivedKeys,
    now_utc: i64,
    active_keywords: &[String],
) -> Result<DecaySimulationReport, AifError> {
    let (header, mut blocks, _) = read_or_migrate_v45(file_path, keys)?;
    let lower_kw: Vec<String> = active_keywords.iter().map(|k| k.to_lowercase()).collect();

    let mut report = DecaySimulationReport {
        evaluated_at_utc: now_utc,
        tv_preserved_count: 0,
        tidal_protected_count: 0,
        standard_decayed_count: 0,
        ephemeral_decayed_count: 0,
        pruned_block_ids: Vec::new(),
    };

    for (b_id, (val, entry)) in blocks.iter_mut() {
        // 1. True Vacuum: zero decay, permanent INT16_CORE fidelity
        if entry.stability_class == StabilityClass::TrueVacuum {
            entry.decay_rate = 0.0;
            entry.gravity_weight = f32::INFINITY;
            entry.ring = OrbitalRing::Int16Core;
            report.tv_preserved_count += 1;
            continue;
        }

        let elapsed_secs = (now_utc - entry.timestamp).max(0);
        let elapsed_hours = elapsed_secs as f64 / 3600.0;
        let text = val.get("text").and_then(|t| t.as_str()).unwrap_or("").to_string();
        let text_lower = text.to_lowercase();
        let kw_matches = lower_kw.iter().filter(|kw| text_lower.contains(kw.as_str())).count();

        match entry.stability_class {
            StabilityClass::TrueVacuum => unreachable!(),
            StabilityClass::Ephemeral24h => {
                // Rapid exponential half-life curve over 24 hours
                let lambda = if entry.decay_rate > 0.0 {
                    entry.decay_rate as f64
                } else {
                    EPHEMERAL_24H_DECAY_RATE as f64
                };
                let decayed = (entry.importance * (-lambda * elapsed_hours).exp()).clamp(0.0, 1.0);
                entry.importance = decayed;
                entry.ring = OrbitalRing::from_importance(decayed);
                report.ephemeral_decayed_count += 1;

                if decayed < EPHEMERAL_PRUNE_THRESHOLD || elapsed_secs >= EPHEMERAL_24H_LIFETIME_SECS {
                    entry.pruned = true;
                    report.pruned_block_ids.push(b_id.clone());
                } else {
                    match entry.ring {
                        OrbitalRing::Int16Core => {}
                        OrbitalRing::Int8Ring => {
                            val["text"] = serde_json::Value::String(prune_helper_words(&text));
                        }
                        OrbitalRing::Int2Crust => {
                            val["text"] = serde_json::Value::String(deep_summary(&text));
                        }
                    }
                }
            }
            StabilityClass::Standard => {
                let days = elapsed_hours / 24.0;
                let step_decay = (entry.decay_rate as f64) * days.max(1.0);
                let mut new_score = if kw_matches > 0 {
                    (entry.importance + 0.25 * kw_matches as f64).min(1.0)
                } else {
                    (entry.importance - step_decay).max(0.0)
                };

                // Tidal Heating sympathetic decay protection:
                // Actively bridged nodes resist decaying below INT8_RING (0.35 floor)
                let tidal_ts = entry.tidal_boost_utc.or_else(|| {
                    entry.node_hash.and_then(|nh| {
                        header
                            .dag_nodes
                            .iter()
                            .find(|n| n.node_hash == nh)
                            .and_then(|n| n.tidal_boost_utc)
                    })
                });
                if let Some(boost_utc) = tidal_ts {
                    if now_utc - boost_utc <= TIDAL_HEATING_WINDOW_SECS && new_score < TIDAL_HEATING_FLOOR {
                        new_score = TIDAL_HEATING_FLOOR;
                        report.tidal_protected_count += 1;
                    }
                }

                entry.importance = new_score;
                entry.ring = OrbitalRing::from_importance(new_score);
                report.standard_decayed_count += 1;

                match entry.ring {
                    OrbitalRing::Int16Core => {}
                    OrbitalRing::Int8Ring => {
                        val["text"] = serde_json::Value::String(prune_helper_words(&text));
                    }
                    OrbitalRing::Int2Crust => {
                        val["text"] = serde_json::Value::String(deep_summary(&text));
                    }
                }
            }
        }
    }

    write_file_v45(file_path, header, &blocks, keys)?;
    Ok(report)
}

/// Spawns an isolated `Ephemeral24h` sandbox `.ai` file in `<workspace>/.aif/sandboxes/<sandbox_id>.ai`.
pub fn create_ephemeral_sandbox(
    workspace_root: &Path,
    sandbox_id: &str,
    model_slug: &str,
    keys: &DerivedKeys,
    now_utc: Option<i64>,
) -> Result<(PathBuf, DagNodeHeader), AifError> {
    let sandboxes_dir = workspace_root.join(".aif").join("sandboxes");
    std::fs::create_dir_all(&sandboxes_dir)?;

    let safe_id = sanitize_identifier(sandbox_id);
    let sandbox_path = sandboxes_dir.join(format!("{}.ai", safe_id));

    let node = append_checkpoint_v45(
        &sandbox_path,
        keys,
        model_slug,
        &format!("Ephemeral24h sandbox '{}' initialized", safe_id),
        Some(&format!("Isolated 24h sandbox '{}' created for subagent/experiment work.", safe_id)),
        0.90,
        vec!["sandbox".to_string(), "ephemeral24h".to_string()],
        None,
        None,
        StabilityClass::Ephemeral24h,
        now_utc,
    )?;

    Ok((sandbox_path, node))
}

/// Garbage-collects expired `Ephemeral24h` sandbox `.ai` files older than 24h from `<workspace>/.aif/sandboxes/`.
/// Returns the list of removed sandbox file paths.
pub fn gc_expired_sandboxes(
    workspace_root: &Path,
    keys: &DerivedKeys,
    now_utc: i64,
) -> Result<Vec<PathBuf>, AifError> {
    let sandboxes_dir = workspace_root.join(".aif").join("sandboxes");
    if !sandboxes_dir.exists() {
        return Ok(Vec::new());
    }

    let mut purged = Vec::new();
    for entry in std::fs::read_dir(&sandboxes_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("ai") {
            continue;
        }

        let is_expired = match read_header_v45(&path, keys) {
            Ok((hdr, _)) => {
                // Only auto-sweep Ephemeral24h sandboxes that have not been promoted to TrueVacuum
                let has_tv = hdr
                    .dag_nodes
                    .iter()
                    .any(|n| n.stability_class == StabilityClass::TrueVacuum);
                if has_tv {
                    false
                } else {
                    let newest_ts = hdr
                        .dag_nodes
                        .iter()
                        .map(|n| n.created_at_utc)
                        .max()
                        .unwrap_or(0);
                    let all_ephemeral = !hdr.dag_nodes.is_empty()
                        && hdr
                            .dag_nodes
                            .iter()
                            .all(|n| n.stability_class == StabilityClass::Ephemeral24h);
                    all_ephemeral && (now_utc - newest_ts >= EPHEMERAL_24H_LIFETIME_SECS)
                }
            }
            Err(_) => {
                // Fallback to file mtime if unreadable with current key
                if let Ok(meta) = std::fs::metadata(&path) {
                    if let Ok(modified) = meta.modified() {
                        if let Ok(dur) = modified.duration_since(std::time::UNIX_EPOCH) {
                            now_utc - (dur.as_secs() as i64) >= EPHEMERAL_24H_LIFETIME_SECS
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
        };

        if is_expired {
            std::fs::remove_file(&path)?;
            purged.push(path);
        }
    }

    Ok(purged)
}

/// Forks a clean new `.ai` v4.5 file from a specified `node_hash` checkpoint (`aif naif`).
/// Preserves the causal lineage up to the target node (and its ancestor blocks), giving the fork a fresh `project_uuid`.
pub fn fork_lineage_v45(
    source_file: &Path,
    target_node_prefix: &str,
    out_file: &Path,
    keys: &DerivedKeys,
) -> Result<(AifHeaderV45, DagNodeHeader), AifError> {
    let (src_header, src_blocks, _) = read_or_migrate_v45(source_file, keys)?;
    let target_node = src_header
        .find_node(target_node_prefix)
        .ok_or_else(|| AifError::NotFound(format!("Checkpoint '{}' not found", target_node_prefix)))?
        .clone();

    // Walk DAG backwards from target_node to collect causal ancestor chain
    let mut chain = Vec::new();
    let mut visited = std::collections::BTreeSet::new();
    let mut stack = vec![target_node.node_hash];

    while let Some(cur_hash) = stack.pop() {
        if !visited.insert(cur_hash) {
            continue;
        }
        if let Some(n) = src_header.dag_nodes.iter().find(|x| x.node_hash == cur_hash) {
            chain.push(n.clone());
            if let Some(p) = n.parent_hash {
                stack.push(p);
            }
            if let Some(mp) = n.merge_parent_hash {
                stack.push(mp);
            }
        }
    }
    chain.sort_by_key(|n| n.created_at_utc);

    let mut forked_blocks = BTreeMap::new();
    for node in &chain {
        for bid in &node.block_ids {
            if let Some(pair) = src_blocks.get(bid) {
                forked_blocks.insert(bid.clone(), pair.clone());
            }
        }
    }

    let fork_project_id = out_file
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("forked_project")
        .to_string();

    let forked_header = AifHeaderV45 {
        format_version: FORMAT_VERSION_V45,
        project_id: fork_project_id,
        project_uuid: generate_project_uuid(),
        model_id: src_header.model_id.clone(),
        head_node_hash: Some(target_node.node_hash),
        dag_nodes: chain,
        block_index_map: BTreeMap::new(),
        graph_links: src_header.graph_links.clone(),
        bridges: src_header.bridges.clone(),
        scoped_exports: BTreeMap::new(),
        readonly_locked: false,
        custom_tiers: src_header.custom_tiers.clone(),
        global_metadata: serde_json::json!({
            "forked_from_project": src_header.project_id,
            "forked_from_node": hex::encode(target_node.node_hash),
            "forked_at": chrono::Utc::now().to_rfc3339(),
        }),
    };

    write_file_v45(out_file, forked_header, &forked_blocks, keys)?;
    let (written_hdr, _) = read_header_v45(out_file, keys)?;
    Ok((written_hdr, target_node))
}

/// Walks the causal DAG backwards from HEAD for a given query string (concept, summary, block content, or path).
pub fn blame_dag_v45(
    file_path: &Path,
    query: &str,
    keys: &DerivedKeys,
) -> Result<Vec<DagNodeHeader>, AifError> {
    let (header, blocks, _) = read_or_migrate_v45(file_path, keys)?;
    let q_lower = query.to_lowercase();

    // Walk backwards in reverse chronological / parent order
    let mut matches = Vec::new();
    for node in header.dag_nodes.iter().rev() {
        let mut hit = node.summary.to_lowercase().contains(&q_lower)
            || node.model_slug.to_lowercase().contains(&q_lower)
            || hex::encode(node.node_hash).starts_with(&q_lower);

        if !hit {
            for bid in &node.block_ids {
                if let Some((val, entry)) = blocks.get(bid) {
                    if entry.topic_tags.iter().any(|t| t.to_lowercase().contains(&q_lower))
                        || val.to_string().to_lowercase().contains(&q_lower)
                    {
                        hit = true;
                        break;
                    }
                }
            }
        }

        if hit {
            matches.push(node.clone());
        }
    }

    Ok(matches)
}
