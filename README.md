# .ai-format (AIF v4.5)

<p align="center">
  <a href="https://ai.sednium.com">
    <img src="logo.png" width="160" alt=".ai-format Logo" />
  </a>
</p>

<p align="center">
  <a href="https://ai.sednium.com"><strong>ai.sednium.com</strong></a>
</p>

<p align="center">
  <a href="LICENSE.md"><img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License: MIT" /></a>
  <a href="CODE_OF_CONDUCT.md"><img src="https://img.shields.io/badge/Code%20of%20Conduct-Sednium-purple.svg" alt="Code of Conduct" /></a>
  <a href="TERMS_AND_CONDITIONS.md"><img src="https://img.shields.io/badge/Terms-Sednium-green.svg" alt="Terms and Conditions" /></a>
  <img src="https://img.shields.io/badge/Rust-100%25%20Passing-brightgreen.svg" alt="Rust Build Status" />
  <img src="https://img.shields.io/badge/Version-4.5%20(Rust)-orange.svg" alt="AIF v4.5" />
</p>

**Author**: Bhoid

---

> **Deterministic, model-agnostic, local-first encrypted version control, thermodynamic agent memory, and gravitational cross-project bridges for LLMs and autonomous agents.**

## What is AIF v4.5?

AIF (`.ai` v4.5) is a standalone, local-first Rust engine and CLI (`aif`) that gives any AI coding agent or local LLM an encrypted, Git-like causal memory graph paired with a zero-bloat external file-diff sidecar store. Designed for constrained 4GB RAM Linux environments (streaming 64KB I/O, bounded buffers, minimal crates, zero-copy/seekable reads), `.ai` v4.5 runs cleanly in both Git repositories and non-Git document folders (`.xlsx`, `.docx`, `.pdf`).

### Core Capabilities in v4.5

- **Causal Lineage DAG Headers (`0x0405`)**: Every checkpoint records a BLAKE3 `node_hash`, `parent_hash`, `merge_parent_hash`, `model_slug`, `created_at_utc`, `stability_class`, `gravity_weight`, `decay_rate`, and a 32-byte `diff_ref` pointer. Legacy `AIF\x03` / `AIF\x04` (v4.0/v4.1) files auto-migrate deterministically without corrupting existing encrypted payloads.
- **ChaCha20-Poly1305 AEAD + Zstd**: Every block is compressed with Zstd (level 3) and sealed with authenticated ChaCha20-Poly1305 + HMAC-SHA256 headers. Zero plaintext payloads ever touch disk.
- **True Vacuum (`TV`) State (`aif tv`)**: Collapses critical rules, schemas, or formulas into immutable, zero-decay (`decay_rate = 0.0`, `gravity_weight = ∞`) lossless `INT16_CORE` nodes. Rejects in-place mutation unless forked via `aif naif` or explicitly unlocked via Hawking Evaporation (`aif tv --evaporate <hash> --confirm`). Warns if >25% of active nodes are TV-locked.
- **Ephemeral 24-Hour Sandboxes (`aif larp` & `aif pr`)**: Spawns isolated `Ephemeral24h` sandbox `.ai` files under `.aif/sandboxes/` that decay rapidly (`INT16_CORE -> INT8_RING -> INT2_CRUST -> prune`) within 24 hours and auto-sweep via `aif gc` unless promoted into main via `aif pr merge`.
- **External File-Diff Sidecar Store (`.aif/objects/`)**: Content-addressed BLAKE3 + Zstd storage (`<workspace>/.aif/objects/<first_2>/<rest_62>.zst`) storing unified text diffs for code/text and compressed blob snapshots for binary enterprise documents (`.xlsx`, `.docx`, `.pdf`). Automatically stashes dirty uncommitted workspace files before any rewind (`aif naif --sync-files` or `aif blame --revert`).
- **Bridge Nexus v2 (`~/.aif/bridges.idx`)**: Maps persistent `project_uuid -> canonical_local_path` so moving or renaming folders never breaks cross-project bridges. Enforces strict **scoped ChaCha20-Poly1305 subkey isolation** (derived via BLAKE3 KDF per bridge so external projects can decrypt ONLY the bridged cluster) and **Tidal Heating** (actively queried bridged nodes resist decaying below `INT8_RING`).
- **Interactive OpenCode-Style Terminal UI (`aif` / `aif tui`)**: Running bare `aif` in an interactive terminal opens a dark-mode multi-pane TUI with switchable views (`[1] Memory & DAG`, `[2] Sandboxes / PR`, `[3] Bridges v2`, `[4] Sidecar Diffs`), a live slash-command autocomplete palette (`/checkpoint`, `/tv`, `/evaporate`, `/naif`, `/larp`, `/pr merge`, `/blame`, `/gc`), plain-text quick checkpointing, and single-key shortcuts (`j`/`k`, `c`, `t`, `l`, `m`, `g`, `?`).

---

## Quick Setup

### Method 1: One-Line Terminal Installer

**Linux & macOS:**
```bash
curl -fsSL https://ai.sednium.com/install.sh | sh
```

**Windows (PowerShell):**
```powershell
irm https://ai.sednium.com/install.ps1 | iex
```

**From Source (Cargo):**
```bash
cargo install --git https://github.com/CoderBhoid/ai-format.git
```

---

### Method 2: Universal Agent Setup Prompt (Model- & Harness-Agnostic)

Copy and paste this prompt into **any** AI coding agent or local model (Claude Code, OpenCode, Cursor, Codex, Gemini CLI, Copilot, Windsurf, or compact 1B–7B local/flash models):

```text
Set up AI Format (.ai v4.5) in this workspace as my persistent, encrypted memory and checkpoint system.

Rules:
- Use your available terminal and file tools. If you lack terminal access, output the exact commands for me to run and wait for my output.
- Work cleanly on my OS (Linux, macOS, or Windows) in both Git repositories and non-Git document folders (e.g. .xlsx, .docx, .pdf).

Step 1 — Install or Verify `aif` CLI (v4.5+):
Run `aif --version`. If missing or older than 4.5.0, install it:
- Linux/macOS: `curl -fsSL https://ai.sednium.com/install.sh | sh`
- Windows PowerShell: `irm https://ai.sednium.com/install.ps1 | iex`
- Fallback (from source): `cargo install --git https://github.com/CoderBhoid/ai-format.git`

Step 2 — Initialize Encrypted Store & External Diff Sidecar:
1. Run `aif init` in the workspace root. This creates an encrypted `.ai` v4.5 file (ChaCha20-Poly1305 AEAD), initializes `.aif/objects/` (BLAKE3+zstd file-diff sidecar), registers a persistent UUID in `~/.aif/bridges.idx`, and adds `.aif/` to `.gitignore` if Git is present.
2. Never commit encryption keys (`*.key`) or dump plaintext memory to disk. Raw file diffs always stay in `.aif/objects/`, never inside `.ai`.

Step 3 — Register Operating Protocol:
Check for an existing instruction file (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.cursorrules`, `.windsurfrules`, `.github/copilot-instructions.md`). Append the protocol below to whichever exists; if none exist, create `AGENTS.md`:

- Session Start: Run `aif recall --core-and-bridge` before editing files.
- Checkpoints: After meaningful work, run `aif checkpoint --model "<your-model-id>" --summary "<what changed>"`.
- Triggers (handle as slash commands or plain-text requests):
  * `/tv` -> `aif tv` (lock checkpoint into immutable, zero-decay True Vacuum; unlock with `aif tv --evaporate <hash> --confirm`).
  * `/naif` -> `aif naif <hash> --sync-files` (fork a clean `.ai` lineage and safely rewind workspace files with auto-stash).
  * `/larp` -> `aif larp --name <id>` (spawn an isolated 24-hour decaying sandbox in `.aif/sandboxes/`).
  * `/pr` -> `aif pr list|inspect|merge|drop` (review and merge sandbox memories + diff into main).
  * `/blame` -> `aif blame <query-or-path>` (trace causal DAG; `--revert <hash>` rolls back safely).
  * `/bridge` & `/cherrypick` -> `aif bridge link|list|heat|prune` and `aif cherrypick <uuid> <hash> [--with-diff]`.

Step 4 — Verify:
Run `aif checkpoint --summary "Genesis checkpoint" --json`, confirm the `.ai` file exists and is encrypted, and report the `aif` version, updated instruction file, and genesis node hash.
```

---

### Method 3: Manual Developer Build

```bash
git clone https://github.com/CoderBhoid/ai-format.git
cd ai-format
cargo test
cargo build --release
./ai.sh init --project my_project --model default
```

---

## CLI Command Reference (`aif` v4.5)

All v4.5 commands support `--json` for structured machine-readable output across external agent harnesses and scripts.

| Command | Action |
| :--- | :--- |
| `aif init [--project <p>] [--model <m>] [--isolated-key]` | Initialize `.ai` v4.5 store, `.aif/objects/` sidecar, `~/.aif/bridges.idx` UUID entry, and optional Git post-commit hook. |
| `aif checkpoint [--model <slug>] [--summary "..."] [--sandbox <id>]` | Append a Causal Lineage DAG checkpoint and capture a BLAKE3+zstd `.aif/objects/` workspace diff sidecar. |
| `aif tv [<node_hash>] [--evaporate <node_hash> --confirm]` | Collapse a node (or HEAD) into immutable `TrueVacuum` (`gravity = ∞`, `decay = 0.0`). Use `--evaporate <hash> --confirm` for audited Hawking Evaporation. |
| `aif naif <node_hash> [--out <file.ai>] [--sync-files]` | Fork a clean `.ai` v4.5 lineage from `<node_hash>` and optionally sync workspace files via `diff_ref` (auto-stashes dirty state first). |
| `aif larp [--name <id>] [--model <slug>]` | Spawn an isolated 24-hour decaying `Ephemeral24h` sandbox in `.aif/sandboxes/<id>.ai`. |
| `aif pr [list \| inspect <id> \| merge <id> \| drop <id>]` | Review surviving `INT16_CORE` memories + unified workspace diffs from a sandbox and merge into main (`merge_parent_hash`). |
| `aif blame <query-or-path> [--revert <node_hash>]` | Walk the causal DAG backwards by concept, block, or file path; `--revert` safely rolls back workspace state with auto-stash. |
| `aif bridge [link \| list \| heat \| prune]` | Manage Bridge Nexus v2 links, scoped ChaCha20-Poly1305 bridge keys, tidal heating inspection, and dead-bridge pruning. |
| `aif cherrypick <project_uuid> <node_hash> [--with-diff]` | Graft a bridged cluster (and optional sidecar file diff) from another project using only its scoped read-only bridge subkey. |
| `aif gc` | Sweep expired 24-hour sandboxes and unreferenced `.aif/objects/` sidecar blobs. |
| `aif update [--check \| --migrate-only]` | Fetch latest GitHub release & repo file changes and auto-migrate local `.ai` databases (with `.bak` backup) to v4.5. |
| `aif recall [--core-and-bridge] [--query <term>] [--block <id>] [--header]` | Partial Envelope Unpacking of v3, v4, and v4.5 blocks via direct byte-offset seeks. |
| `aif optimize [--keywords "<k1,k2>"]` | Sync Bridge v2 tidal heating timestamps and execute thermodynamic decay across orbital rings. |
| `aif note` / `aif scratch` / `aif reweight` / `aif watch` | Backward-compatible cognitive note, interrupt scratch protection, ring reweighting (guarded by TrueVacuum immutability), and signal trap daemon. |

---

## Architecture Overview

### 1. Three Orbital Gravity Rings & Thermodynamic Stability
```text
+-----------------------------------------------------------------------+
|  BLUE CRUST (INT2_CRUST, S_attn < 0.30)  — Deep gist summaries        |
|    +---------------------------------------------------------------+  |
|    |  MIDDLE RING (INT8_RING, 0.30..0.70) — Stop-words pruned      |  |
|    |    (Tidal Heating clamps actively bridged nodes >= INT8_RING) |  |
|    |    +-------------------------------------------------------+  |  |
|    |    |  RED CORE (INT16_CORE, >= 0.70) — Full fidelity       |  |  |
|    |    |  TRUE VACUUM (gravity = ∞, decay = 0.0, immutable)    |  |  |
|    |    +-------------------------------------------------------+  |  |
|    +---------------------------------------------------------------+  |
+-----------------------------------------------------------------------+
```

### 2. Zero-Bloat External Diff Sidecar (`.aif/objects/`)
- Raw code diffs and binary snapshots NEVER enter `.ai` files.
- `.ai` checkpoints store only a 32-byte BLAKE3 `diff_ref` pointing to `<workspace>/.aif/objects/<first_2_hex>/<remaining_62_hex>.zst`.
- Text/code files store unified diffs + deduplicated content-addressed blobs; binary documents (`.xlsx`, `.docx`, `.pdf`) store Zstd (level 3) blob snapshots with file manifest metadata.
- Respects `.gitignore` and `.aifignore` and skips `target/`, `node_modules/`, `.git/`, and files >25MB by default.
- Before any file rewind (`aif naif --sync-files` or `aif blame --revert`), dirty uncommitted files are automatically stashed into `.aif/recovery_stashes.json` so user work is never lost.

### 3. Bridge Nexus v2 & Scoped Key Isolation
- `~/.aif/bridges.idx` assigns each workspace a persistent 16-byte `project_uuid` mapped to its canonical path, keeping bridges intact across folder moves/renames.
- Bridged nodes are exported into read-only sealed ChaCha20-Poly1305 capsules encrypted with a **scoped bridge subkey** (`BLAKE3 KDF(project_key, bridge_id)`). Consumer projects can decrypt ONLY the explicitly bridged cluster and NEVER gain access to unbridged private clusters in the source `.ai` file.

---

## Repository Structure

```text
.
├── Cargo.toml                  # Rust crate manifest (aif v4.5.0)
├── src/
│   ├── lib.rs                  # Public library exports
│   ├── crypto.rs               # ChaCha20-Poly1305 AEAD, BLAKE3 KDF, Zstd, legacy v3/v4 ciphers
│   ├── orbital.rs              # Orbital rings, v3/v4 binary compatibility, AifError
│   ├── v45.rs                  # v4.5 Causal Lineage DAG, v4.1->v4.5 migration, TV & Ephemeral24h physics
│   ├── sidecar.rs              # .aif/objects/ BLAKE3+Zstd hybrid diff store & atomic auto-stash rewind
│   ├── bridge_v2.rs            # Bridge Nexus v2 (~/.aif/bridges.idx), scoped key isolation, tidal heating
│   ├── bridge.rs               # Legacy v4 bridge compatibility
│   ├── pr.rs                   # Ephemeral24h sandbox PR workflows (list/inspect/merge/drop)
│   ├── interrupt.rs            # Scratch buffer and SIGINT/SIGTERM emergency flush
│   ├── config.rs               # Workspace config & instruction file auto-detection
│   └── main.rs                 # Clap v4.5 CLI with global --json output
├── tests/
│   ├── integration_v4.rs       # Legacy v3/v4 compatibility suite (5 tests)
│   ├── phase1_v45_core.rs      # DAG headers, migration, TV 365-day zero-decay, Ephemeral24h 24h decay
│   ├── phase2_sidecar.rs       # Hybrid text + XLSX/DOCX rewind, auto-stash, ignore rules, RSS check
│   ├── phase3_bridge_v2.rs     # Folder relocation, scoped key isolation, tidal heating, cherrypick
│   └── phase4_cli_e2e.rs       # Full compiled CLI binary end-to-end verification
├── install.sh / install.ps1    # POSIX & PowerShell installers
└── ai.sh / ai.bat              # Local release build wrappers
```

---

## Testing

```bash
cargo test
```

## License

MIT License — see [LICENSE.md](LICENSE.md). Community & usage policies: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), [TERMS_AND_CONDITIONS.md](TERMS_AND_CONDITIONS.md).

<p align="center">Built with ❤️ by <a href="https://github.com/CoderBhoid">Bhoid</a></p>
