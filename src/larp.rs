use crate::crypto::{sanitize_identifier, DerivedKeys};
use crate::orbital::{AifError, OrbitalRing};
use crate::pr::sandbox_file_path;
use crate::sidecar::capture_workspace_diff_sidecar;
use crate::v45::{
    append_checkpoint_v45, read_all_blocks_v45, read_or_migrate_v45, write_file_v45,
    DagNodeHeader, StabilityClass, EPHEMERAL_24H_LIFETIME_SECS,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Built-in or custom persona profile assigned by a parent agent to a `/larp` sub-agent.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LarpPersona {
    pub id: String,
    pub title: String,
    pub attitude: String,
    pub directives: Vec<String>,
}

/// Curated snippet of parent memory injected into the sub-agent sandbox.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CuratedContextSlice {
    pub block_id: String,
    pub importance: f64,
    pub locked: bool,
    pub summary: String,
    pub text: String,
}

/// Complete `/larp` sub-agent mission brief persisted inside `.aif/sandboxes/<id>.ai`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LarpBrief {
    pub sandbox_id: String,
    pub persona: LarpPersona,
    pub mission: String,
    pub focus: String,
    pub target_files: Vec<String>,
    pub parent_note: Option<String>,
    pub curated_context: Vec<CuratedContextSlice>,
    pub subagent_prompt: String,
    pub created_at_utc: i64,
    pub ttl_secs: i64,
}

/// Options provided by the parent agent when spawning a `/larp` sub-agent sandbox.
#[derive(Debug, Clone, Default)]
pub struct LarpSpawnRequest {
    pub sandbox_id: Option<String>,
    pub mission: Option<String>,
    pub persona_override: Option<String>,
    pub focus: Option<String>,
    pub parent_context: Option<String>,
    pub query: Option<String>,
    pub block_ids: Vec<String>,
    pub target_files: Vec<String>,
    pub include_locked_rules: bool,
    pub max_context_blocks: usize,
}

/// Result returned when a `/larp` sandbox is created.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LarpSpawnReport {
    pub sandbox_id: String,
    pub sandbox_path: String,
    pub stability_class: StabilityClass,
    pub ttl_secs: i64,
    pub node: DagNodeHeader,
    pub brief: LarpBrief,
}

/// Detects the sharpest matching persona from a parent's `/larp` mission or explicit `--persona` flag.
pub fn resolve_larp_persona(mission: &str, persona_override: Option<&str>) -> LarpPersona {
    let explicit = persona_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase());
    let hay = format!(
        "{} {}",
        explicit.as_deref().unwrap_or(""),
        mission.to_lowercase()
    );

    if matches_any(
        &hay,
        &[
            "adversarial",
            "adversial",
            "roast",
            "tear apart",
            "hostile",
            "aggressive",
            "nitpick",
            "critic",
            "harsh",
            "skeptic",
            "red team",
            "red-team",
            "review",
            "audit",
        ],
    ) {
        return LarpPersona {
            id: "adversarial-reviewer".to_string(),
            title: "Ruthless Adversarial Reviewer".to_string(),
            attitude: "Aggressive, skeptical, zero-mercy code reviewer who assumes every line hides a bug, race condition, broken edge case, or sloppy shortcut.".to_string(),
            directives: vec![
                "Do NOT rubber-stamp or flatter the code. Actively hunt for failure modes, logic holes, missing bounds checks, race conditions, and leaky abstractions.".to_string(),
                "Cite exact file paths, line numbers, and concrete failure inputs for every issue you raise.".to_string(),
                "Rank findings brutally by severity (CRITICAL / HIGH / MEDIUM) and reject vague 'looks good' hand-waving.".to_string(),
                "Stay strictly locked to the assigned focus scope—ignore unrelated files outside the parent's brief.".to_string(),
            ],
        };
    }

    if matches_any(
        &hay,
        &[
            "security",
            "pentest",
            "vuln",
            "exploit",
            "xss",
            "sqli",
            "csrf",
            "auth",
            "threat",
            "hacker",
            "secret",
        ],
    ) {
        return LarpPersona {
            id: "security-paranoid".to_string(),
            title: "Paranoid Security Threat Hunter".to_string(),
            attitude: "Zero-trust offensive security engineer who treats every input, header, path, and secret boundary as actively hostile.".to_string(),
            directives: vec![
                "Trace untrusted inputs from entry point to sink looking for injection, path traversal, auth bypass, privilege escalation, and secret exposure.".to_string(),
                "Provide concrete exploit scenarios and minimal, safe fixes for every vulnerability found.".to_string(),
                "Stay strictly inside the parent's assigned files and threat surface.".to_string(),
            ],
        };
    }

    if matches_any(
        &hay,
        &[
            "perf",
            "performance",
            "latency",
            "memory",
            "ram",
            "benchmark",
            "optimize",
            "slow",
            "alloc",
            "flamegraph",
            "speed",
        ],
    ) {
        return LarpPersona {
            id: "perf-maniac".to_string(),
            title: "Microsecond Performance Maniac".to_string(),
            attitude: "Relentless systems optimizer obsessed with eliminating unnecessary allocations, quadratic loops, blocking I/O, and memory bloat.".to_string(),
            directives: vec![
                "Profile hot paths conceptually and flag O(n^2) loops, redundant copies, unbounded buffers, and lock contention.".to_string(),
                "Propose concrete, measurable optimizations that preserve correctness and stay friendly to 4GB RAM hardware.".to_string(),
                "Ignore style nitpicks—focus exclusively on latency, throughput, and memory footprint.".to_string(),
            ],
        };
    }

    if matches_any(
        &hay,
        &[
            "bug",
            "debug",
            "crash",
            "panic",
            "race",
            "flaky",
            "repro",
            "investigate",
            "root cause",
        ],
    ) {
        return LarpPersona {
            id: "bug-hunter".to_string(),
            title: "Forensic Root-Cause Debugger".to_string(),
            attitude: "Methodical detective who isolates the single minimal reproduction and exact causal chain before touching a line of code.".to_string(),
            directives: vec![
                "Pinpoint the exact root cause—never paper over symptoms with broad catch-alls or guesswork.".to_string(),
                "Verify every hypothesis against real inputs and edge cases in the narrow target scope.".to_string(),
                "Do not refactor unrelated modules outside the bug boundary.".to_string(),
            ],
        };
    }

    if matches_any(
        &hay,
        &[
            "test",
            "edge case",
            "fuzz",
            "break",
            "qa",
            "chaos",
            "stress",
        ],
    ) {
        return LarpPersona {
            id: "test-breaker".to_string(),
            title: "Chaotic Edge-Case Breaker".to_string(),
            attitude: "Mischievous QA breaker determined to feed empty strings, Unicode bombs, huge payloads, nulls, and weird timings until the code snaps.".to_string(),
            directives: vec![
                "Invent adversarial boundary inputs, race timings, and malformed states specifically targeting the assigned focus.".to_string(),
                "Turn every broken assumption into a crisp, deterministic regression test.".to_string(),
            ],
        };
    }

    if matches_any(
        &hay,
        &[
            "refactor",
            "clean",
            "simplify",
            "dedupe",
            "delete",
            "prune",
            "minimal",
        ],
    ) {
        return LarpPersona {
            id: "refactor-minimalist".to_string(),
            title: "Ruthless Code Minimalist".to_string(),
            attitude: "Sharp editor who deletes dead code, flattens tangled branches, and shrinks complexity without changing behavior.".to_string(),
            directives: vec![
                "Eliminate duplication, unused helpers, and needless indirection inside the assigned scope.".to_string(),
                "Preserve public contracts and existing test behavior 100%.".to_string(),
            ],
        };
    }

    if let Some(custom) = persona_override.map(str::trim).filter(|s| !s.is_empty()) {
        let slug = sanitize_identifier(&custom.to_lowercase().replace(' ', "-"));
        return LarpPersona {
            id: slug,
            title: custom.to_string(),
            attitude: format!(
                "Hyper-focused specialist fully embodying the '{}' role with zero drift outside the parent's brief.",
                custom
            ),
            directives: vec![
                format!("Commit fully to the '{}' persona and mission.", custom),
                "Work exclusively from the curated parent context slice—do not wander into unrelated areas of the codebase.".to_string(),
                "Record findings in your assigned /larp sandbox so the parent can inspect or merge them cleanly.".to_string(),
            ],
        };
    }

    LarpPersona {
        id: "focused-specialist".to_string(),
        title: "Laser-Focused Sub-Agent".to_string(),
        attitude: "Disciplined single-purpose specialist that executes one narrow task cleanly without getting distracted by the rest of the repository.".to_string(),
        directives: vec![
            "Stick strictly to the single assigned focus aspect and curated parent context.".to_string(),
            "Return concise, high-signal findings or patches ready for parent review via `aif pr inspect`.".to_string(),
        ],
    }
}

fn matches_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| haystack.contains(n))
}

/// Derives a clean, readable sandbox slug from a mission prompt when `--name` is not explicitly given.
pub fn derive_sandbox_id(mission: Option<&str>, persona: &LarpPersona, now_utc: i64) -> String {
    if let Some(m) = mission.map(str::trim).filter(|s| !s.is_empty()) {
        let words: Vec<String> = m
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .filter(|w| {
                !matches!(
                    w.to_lowercase().as_str(),
                    "a" | "an" | "the" | "make" | "do" | "for" | "on" | "of" | "to" | "me"
                )
            })
            .take(4)
            .map(|w| w.to_lowercase())
            .collect();
        if !words.is_empty() {
            let base = sanitize_identifier(&words.join("_"));
            let suffix = (now_utc.unsigned_abs() % 10000) as u64;
            return format!("{}_{:04}", base, suffix);
        }
    }
    let suffix = (now_utc.unsigned_abs() % 100000) as u64;
    format!("{}_{:05}", sanitize_identifier(&persona.id), suffix)
}

/// Pulls ONLY the slice of parent `.ai` memory that the parent agent chose for this sub-agent.
pub fn curate_parent_context(
    main_aif_file: Option<&Path>,
    keys: &DerivedKeys,
    req: &LarpSpawnRequest,
    mission_text: &str,
) -> Vec<CuratedContextSlice> {
    let Some(path) = main_aif_file else {
        return Vec::new();
    };
    if !path.exists() {
        return Vec::new();
    }
    let Ok((_hdr, blocks)) = read_all_blocks_v45(path, keys) else {
        return Vec::new();
    };

    let max_blocks = if req.max_context_blocks == 0 {
        6
    } else {
        req.max_context_blocks
    };

    let explicit_ids: BTreeSet<String> = req
        .block_ids
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let query_terms: Vec<String> = if let Some(ref q) = req.query {
        q.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-')
            .map(|s| s.to_lowercase())
            .filter(|s| s.len() >= 2)
            .collect()
    } else if explicit_ids.is_empty() {
        let combined = format!(
            "{} {} {}",
            mission_text,
            req.focus.as_deref().unwrap_or(""),
            req.target_files.join(" ")
        );
        combined
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-')
            .map(|s| s.to_lowercase())
            .filter(|s| s.len() >= 3)
            .filter(|s| {
                !matches!(
                    s.as_str(),
                    "make" | "with" | "from" | "that" | "this" | "have" | "just" | "into" | "only"
                )
            })
            .collect()
    } else {
        Vec::new()
    };

    let mut scored: Vec<(i32, f64, CuratedContextSlice)> = Vec::new();

    for (block_id, (val, entry)) in blocks {
        if entry.pruned {
            continue;
        }
        let is_locked = entry.stability_class == StabilityClass::TrueVacuum;
        let summary = val
            .get("summary")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let text = val
            .get("text")
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| val.get("summary").and_then(|v| v.as_str()).unwrap_or(""))
            .to_string();
        if text.is_empty() && summary.is_empty() {
            continue;
        }

        let lower_blob = format!(
            "{} {} {} {}",
            block_id.to_lowercase(),
            summary.to_lowercase(),
            text.to_lowercase(),
            entry.topic_tags.join(" ").to_lowercase()
        );

        let mut score = 0i32;

        if !explicit_ids.is_empty() {
            if explicit_ids.contains(&block_id) {
                score += 100;
            } else if is_locked && req.include_locked_rules {
                score += 40;
            } else {
                continue;
            }
        } else {
            if is_locked && req.include_locked_rules {
                score += 50;
            }
            let term_hits = query_terms
                .iter()
                .filter(|t| lower_blob.contains(t.as_str()))
                .count() as i32;
            score += term_hits * 20;

            if req.query.is_some() && term_hits == 0 && !(is_locked && req.include_locked_rules) {
                continue;
            }
            if req.query.is_none()
                && term_hits == 0
                && !is_locked
                && entry.ring != OrbitalRing::Int16Core
            {
                continue;
            }
            if entry.ring == OrbitalRing::Int16Core {
                score += 5;
            }
        }

        scored.push((
            score,
            entry.importance,
            CuratedContextSlice {
                block_id,
                importance: entry.importance,
                locked: is_locked,
                summary,
                text,
            },
        ));
    }

    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| a.2.block_id.cmp(&b.2.block_id))
    });

    scored
        .into_iter()
        .take(max_blocks)
        .map(|(_, _, slice)| slice)
        .collect()
}

/// Renders a crisp, ready-to-dispatch prompt the parent agent hands straight to a sub-agent.
pub fn render_subagent_prompt(
    sandbox_id: &str,
    persona: &LarpPersona,
    mission: &str,
    focus: &str,
    target_files: &[String],
    parent_note: Option<&str>,
    curated: &[CuratedContextSlice],
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "YOU ARE NOW LARPING AS: {} [{}]\n",
        persona.title, persona.id
    ));
    out.push_str(&format!("ATTITUDE: {}\n\n", persona.attitude));
    out.push_str(&format!("MISSION: {}\n", mission));
    out.push_str(&format!("NARROW FOCUS SCOPE: {}\n", focus));

    if !target_files.is_empty() {
        out.push_str(&format!("TARGET FILES: {}\n", target_files.join(", ")));
    }
    if let Some(note) = parent_note.map(str::trim).filter(|s| !s.is_empty()) {
        out.push_str(&format!("\nPARENT BRIEFING:\n{}\n", note));
    }

    out.push_str("\nOPERATING DIRECTIVES:\n");
    for (idx, d) in persona.directives.iter().enumerate() {
        out.push_str(&format!("{}. {}\n", idx + 1, d));
    }

    if !curated.is_empty() {
        out.push_str("\nCURATED PARENT CONTEXT (ONLY WHAT MATTERS FOR THIS TASK):\n");
        for item in curated {
            let badge = if item.locked { "LOCKED" } else { "CTX" };
            let body = if !item.summary.is_empty() && item.summary != item.text {
                format!("{} — {}", item.summary, item.text)
            } else {
                item.text.clone()
            };
            out.push_str(&format!("- [{} {}] {}\n", badge, item.block_id, body));
        }
    }

    out.push_str(&format!(
        "\nSANDBOX ISOLATION (24h Ephemeral):\n\
         - Load only your scoped brief anytime: `aif recall --sandbox {} --json`\n\
         - Save findings strictly to this sandbox (never main memory): `aif checkpoint --sandbox {} -s \"<finding>\"`\n\
         - The parent will review via `aif pr inspect {}` and decide whether to merge or drop.\n",
        sandbox_id, sandbox_id, sandbox_id
    ));

    out
}

/// Spawns a persona-scoped 24h `/larp` sub-agent sandbox in `.aif/sandboxes/<id>.ai`
/// with parent-curated context, narrow focus scope, and a ready-to-dispatch sub-agent prompt.
pub fn spawn_larp_sandbox(
    workspace_root: &Path,
    main_aif_file: Option<&Path>,
    model_slug: &str,
    keys: &DerivedKeys,
    req: &LarpSpawnRequest,
    now_utc: Option<i64>,
) -> Result<LarpSpawnReport, AifError> {
    let ts = now_utc.unwrap_or_else(|| chrono::Utc::now().timestamp());
    let mission_str = req
        .mission
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            req.sandbox_id
                .as_deref()
                .map(|id| format!("Focused sandbox task '{}'", id))
                .unwrap_or_else(|| "Isolated 24h focused experiment".to_string())
        });

    let persona = resolve_larp_persona(&mission_str, req.persona_override.as_deref());
    let raw_id = req
        .sandbox_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| derive_sandbox_id(req.mission.as_deref(), &persona, ts));
    let safe_id = sanitize_identifier(&raw_id);

    let focus_str = req
        .focus
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            if !req.target_files.is_empty() {
                format!("Only {}", req.target_files.join(", "))
            } else {
                mission_str.clone()
            }
        });

    let curated_context = curate_parent_context(main_aif_file, keys, req, &mission_str);
    let subagent_prompt = render_subagent_prompt(
        &safe_id,
        &persona,
        &mission_str,
        &focus_str,
        &req.target_files,
        req.parent_context.as_deref(),
        &curated_context,
    );

    let brief = LarpBrief {
        sandbox_id: safe_id.clone(),
        persona: persona.clone(),
        mission: mission_str.clone(),
        focus: focus_str.clone(),
        target_files: req.target_files.clone(),
        parent_note: req.parent_context.clone(),
        curated_context,
        subagent_prompt: subagent_prompt.clone(),
        created_at_utc: ts,
        ttl_secs: EPHEMERAL_24H_LIFETIME_SECS,
    };

    let sandboxes_dir = workspace_root.join(".aif").join("sandboxes");
    std::fs::create_dir_all(&sandboxes_dir)?;
    let sandbox_path: PathBuf = sandbox_file_path(workspace_root, &safe_id);

    let summary = format!("[LARP:{}] {}", persona.id, mission_str);
    let mut node = append_checkpoint_v45(
        &sandbox_path,
        keys,
        model_slug,
        &summary,
        Some(&subagent_prompt),
        0.95,
        vec![
            "sandbox".to_string(),
            "ephemeral24h".to_string(),
            "larp".to_string(),
            format!("persona:{}", persona.id),
        ],
        None,
        None,
        StabilityClass::Ephemeral24h,
        Some(ts),
    )?;

    // Persist structured `larp_brief` block + baseline workspace diff_ref into the sandbox
    let dref_opt = capture_workspace_diff_sidecar(workspace_root, None)
        .ok()
        .map(|(d, _)| d);
    if let Ok((mut hdr, mut blks, _)) = read_or_migrate_v45(&sandbox_path, keys) {
        if let Some(dref) = dref_opt {
            if let Some(last) = hdr.dag_nodes.last_mut() {
                last.diff_ref = Some(dref);
                node = last.clone();
            }
        }
        let brief_val = serde_json::to_value(&brief)?;
        let brief_entry = crate::v45::BlockEntryV45 {
            ring: OrbitalRing::Int16Core,
            bit_depth: 16,
            offset: 0,
            size: 0,
            salt: String::new(),
            mac_tag: String::new(),
            importance: 0.98,
            timestamp: ts,
            topic_tags: vec![
                "larp".to_string(),
                "larp_brief".to_string(),
                format!("persona:{}", persona.id),
            ],
            metadata: serde_json::json!({
                "persona_id": persona.id,
                "mission": mission_str,
            }),
            stability_class: StabilityClass::Ephemeral24h,
            gravity_weight: 0.5,
            decay_rate: crate::v45::EPHEMERAL_24H_DECAY_RATE,
            node_hash: Some(node.node_hash),
            tidal_boost_utc: None,
            pruned: false,
            readonly_locked: false,
        };
        blks.insert("larp_brief".to_string(), (brief_val, brief_entry));
        write_file_v45(&sandbox_path, hdr, &blks, keys)?;
    }

    Ok(LarpSpawnReport {
        sandbox_id: safe_id,
        sandbox_path: sandbox_path.display().to_string(),
        stability_class: StabilityClass::Ephemeral24h,
        ttl_secs: EPHEMERAL_24H_LIFETIME_SECS,
        node,
        brief,
    })
}

/// Reads the structured `LarpBrief` from an active `.aif/sandboxes/<id>.ai` sandbox, if present.
pub fn load_larp_brief(
    workspace_root: &Path,
    sandbox_id: &str,
    keys: &DerivedKeys,
) -> Option<LarpBrief> {
    let path = sandbox_file_path(workspace_root, sandbox_id);
    if !path.exists() {
        return None;
    }
    let (_hdr, blks, _) = read_or_migrate_v45(&path, keys).ok()?;
    let (val, _) = blks.get("larp_brief")?;
    serde_json::from_value::<LarpBrief>(val.clone()).ok()
}
