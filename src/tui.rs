use crate::bridge_v2::*;
use crate::crypto::*;
use crate::larp::*;
use crate::orbital::*;
use crate::pr::*;
use crate::sidecar::*;
use crate::update::*;
use crate::v45::*;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Clear, List, ListItem, ListState, Paragraph, Tabs, Wrap,
};
use ratatui::{Frame, Terminal};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

// OpenCode-inspired dark obsidian + Algerian Coral palette matching ai.sednium.com
const BG_CANVAS: Color = Color::Rgb(16, 15, 15);
const BG_SURFACE: Color = Color::Rgb(23, 22, 22);
const BG_SELECTED: Color = Color::Rgb(36, 33, 32);
const BORDER_SUBTLE: Color = Color::Rgb(51, 48, 46);
const BORDER_ACTIVE: Color = Color::Rgb(249, 92, 75);
const TEXT_PRIMARY: Color = Color::Rgb(248, 246, 245);
const TEXT_SECONDARY: Color = Color::Rgb(200, 194, 190);
const TEXT_MUTED: Color = Color::Rgb(145, 138, 134);
const CORAL: Color = Color::Rgb(249, 92, 75);
const EMERALD: Color = Color::Rgb(74, 222, 128);
const AMBER: Color = Color::Rgb(251, 191, 36);
const SKY: Color = Color::Rgb(96, 165, 250);

// Exact 96x96 RLE bitmap of the official AIF exploding-star logo (icon.png)
// '.' = empty, 'a'..'e' = AIF coral-red star rays (#f95c4b), 'w'..'z' = pure white inner star (#ffffff)
const LOGO_GRID_SIZE: usize = 96;
const LOGO_RLE: &str = "431.ab94.2b94.2c94.cd94.2d94.de94.2eb92.b2eb92.b2ec92.c2ec92.d2ed92.d3e92.4ea90.b4eb90.b4ec90.c4ec90.c4ed90.d4ed90.d5e90.6eb88.b6eb88.b6ec70.c17.c6ec17.c53.db15.c6ed15.bdb53.bec14.d6ed14.ceb55.ceda12.8e13.dec57.d2eb10.a8eb10.b2ed58.a3ec9.b8eb9.c3eb59.b3edb7.c8ec7.ad3ec61.c4eb6.c8ed6.b4ed63.d4ec5.d8ed5.c4ed64.b5edb3.d9e3.ad2ex2eb65.b6ec2.10eb.b2exz2ec67.c6edb10ebc2eyzxed69.d20e2zy2ea69.b3ex14ey3z2eb71.c3eyx11ey3zxec73.d2exzy8ex4zyed74.b3ey2z6ey5z2eba66.ab2c2d6e3zx2ex6z6ed2c2b54.2b2cd14e3z2y6zy12e2dc2b41.2b2c2d20ey9zy20ed2c2b28.2bc2d28ey8z27e2dc2b15.ab2c2d34ey7zx33e2d2cba8.2bc2d34ex7zy35e2dc2b14.2b2cd28e8zy29ed2c2b26.ab2c2d20ey9zy21e2d2cba39.2b2c2d12ex6z2y3z15ed2c2b53.2bc2d6e6zx2ey3z7e2d2cba65.2b2ey4zy6e2zy3ecb73.cey4zy8eyzx2ed73.b2e4z11exy3ec71.b2e3zy14ex3eb70.dey2zx19ed69.cexzy2edb10ecd6ed67.b2ezx2ec2.10eb.c6ec65.a2ex3eb3.d9e3.bd5eb64.d4eda4.d8ed5.d4ed63.c4ec6.c8ed6.c4ec61.b3edb7.c8ec7.bd3eb60.d2ed9.b8ec9.c3eb58.d2ec10.b8eb10.b2ed57.cedb12.8ea11.adec55.bec14.d7e14.ceb54.db15.d6ed15.bda52.ca16.c6ec17.c70.b6ec88.b6eb89.6eb89.6e90.d4ed90.c4ed90.c4ec90.b4ec90.b4eb91.4ea91.d3e92.d2ed92.c2ec92.b2ec92.b2eb93.2eb93.de94.2d94.cd94.2c94.bc94.2b431.";

/// Decodes the 96x96 RLE-compressed AIF exploding-star logo bitmap into a flat buffer.
pub fn decode_aif_logo_mask() -> Vec<u8> {
    let mut out = vec![0u8; LOGO_GRID_SIZE * LOGO_GRID_SIZE];
    let mut write_idx = 0usize;
    let mut count: usize = 0;

    for b in LOGO_RLE.bytes() {
        if b.is_ascii_digit() {
            count = count * 10 + (b - b'0') as usize;
        } else {
            let reps = if count == 0 { 1 } else { count };
            count = 0;
            let lvl = match b {
                b'.' => 0,
                b'a' => 1,
                b'b' => 2,
                b'c' => 3,
                b'd' => 4,
                b'e' => 5,
                b'w' => 6,
                b'x' => 7,
                b'y' => 8,
                b'z' => 9,
                _ => 0,
            };
            for _ in 0..reps {
                if write_idx < out.len() {
                    out[write_idx] = lvl;
                    write_idx += 1;
                }
            }
        }
    }
    out
}

/// Renders the exact red-and-white AIF exploding-star ASCII logo into styled Ratatui lines.
pub fn build_aif_logo_lines(mask: &[u8], rows: usize, cols: usize, anim_tick: u64) -> Vec<Line<'static>> {
    const RED_GLYPHS: &[u8] = b" .,:;+=*#%@";
    const WHITE_GLYPHS: &[u8] = b" .:+*#%@WM";

    let mut lines = Vec::with_capacity(rows);
    let t = (anim_tick as f64) * 0.22;

    for r in 0..rows {
        let ny = ((r as f64 + 0.5) / rows as f64) * 2.0 - 1.0;
        let gy = (((ny + 1.0) * 0.5 * LOGO_GRID_SIZE as f64) as usize).min(LOGO_GRID_SIZE - 1);
        let mut spans: Vec<Span<'static>> = Vec::with_capacity(cols);

        for c in 0..cols {
            let nx = ((c as f64 + 0.5) / cols as f64) * 2.0 - 1.0;
            let gx = (((nx + 1.0) * 0.5 * LOGO_GRID_SIZE as f64) as usize).min(LOGO_GRID_SIZE - 1);
            let lvl = mask.get(gy * LOGO_GRID_SIZE + gx).copied().unwrap_or(0);

            if lvl == 0 {
                spans.push(Span::raw(" "));
                continue;
            }

            let dist = (nx * nx + ny * ny).sqrt();
            let pulse = 0.5 + 0.5 * (dist * 8.0 - t).sin();

            if lvl >= 6 {
                // Pure white inner 4-pointed star core (#ffffff)
                let base = (lvl - 5) as f64 / 4.0;
                let energy = (base * 0.82 + pulse * 0.18).clamp(0.0, 1.0);
                let idx = ((0.45 + energy * 0.55) * (WHITE_GLYPHS.len() - 1) as f64) as usize;
                let ch = WHITE_GLYPHS[idx.min(WHITE_GLYPHS.len() - 1)] as char;
                let color = if energy > 0.62 {
                    Color::Rgb(255, 255, 255)
                } else {
                    Color::Rgb(255, 232, 228)
                };
                spans.push(Span::styled(
                    ch.to_string(),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ));
            } else {
                // Official AIF coral-red 8-pointed exploding star rays (#f95c4b)
                let base = lvl as f64 / 5.0;
                let energy = (base * 0.78 + pulse * 0.22).clamp(0.0, 1.0);
                let idx = ((0.25 + energy * 0.75) * (RED_GLYPHS.len() - 1) as f64) as usize;
                let ch = RED_GLYPHS[idx.min(RED_GLYPHS.len() - 1)] as char;
                let color = if energy > 0.86 {
                    Color::Rgb(255, 129, 115)
                } else if energy > 0.64 {
                    CORAL
                } else if energy > 0.42 {
                    Color::Rgb(229, 71, 55)
                } else {
                    Color::Rgb(175, 44, 34)
                };
                spans.push(Span::styled(ch.to_string(), Style::default().fg(color)));
            }
        }
        lines.push(Line::from(spans));
    }

    lines
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TuiTab {
    Home = 0,
    MemoryDag = 1,
    Sandboxes = 2,
    Bridges = 3,
    SidecarDiff = 4,
}

impl TuiTab {
    pub const ALL: [TuiTab; 5] = [
        TuiTab::Home,
        TuiTab::MemoryDag,
        TuiTab::Sandboxes,
        TuiTab::Bridges,
        TuiTab::SidecarDiff,
    ];

    pub fn title(self) -> &'static str {
        match self {
            TuiTab::Home => "0 Home",
            TuiTab::MemoryDag => "1 Memory & DAG",
            TuiTab::Sandboxes => "2 Sandboxes / PR",
            TuiTab::Bridges => "3 Bridges v2",
            TuiTab::SidecarDiff => "4 Sidecar Diffs",
        }
    }

    pub fn next(self) -> Self {
        match self {
            TuiTab::Home => TuiTab::MemoryDag,
            TuiTab::MemoryDag => TuiTab::Sandboxes,
            TuiTab::Sandboxes => TuiTab::Bridges,
            TuiTab::Bridges => TuiTab::SidecarDiff,
            TuiTab::SidecarDiff => TuiTab::Home,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            TuiTab::Home => TuiTab::SidecarDiff,
            TuiTab::MemoryDag => TuiTab::Home,
            TuiTab::Sandboxes => TuiTab::MemoryDag,
            TuiTab::Bridges => TuiTab::Sandboxes,
            TuiTab::SidecarDiff => TuiTab::Bridges,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusTone {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone, Copy)]
pub struct SlashCommandSpec {
    pub name: &'static str,
    pub usage: &'static str,
    pub description: &'static str,
}

pub const SLASH_COMMANDS: &[SlashCommandSpec] = &[
    SlashCommandSpec {
        name: "/checkpoint",
        usage: "/checkpoint <summary>",
        description: "Save a Causal DAG checkpoint + workspace diff sidecar",
    },
    SlashCommandSpec {
        name: "/tv",
        usage: "/tv [hash] [--locked]",
        description: "Pin node to zero-decay True Vacuum (editable; add --locked for read-only)",
    },
    SlashCommandSpec {
        name: "/locked",
        usage: "/locked | /unlock",
        description: "Lock the .ai file as strictly read-only (editable: false) or unlock it",
    },
    SlashCommandSpec {
        name: "/evaporate",
        usage: "/evaporate <hash>",
        description: "Hawking Evaporation: downgrade/unlock a True Vacuum node back to Standard",
    },
    SlashCommandSpec {
        name: "/naif",
        usage: "/naif <hash>",
        description: "Fork a clean v4.5 lineage file from a checkpoint",
    },
    SlashCommandSpec {
        name: "/larp",
        usage: "/larp [mission or name]",
        description: "Spawn a persona-scoped 24h sub-agent sandbox (e.g. /larp make an adversarial review)",
    },
    SlashCommandSpec {
        name: "/pr merge",
        usage: "/pr merge <id>",
        description: "Promote surviving sandbox memories into main lineage",
    },
    SlashCommandSpec {
        name: "/pr drop",
        usage: "/pr drop <id>",
        description: "Discard an Ephemeral24h sandbox cleanly",
    },
    SlashCommandSpec {
        name: "/blame",
        usage: "/blame <query>",
        description: "Filter causal DAG nodes matching a concept, hash, or file",
    },
    SlashCommandSpec {
        name: "/clear",
        usage: "/clear",
        description: "Clear active DAG search filter",
    },
    SlashCommandSpec {
        name: "/bridge heat",
        usage: "/bridge heat",
        description: "Refresh Bridge Nexus v2 tidal heating status",
    },
    SlashCommandSpec {
        name: "/bridge prune",
        usage: "/bridge prune",
        description: "Prune dead bridges whose source capsules no longer exist",
    },
    SlashCommandSpec {
        name: "/optimize",
        usage: "/optimize",
        description: "Run thermodynamic decay + tidal heating sync",
    },
    SlashCommandSpec {
        name: "/gc",
        usage: "/gc",
        description: "Sweep expired 24h sandboxes and unreferenced sidecars",
    },
    SlashCommandSpec {
        name: "/update",
        usage: "/update",
        description: "Migrate local .ai databases to latest v4.5 and check GitHub",
    },
    SlashCommandSpec {
        name: "/refresh",
        usage: "/refresh",
        description: "Reload encrypted workspace state from disk",
    },
    SlashCommandSpec {
        name: "/project",
        usage: "/project <name|uuid>",
        description: "Switch active project from ~/.aif/bridges.idx",
    },
    SlashCommandSpec {
        name: "/open",
        usage: "/open <name|uuid|path>",
        description: "Open a project by name, UUID, workspace dir, or .ai path",
    },
    SlashCommandSpec {
        name: "/cd",
        usage: "/cd <workspace_path>",
        description: "Switch into a workspace directory and open/init its AIF store",
    },
    SlashCommandSpec {
        name: "/dir",
        usage: "/dir <workspace_path>",
        description: "Switch into a workspace directory and open/init its AIF store",
    },
    SlashCommandSpec {
        name: "/list",
        usage: "/list",
        description: "List global registered projects and switch to Bridges view",
    },
    SlashCommandSpec {
        name: "/home",
        usage: "/home",
        description: "Show centered AIF exploding-star ASCII home screen",
    },
    SlashCommandSpec {
        name: "/help",
        usage: "/help",
        description: "Toggle keyboard shortcuts & command reference overlay",
    },
    SlashCommandSpec {
        name: "/quit",
        usage: "/quit",
        description: "Exit the AIF terminal interface",
    },
];

/// Returns matching slash commands for the current command-bar input.
pub fn matching_slash_commands(input: &str) -> Vec<&'static SlashCommandSpec> {
    let trimmed = input.trim_start();
    if !trimmed.starts_with('/') {
        return Vec::new();
    }
    let needle = trimmed.to_lowercase();
    SLASH_COMMANDS
        .iter()
        .filter(|spec| {
            let name_l = spec.name.to_lowercase();
            name_l.starts_with(&needle)
                || needle.starts_with(&name_l)
                || spec.description.to_lowercase().contains(needle.trim_start_matches('/'))
        })
        .collect()
}

pub struct TuiApp {
    pub workspace_root: PathBuf,
    pub project_id: String,
    pub model_id: String,
    pub aif_file: PathBuf,
    pub aif_home: PathBuf,
    pub idx_path: PathBuf,
    pub keys: DerivedKeys,

    pub header: Option<AifHeaderV45>,
    pub blocks: BTreeMap<String, (serde_json::Value, BlockEntryV45)>,
    pub sandboxes: Vec<SandboxSummary>,
    pub sandbox_inspection: Option<SandboxInspection>,
    pub bridges_heat: Vec<BridgeHeatStatus>,
    pub registered_projects: Vec<ProjectRegistryEntry>,
    pub selected_diff_bundle: Option<SidecarSnapshotBundle>,

    pub active_tab: TuiTab,
    pub input_mode: InputMode,
    pub command_input: String,
    pub palette_selected: usize,
    pub filter_query: Option<String>,
    pub show_help: bool,
    pub should_quit: bool,

    pub dag_selected: usize,
    pub sandbox_selected: usize,
    pub bridge_selected: usize,
    pub inspector_scroll: u16,

    pub logo_mask: Vec<u8>,
    pub anim_tick: u64,

    pub status_message: String,
    pub status_tone: StatusTone,
}

impl TuiApp {
    /// Initializes TUI state for a workspace (auto-initializes `.ai` v4.5 store if missing).
    pub fn new(
        workspace_root: PathBuf,
        project_id: String,
        model_id: String,
        aif_home: PathBuf,
        idx_path: PathBuf,
        keys: DerivedKeys,
    ) -> Result<Self, AifError> {
        let cfg = crate::config::load_config();
        let _ = crate::config::ensure_project_tier_dirs(
            &workspace_root,
            &project_id,
            &cfg.custom_tiers,
        );
        let aif_file =
            crate::config::resolve_existing_or_new_project_file(&workspace_root, &project_id);
        let _ = init_sidecar_store(&workspace_root);

        let mut created_now = false;
        if !aif_file.exists() {
            let hdr = AifHeaderV45::new(&project_id, &model_id);
            write_file_v45(&aif_file, hdr, &BTreeMap::new(), &keys)?;
            created_now = true;
        }

        let mut app = Self {
            workspace_root,
            project_id,
            model_id,
            aif_file,
            aif_home,
            idx_path,
            keys,
            header: None,
            blocks: BTreeMap::new(),
            sandboxes: Vec::new(),
            sandbox_inspection: None,
            bridges_heat: Vec::new(),
            registered_projects: Vec::new(),
            selected_diff_bundle: None,
            active_tab: TuiTab::Home,
            input_mode: InputMode::Normal,
            command_input: String::new(),
            palette_selected: 0,
            filter_query: None,
            show_help: false,
            should_quit: false,
            dag_selected: 0,
            sandbox_selected: 0,
            bridge_selected: 0,
            inspector_scroll: 0,
            logo_mask: decode_aif_logo_mask(),
            anim_tick: 0,
            status_message: if created_now {
                "Initialized new .ai v4.5 workspace. Press / for commands or type a summary to checkpoint.".to_string()
            } else {
                "Ready. Press / for commands, 0-4 to switch views, or ? for shortcuts.".to_string()
            },
            status_tone: StatusTone::Info,
        };

        app.refresh()?;
        Ok(app)
    }

    pub fn set_status(&mut self, tone: StatusTone, msg: impl Into<String>) {
        self.status_tone = tone;
        self.status_message = msg.into();
    }

    /// Reloads `.ai` header, decrypted blocks, sandboxes, Bridge Nexus v2 heat, and selected diff.
    pub fn refresh(&mut self) -> Result<(), AifError> {
        if self.aif_file.exists() {
            let (hdr, blks, _migrated) = read_or_migrate_v45(&self.aif_file, &self.keys)?;
            let _ = register_project_uuid(
                &self.idx_path,
                &hdr.project_uuid,
                &self.project_id,
                &self.model_id,
                &self.workspace_root,
                &self.aif_file,
            );
            self.header = Some(hdr);
            self.blocks = blks;
        } else {
            self.header = None;
            self.blocks.clear();
        }

        self.sandboxes = list_sandboxes(&self.workspace_root, &self.keys, None).unwrap_or_default();
        if self.sandbox_selected >= self.sandboxes.len() {
            self.sandbox_selected = self.sandboxes.len().saturating_sub(1);
        }

        self.bridges_heat =
            inspect_bridge_heat(&self.idx_path, &self.aif_file, &self.keys, None).unwrap_or_default();
        self.registered_projects = load_bridges_index(&self.idx_path)
            .map(|idx| idx.projects.into_values().collect())
            .unwrap_or_default();

        let bridge_len = if self.bridges_heat.is_empty() {
            self.registered_projects.len()
        } else {
            self.bridges_heat.len()
        };
        if self.bridge_selected >= bridge_len {
            self.bridge_selected = bridge_len.saturating_sub(1);
        }

        let visible_len = self.visible_dag_nodes().len();
        if self.dag_selected >= visible_len {
            self.dag_selected = visible_len.saturating_sub(1);
        }

        self.refresh_selection_details();
        Ok(())
    }

    /// Returns DAG nodes newest-first, filtered by `self.filter_query` if active.
    pub fn visible_dag_nodes(&self) -> Vec<&DagNodeHeader> {
        let Some(ref hdr) = self.header else {
            return Vec::new();
        };
        let mut nodes: Vec<&DagNodeHeader> = hdr.dag_nodes.iter().rev().collect();
        if let Some(ref q) = self.filter_query {
            let needle = q.to_lowercase();
            nodes.retain(|n| {
                hex::encode(n.node_hash).starts_with(&needle)
                    || n.summary.to_lowercase().contains(&needle)
                    || n.model_slug.to_lowercase().contains(&needle)
                    || n.block_ids.iter().any(|bid| {
                        self.blocks.get(bid).is_some_and(|(v, _)| {
                            v.to_string().to_lowercase().contains(&needle)
                        })
                    })
            });
        }
        nodes
    }

    pub fn selected_dag_node(&self) -> Option<&DagNodeHeader> {
        let nodes = self.visible_dag_nodes();
        nodes.get(self.dag_selected).copied()
    }

    pub fn tv_stats(&self) -> (usize, usize) {
        let Some(ref hdr) = self.header else {
            return (0, 0);
        };
        let total = hdr.dag_nodes.len();
        let tv = hdr
            .dag_nodes
            .iter()
            .filter(|n| n.stability_class == StabilityClass::TrueVacuum)
            .count();
        (tv, total)
    }

    fn refresh_selection_details(&mut self) {
        // Load selected sandbox inspection
        self.sandbox_inspection = self.sandboxes.get(self.sandbox_selected).and_then(|sb| {
            inspect_sandbox(&self.workspace_root, &sb.sandbox_id, &self.keys).ok()
        });

        // Load selected node's sidecar snapshot bundle
        self.selected_diff_bundle = self
            .selected_dag_node()
            .and_then(|n| n.diff_ref)
            .and_then(|dref| load_snapshot_bundle(&self.workspace_root, &dref).ok());
    }

    pub fn select_next(&mut self) {
        match self.active_tab {
            TuiTab::Home => {}
            TuiTab::MemoryDag | TuiTab::SidecarDiff => {
                let len = self.visible_dag_nodes().len();
                if len > 0 {
                    self.dag_selected = (self.dag_selected + 1) % len;
                    self.inspector_scroll = 0;
                    self.refresh_selection_details();
                }
            }
            TuiTab::Sandboxes => {
                let len = self.sandboxes.len();
                if len > 0 {
                    self.sandbox_selected = (self.sandbox_selected + 1) % len;
                    self.inspector_scroll = 0;
                    self.refresh_selection_details();
                }
            }
            TuiTab::Bridges => {
                let len = if self.bridges_heat.is_empty() {
                    self.registered_projects.len()
                } else {
                    self.bridges_heat.len()
                };
                if len > 0 {
                    self.bridge_selected = (self.bridge_selected + 1) % len;
                    self.inspector_scroll = 0;
                }
            }
        }
    }

    pub fn select_prev(&mut self) {
        match self.active_tab {
            TuiTab::Home => {}
            TuiTab::MemoryDag | TuiTab::SidecarDiff => {
                let len = self.visible_dag_nodes().len();
                if len > 0 {
                    self.dag_selected = (self.dag_selected + len - 1) % len;
                    self.inspector_scroll = 0;
                    self.refresh_selection_details();
                }
            }
            TuiTab::Sandboxes => {
                let len = self.sandboxes.len();
                if len > 0 {
                    self.sandbox_selected = (self.sandbox_selected + len - 1) % len;
                    self.inspector_scroll = 0;
                    self.refresh_selection_details();
                }
            }
            TuiTab::Bridges => {
                let len = if self.bridges_heat.is_empty() {
                    self.registered_projects.len()
                } else {
                    self.bridges_heat.len()
                };
                if len > 0 {
                    self.bridge_selected = (self.bridge_selected + len - 1) % len;
                    self.inspector_scroll = 0;
                }
            }
        }
    }

    /// Executes an OpenCode-style command bar submission.
    /// - Leading `/` invokes a slash command (`/checkpoint`, `/tv`, `/larp`, `/pr merge`, etc.)
    /// - Plain text without `/` creates a quick checkpoint with that summary!
    pub fn execute_command(&mut self, raw: &str) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }

        if !trimmed.starts_with('/') {
            // Effortless fast path: plain text creates a checkpoint immediately
            self.action_checkpoint(trimmed);
            return;
        }

        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let cmd = parts.next().unwrap_or("").to_lowercase();
        let arg = parts.next().map(str::trim).unwrap_or("");

        match cmd.as_str() {
            "/checkpoint" | "/cp" | "/note" => {
                let summary = if arg.is_empty() {
                    "Workspace checkpoint"
                } else {
                    arg
                };
                self.action_checkpoint(summary);
            }
            "/tv" => {
                let tokens: Vec<&str> = arg.split_whitespace().collect();
                let locked = tokens.iter().any(|t| *t == "--locked" || *t == "-l");
                let hash_token = tokens
                    .iter()
                    .copied()
                    .find(|t| *t != "--locked" && *t != "-l");
                let target = match hash_token {
                    Some(h) => Some(h.to_string()),
                    None => self.selected_dag_node().map(|n| hex::encode(n.node_hash)),
                };
                self.action_true_vacuum_with_lock(target.as_deref(), locked);
            }
            "/locked" | "/lock" => {
                match set_file_readonly_lock(&self.aif_file, true, true, &self.keys) {
                    Ok(_) => {
                        let _ = self.refresh();
                        self.set_status(
                            StatusTone::Success,
                            "File locked as read-only (editable: false). Run /unlock to re-enable edits.",
                        );
                    }
                    Err(e) => self.set_status(StatusTone::Error, format!("Lock failed: {}", e)),
                }
            }
            "/unlock" => {
                match set_file_readonly_lock(&self.aif_file, false, true, &self.keys) {
                    Ok(_) => {
                        let _ = self.refresh();
                        self.set_status(
                            StatusTone::Success,
                            "File unlocked (editable: true).",
                        );
                    }
                    Err(e) => self.set_status(StatusTone::Error, format!("Unlock failed: {}", e)),
                }
            }
            "/evaporate" => {
                if arg.is_empty() {
                    self.set_status(
                        StatusTone::Warning,
                        "Usage: /evaporate <node_hash_prefix>",
                    );
                } else {
                    match evaporate_true_vacuum(&self.aif_file, arg, true, &self.keys) {
                        Ok(node) => {
                            let _ = self.refresh();
                            self.set_status(
                                StatusTone::Success,
                                format!(
                                    "Hawking Evaporation complete: {} returned to Standard.",
                                    &hex::encode(node.node_hash)[..12]
                                ),
                            );
                        }
                        Err(e) => self.set_status(StatusTone::Error, format!("Evaporate failed: {}", e)),
                    }
                }
            }
            "/naif" | "/fork" => {
                let target = if arg.is_empty() {
                    self.selected_dag_node().map(|n| hex::encode(n.node_hash))
                } else {
                    Some(arg.to_string())
                };
                match target {
                    Some(hash) => {
                        let short: String = hash.chars().take(8).collect();
                        let out_path = self.workspace_root.join(format!(
                            "{}_fork_{}.ai",
                            sanitize_identifier(&self.project_id),
                            short
                        ));
                        match fork_lineage_v45(&self.aif_file, &hash, &out_path, &self.keys) {
                            Ok((fork_hdr, _)) => self.set_status(
                                StatusTone::Success,
                                format!(
                                    "Forked '{}' ({} DAG nodes).",
                                    out_path
                                        .file_name()
                                        .map(|f| f.to_string_lossy().to_string())
                                        .unwrap_or_default(),
                                    fork_hdr.dag_nodes.len()
                                ),
                            ),
                            Err(e) => self.set_status(StatusTone::Error, format!("Fork failed: {}", e)),
                        }
                    }
                    None => self.set_status(StatusTone::Warning, "No checkpoint available to fork."),
                }
            }
            "/larp" | "/sandbox" => {
                self.action_spawn_sandbox(arg);
            }
            "/pr" => {
                let mut sub = arg.splitn(2, char::is_whitespace);
                let action = sub.next().unwrap_or("").to_lowercase();
                let id = sub.next().map(str::trim).unwrap_or("");
                match action.as_str() {
                    "merge" => {
                        let target_id = if id.is_empty() {
                            self.sandboxes
                                .get(self.sandbox_selected)
                                .map(|s| s.sandbox_id.clone())
                        } else {
                            Some(id.to_string())
                        };
                        match target_id {
                            Some(sid) => self.action_merge_sandbox(&sid),
                            None => self.set_status(StatusTone::Warning, "No active sandbox to merge."),
                        }
                    }
                    "drop" => {
                        let target_id = if id.is_empty() {
                            self.sandboxes
                                .get(self.sandbox_selected)
                                .map(|s| s.sandbox_id.clone())
                        } else {
                            Some(id.to_string())
                        };
                        match target_id {
                            Some(sid) => self.action_drop_sandbox(&sid),
                            None => self.set_status(StatusTone::Warning, "No active sandbox to drop."),
                        }
                    }
                    _ => {
                        self.active_tab = TuiTab::Sandboxes;
                        self.set_status(
                            StatusTone::Info,
                            "Switched to Sandboxes / PR. Use /pr merge <id> or /pr drop <id>.",
                        );
                    }
                }
            }
            "/blame" | "/find" | "/search" => {
                if arg.is_empty() {
                    self.filter_query = None;
                    self.dag_selected = 0;
                    self.refresh_selection_details();
                    self.set_status(StatusTone::Info, "Cleared DAG filter.");
                } else {
                    self.filter_query = Some(arg.to_string());
                    self.active_tab = TuiTab::MemoryDag;
                    self.dag_selected = 0;
                    self.refresh_selection_details();
                    let count = self.visible_dag_nodes().len();
                    self.set_status(
                        StatusTone::Info,
                        format!("Blame filter '{}': {} matching node(s). Use /clear to reset.", arg, count),
                    );
                }
            }
            "/clear" => {
                self.filter_query = None;
                self.dag_selected = 0;
                self.refresh_selection_details();
                self.set_status(StatusTone::Info, "Cleared active DAG filter.");
            }
            "/bridge" => match arg.to_lowercase().as_str() {
                "prune" => match prune_dead_bridges(
                    &self.aif_home,
                    &self.idx_path,
                    &self.aif_file,
                    &self.keys,
                ) {
                    Ok(pruned) => {
                        let _ = self.refresh();
                        self.active_tab = TuiTab::Bridges;
                        self.set_status(
                            StatusTone::Success,
                            format!("Pruned {} dead bridge(s).", pruned.len()),
                        );
                    }
                    Err(e) => self.set_status(StatusTone::Error, format!("Bridge prune failed: {}", e)),
                },
                _ => {
                    let _ = self.refresh();
                    self.active_tab = TuiTab::Bridges;
                    self.set_status(
                        StatusTone::Info,
                        format!("Refreshed Bridge Nexus v2 ({} link(s)).", self.bridges_heat.len()),
                    );
                }
            },
            "/optimize" => {
                let _ = sync_tidal_heating_to_project(&self.idx_path, &self.aif_file, &self.keys);
                match apply_thermodynamic_decay(
                    &self.aif_file,
                    &self.keys,
                    chrono::Utc::now().timestamp(),
                    &[],
                ) {
                    Ok(rep) => {
                        let _ = self.refresh();
                        self.set_status(
                            StatusTone::Success,
                            format!(
                                "Thermodynamic decay pass: TV preserved={}, tidal protected={}, pruned={}.",
                                rep.tv_preserved_count,
                                rep.tidal_protected_count,
                                rep.pruned_block_ids.len()
                            ),
                        );
                    }
                    Err(e) => self.set_status(StatusTone::Error, format!("Optimize failed: {}", e)),
                }
            }
            "/gc" => self.action_gc(),
            "/update" => {
                let opts = UpdateOptions {
                    migrate_only: arg.eq_ignore_ascii_case("local"),
                    check_only: false,
                    skip_binary: true,
                    ..UpdateOptions::default()
                };
                let rep = run_update(&self.workspace_root, &self.idx_path, &self.model_id, &opts);
                let _ = self.refresh();
                self.set_status(
                    StatusTone::Success,
                    format!(
                        "Update check (v{}): {} migrated, {} up to date. {}",
                        rep.current_version,
                        rep.migrated_count,
                        rep.already_latest_count,
                        rep.binary_action_note
                    ),
                );
            }
            "/refresh" => match self.refresh() {
                Ok(()) => self.set_status(StatusTone::Success, "Reloaded workspace state."),
                Err(e) => self.set_status(StatusTone::Error, format!("Refresh failed: {}", e)),
            },
            "/project" | "/open" => {
                if arg.is_empty() {
                    self.active_tab = TuiTab::Bridges;
                    self.set_status(
                        StatusTone::Info,
                        format!(
                            "{} registered project(s) in bridges.idx. Use /project <name|uuid> to switch.",
                            self.registered_projects.len()
                        ),
                    );
                } else {
                    if cmd == "/open" {
                        let candidate = self.resolve_path_arg(arg);
                        if candidate.is_file() {
                            self.switch_to_aif_file(&candidate);
                            return;
                        } else if candidate.is_dir() {
                            self.switch_to_workspace_dir(&candidate);
                            return;
                        }
                    }
                    if let Some(target) = self.find_registered_project(arg) {
                        self.switch_to_registered_project(&target);
                    } else {
                        self.set_status(
                            StatusTone::Warning,
                            format!("No registered project matching '{}'.", arg),
                        );
                    }
                }
            }
            "/cd" | "/dir" => {
                if arg.is_empty() {
                    self.set_status(
                        StatusTone::Info,
                        format!(
                            "Current workspace: {}. Usage: /cd <workspace_path>",
                            self.workspace_root.display()
                        ),
                    );
                } else {
                    let target_dir = self.resolve_path_arg(arg);
                    if target_dir.is_dir() {
                        self.switch_to_workspace_dir(&target_dir);
                    } else {
                        self.set_status(
                            StatusTone::Error,
                            format!("Directory not found: {}", target_dir.display()),
                        );
                    }
                }
            }
            "/list" | "/projects" => {
                let _ = self.refresh();
                self.active_tab = TuiTab::Bridges;
                let names: Vec<String> = self
                    .registered_projects
                    .iter()
                    .take(6)
                    .map(|p| p.project_id.clone())
                    .collect();
                let preview = if names.is_empty() {
                    "none".to_string()
                } else if self.registered_projects.len() > 6 {
                    format!("{}, ...", names.join(", "))
                } else {
                    names.join(", ")
                };
                self.set_status(
                    StatusTone::Info,
                    format!(
                        "Global registry ({} project(s)): {}. Use /project <name|uuid> or Enter.",
                        self.registered_projects.len(),
                        preview
                    ),
                );
            }
            "/home" | "/logo" => {
                self.active_tab = TuiTab::Home;
                self.set_status(StatusTone::Info, "Home screen — press 1-4 or / to navigate.");
            }
            "/help" => {
                self.show_help = !self.show_help;
            }
            "/quit" | "/exit" | "/q" => {
                self.should_quit = true;
            }
            _ => {
                self.set_status(
                    StatusTone::Warning,
                    format!("Unknown command '{}'. Type /help to view available commands.", cmd),
                );
            }
        }
    }

    fn find_registered_project(&self, query: &str) -> Option<ProjectRegistryEntry> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return None;
        }
        let q_no_dash = q.replace('-', "");

        // 1. Exact case-insensitive match on project_id or UUID
        if let Some(entry) = self.registered_projects.iter().find(|p| {
            p.project_id.to_lowercase() == q
                || format_uuid(&p.project_uuid).to_lowercase() == q
                || hex::encode(p.project_uuid).to_lowercase() == q_no_dash
        }) {
            return Some(entry.clone());
        }

        // 2. Prefix match on project_id or UUID
        self.registered_projects
            .iter()
            .find(|p| {
                p.project_id.to_lowercase().starts_with(&q)
                    || format_uuid(&p.project_uuid).to_lowercase().starts_with(&q)
                    || hex::encode(p.project_uuid)
                        .to_lowercase()
                        .starts_with(&q_no_dash)
            })
            .cloned()
    }

    fn resolve_path_arg(&self, raw: &str) -> PathBuf {
        let trimmed = raw.trim();
        let expanded = if trimmed == "~" {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(trimmed))
        } else if let Some(rest) = trimmed.strip_prefix("~/").or_else(|| trimmed.strip_prefix("~\\")) {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|h| PathBuf::from(h).join(rest))
                .unwrap_or_else(|| PathBuf::from(trimmed))
        } else {
            PathBuf::from(trimmed)
        };
        if expanded.is_absolute() {
            expanded
        } else {
            self.workspace_root.join(expanded)
        }
    }

    fn switch_to_registered_project(&mut self, target: &ProjectRegistryEntry) {
        let ws = PathBuf::from(&target.workspace_dir);
        let aif_file = if target.aif_file_path.trim().is_empty() {
            crate::config::resolve_existing_or_new_project_file(&ws, &target.project_id)
        } else {
            PathBuf::from(&target.aif_file_path)
        };

        let key = match load_or_create_key(&target.project_id, &target.model_id) {
            Ok(k) => k,
            Err(e) => {
                self.set_status(StatusTone::Error, format!("Key load failed: {}", e));
                return;
            }
        };

        self.workspace_root = ws;
        self.project_id = target.project_id.clone();
        self.model_id = target.model_id.clone();
        self.aif_file = aif_file;
        self.keys = derive_keys(&key);
        self.filter_query = None;
        self.dag_selected = 0;
        self.sandbox_selected = 0;
        self.inspector_scroll = 0;

        match self.refresh() {
            Ok(()) => self.set_status(
                StatusTone::Success,
                format!(
                    "Switched to project '{}' ({}).",
                    self.project_id,
                    self.workspace_root.display()
                ),
            ),
            Err(e) => self.set_status(
                StatusTone::Error,
                format!("Failed to load '{}': {}", self.project_id, e),
            ),
        }
    }

    fn switch_to_workspace_dir(&mut self, dir: &Path) {
        let canon = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        if let Some(existing) = self.registered_projects.iter().find(|p| {
            let p_ws = PathBuf::from(&p.workspace_dir);
            let p_canon = std::fs::canonicalize(&p_ws).unwrap_or(p_ws);
            p_canon == canon
        }) {
            let entry = existing.clone();
            self.switch_to_registered_project(&entry);
            return;
        }

        let cfg = crate::config::load_config();
        let proj_id = canon
            .file_name()
            .map(|n| sanitize_identifier(&n.to_string_lossy()))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| cfg.default_project.clone());
        let model_id = cfg.default_model.clone();

        let _ = crate::config::ensure_project_tier_dirs(&canon, &proj_id, &cfg.custom_tiers);
        let aif_file = crate::config::resolve_existing_or_new_project_file(&canon, &proj_id);
        let _ = init_sidecar_store(&canon);

        let key = match load_or_create_key(&proj_id, &model_id) {
            Ok(k) => k,
            Err(e) => {
                self.set_status(StatusTone::Error, format!("Key load failed: {}", e));
                return;
            }
        };
        let keys = derive_keys(&key);

        if !aif_file.exists() {
            let hdr = AifHeaderV45::new(&proj_id, &model_id);
            if let Err(e) = write_file_v45(&aif_file, hdr, &BTreeMap::new(), &keys) {
                self.set_status(StatusTone::Error, format!("Init failed: {}", e));
                return;
            }
        }

        self.workspace_root = canon;
        self.project_id = proj_id;
        self.model_id = model_id;
        self.aif_file = aif_file;
        self.keys = keys;
        self.filter_query = None;
        self.dag_selected = 0;
        self.sandbox_selected = 0;
        self.inspector_scroll = 0;

        match self.refresh() {
            Ok(()) => self.set_status(
                StatusTone::Success,
                format!(
                    "Opened workspace '{}' (project '{}').",
                    self.workspace_root.display(),
                    self.project_id
                ),
            ),
            Err(e) => self.set_status(StatusTone::Error, format!("Open failed: {}", e)),
        }
    }

    fn switch_to_aif_file(&mut self, file: &Path) {
        let canon = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
        if let Some(existing) = self.registered_projects.iter().find(|p| {
            let p_file = PathBuf::from(&p.aif_file_path);
            let p_canon = std::fs::canonicalize(&p_file).unwrap_or(p_file);
            p_canon == canon
        }) {
            let entry = existing.clone();
            self.switch_to_registered_project(&entry);
            return;
        }

        let cfg = crate::config::load_config();
        let ws = canon
            .parent()
            .and_then(|p| {
                let in_proj = p
                    .parent()
                    .and_then(|pp| pp.file_name())
                    .is_some_and(|n| n == "projects");
                if in_proj {
                    p.parent().and_then(|pp| pp.parent()).and_then(|ppp| ppp.parent())
                } else {
                    Some(p)
                }
            })
            .unwrap_or(&self.workspace_root)
            .to_path_buf();

        let proj_id = canon
            .file_stem()
            .map(|s| sanitize_identifier(&s.to_string_lossy()))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| cfg.default_project.clone());
        let model_id = cfg.default_model.clone();

        let key = match load_or_create_key(&proj_id, &model_id) {
            Ok(k) => k,
            Err(e) => {
                self.set_status(StatusTone::Error, format!("Key load failed: {}", e));
                return;
            }
        };

        self.workspace_root = ws;
        self.project_id = proj_id;
        self.model_id = model_id;
        self.aif_file = canon;
        self.keys = derive_keys(&key);
        self.filter_query = None;
        self.dag_selected = 0;
        self.sandbox_selected = 0;
        self.inspector_scroll = 0;

        match self.refresh() {
            Ok(()) => self.set_status(
                StatusTone::Success,
                format!("Opened '{}'.", self.aif_file.display()),
            ),
            Err(e) => self.set_status(StatusTone::Error, format!("Open failed: {}", e)),
        }
    }

    fn action_checkpoint(&mut self, summary: &str) {
        let parent_diff_ref = self.header.as_ref().and_then(|h| {
            h.head_node_hash
                .and_then(|hh| h.dag_nodes.iter().find(|n| n.node_hash == hh))
                .and_then(|n| n.diff_ref)
        });
        let diff_ref = capture_workspace_diff_sidecar(&self.workspace_root, parent_diff_ref)
            .ok()
            .map(|(h, _)| h);

        match append_checkpoint_v45(
            &self.aif_file,
            &self.keys,
            &self.model_id,
            summary,
            None,
            0.85,
            vec!["tui".to_string()],
            diff_ref,
            None,
            StabilityClass::Standard,
            None,
        ) {
            Ok(node) => {
                self.dag_selected = 0;
                self.active_tab = TuiTab::MemoryDag;
                let _ = self.refresh();
                self.set_status(
                    StatusTone::Success,
                    format!(
                        "Checkpoint {} saved ({}).",
                        &hex::encode(node.node_hash)[..12],
                        summary
                    ),
                );
            }
            Err(e) => self.set_status(StatusTone::Error, format!("Checkpoint failed: {}", e)),
        }
    }

    fn action_true_vacuum(&mut self, hash_prefix: Option<&str>) {
        self.action_true_vacuum_with_lock(hash_prefix, false);
    }

    fn action_true_vacuum_with_lock(&mut self, hash_prefix: Option<&str>, locked: bool) {
        match collapse_to_true_vacuum_with_lock(&self.aif_file, hash_prefix, locked, &self.keys) {
            Ok(rep) => {
                let _ = self.refresh();
                let mode_str = if rep.readonly_locked {
                    "read-only locked"
                } else {
                    "editable, zero-decay"
                };
                if let Some(warn) = rep.bloat_warning {
                    self.set_status(
                        StatusTone::Warning,
                        format!(
                            "Pinned {} in True Vacuum ({}). {}",
                            &hex::encode(rep.node.node_hash)[..12],
                            mode_str,
                            warn
                        ),
                    );
                } else {
                    self.set_status(
                        StatusTone::Success,
                        format!(
                            "Pinned {} in True Vacuum ({}, gravity=∞, decay=0.0) [{}/{}].",
                            &hex::encode(rep.node.node_hash)[..12],
                            mode_str,
                            rep.tv_node_count,
                            rep.total_node_count
                        ),
                    );
                }
            }
            Err(e) => self.set_status(StatusTone::Error, format!("True Vacuum failed: {}", e)),
        }
    }

    fn action_spawn_sandbox(&mut self, raw_input: &str) {
        let trimmed = raw_input.trim();
        let req = if trimmed.is_empty() {
            LarpSpawnRequest {
                sandbox_id: Some(format!("sandbox_{}", chrono::Utc::now().timestamp_millis())),
                include_locked_rules: true,
                max_context_blocks: 6,
                ..Default::default()
            }
        } else if !trimmed.contains(char::is_whitespace) {
            // Single-token identifier (e.g. `/larp exp_auth`) preserves exact sandbox ID
            LarpSpawnRequest {
                sandbox_id: Some(trimmed.to_string()),
                mission: Some(format!("Focused sub-agent task '{}'", trimmed)),
                include_locked_rules: true,
                max_context_blocks: 6,
                ..Default::default()
            }
        } else {
            // Natural mission prompt (e.g. `/larp make an adversarial review`)
            LarpSpawnRequest {
                mission: Some(trimmed.to_string()),
                include_locked_rules: true,
                max_context_blocks: 6,
                ..Default::default()
            }
        };

        match spawn_larp_sandbox(
            &self.workspace_root,
            Some(&self.aif_file),
            &self.model_id,
            &self.keys,
            &req,
            None,
        ) {
            Ok(rep) => {
                self.active_tab = TuiTab::Sandboxes;
                let _ = self.refresh();
                self.set_status(
                    StatusTone::Success,
                    format!(
                        "Spawned /larp '{}' [{}] ({} curated block(s)). Press m to merge or x to drop.",
                        rep.sandbox_id,
                        rep.brief.persona.title,
                        rep.brief.curated_context.len()
                    ),
                );
            }
            Err(e) => self.set_status(StatusTone::Error, format!("Sandbox failed: {}", e)),
        }
    }

    fn action_merge_sandbox(&mut self, sandbox_id: &str) {
        match merge_sandbox(
            &self.workspace_root,
            &self.aif_file,
            sandbox_id,
            &self.keys,
            &self.model_id,
            None,
            false,
        ) {
            Ok(rep) => {
                self.active_tab = TuiTab::MemoryDag;
                self.dag_selected = 0;
                let _ = self.refresh();
                self.set_status(
                    StatusTone::Success,
                    format!(
                        "Merged sandbox '{}' -> node {} ({} block(s) promoted).",
                        rep.sandbox_id,
                        &hex::encode(rep.merged_node.node_hash)[..12],
                        rep.promoted_block_ids.len()
                    ),
                );
            }
            Err(e) => self.set_status(StatusTone::Error, format!("Merge failed: {}", e)),
        }
    }

    fn action_drop_sandbox(&mut self, sandbox_id: &str) {
        match drop_sandbox(&self.workspace_root, sandbox_id) {
            Ok(_) => {
                let _ = self.refresh();
                self.set_status(
                    StatusTone::Success,
                    format!("Dropped sandbox '{}'.", sandbox_id),
                );
            }
            Err(e) => self.set_status(StatusTone::Error, format!("Drop failed: {}", e)),
        }
    }

    fn action_gc(&mut self) {
        let swept = gc_expired_sandboxes(
            &self.workspace_root,
            &self.keys,
            chrono::Utc::now().timestamp(),
        )
        .unwrap_or_default();

        let mut live_refs = Vec::new();
        if let Some(ref hdr) = self.header {
            for n in &hdr.dag_nodes {
                if let Some(dr) = n.diff_ref {
                    live_refs.push(dr);
                }
            }
        }
        for sb in &self.sandboxes {
            if let Some(dr) = sb.latest_diff_ref {
                live_refs.push(dr);
            }
        }
        let removed_objs =
            gc_unreferenced_sidecar_objects(&self.workspace_root, &live_refs).unwrap_or(0);
        let _ = self.refresh();
        self.set_status(
            StatusTone::Success,
            format!(
                "GC complete: swept {} expired sandbox(es), removed {} unreferenced sidecar(s).",
                swept.len(),
                removed_objs
            ),
        );
    }

    /// Processes a single crossterm KeyEvent cleanly (testable directly in unit tests).
    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }

        // Ctrl+C always exits cleanly
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }

        if self.show_help {
            match key.code {
                KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q') => {
                    self.show_help = false;
                }
                _ => {}
            }
            return;
        }

        match self.input_mode {
            InputMode::Command => self.handle_command_mode_key(key),
            InputMode::Normal => self.handle_normal_mode_key(key),
        }
    }

    fn handle_command_mode_key(&mut self, key: KeyEvent) {
        let matches = matching_slash_commands(&self.command_input);

        match key.code {
            KeyCode::Esc => {
                self.input_mode = InputMode::Normal;
                self.palette_selected = 0;
            }
            KeyCode::Tab => {
                if let Some(spec) = matches.get(self.palette_selected) {
                    self.command_input = format!("{} ", spec.name);
                    self.palette_selected = 0;
                }
            }
            KeyCode::Up => {
                if !matches.is_empty() {
                    self.palette_selected =
                        (self.palette_selected + matches.len() - 1) % matches.len();
                }
            }
            KeyCode::Down => {
                if !matches.is_empty() {
                    self.palette_selected = (self.palette_selected + 1) % matches.len();
                }
            }
            KeyCode::Enter => {
                let raw = self.command_input.clone();
                // If user typed partial slash command matching a single zero-arg command, complete it
                let submitted = if raw.trim().starts_with('/')
                    && !raw.contains(' ')
                    && matches.len() == 1
                    && !matches[0].usage.contains('<')
                {
                    matches[0].name.to_string()
                } else {
                    raw
                };
                self.command_input.clear();
                self.palette_selected = 0;
                self.input_mode = InputMode::Normal;
                self.execute_command(&submitted);
            }
            KeyCode::Backspace => {
                self.command_input.pop();
                self.palette_selected = 0;
            }
            KeyCode::Char(ch) => {
                self.command_input.push(ch);
                self.palette_selected = 0;
            }
            _ => {}
        }
    }

    fn handle_normal_mode_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('?') => self.show_help = true,
            KeyCode::Char('0') => self.active_tab = TuiTab::Home,
            KeyCode::Char('1') => self.active_tab = TuiTab::MemoryDag,
            KeyCode::Char('2') => self.active_tab = TuiTab::Sandboxes,
            KeyCode::Char('3') => self.active_tab = TuiTab::Bridges,
            KeyCode::Char('4') => self.active_tab = TuiTab::SidecarDiff,
            KeyCode::Tab => self.active_tab = self.active_tab.next(),
            KeyCode::BackTab => self.active_tab = self.active_tab.prev(),
            KeyCode::Enter => {
                if self.active_tab == TuiTab::Bridges {
                    let target = if let Some(h) = self.bridges_heat.get(self.bridge_selected) {
                        self.registered_projects
                            .iter()
                            .find(|p| format_uuid(&p.project_uuid) == h.target_project_uuid)
                            .cloned()
                    } else {
                        self.registered_projects
                            .get(self.bridge_selected)
                            .or_else(|| self.registered_projects.first())
                            .cloned()
                    };
                    if let Some(proj) = target {
                        self.switch_to_registered_project(&proj);
                    }
                }
            }
            KeyCode::Down | KeyCode::Char('j') => self.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.select_prev(),
            KeyCode::Char('J') | KeyCode::PageDown => {
                self.inspector_scroll = self.inspector_scroll.saturating_add(4);
            }
            KeyCode::Char('K') | KeyCode::PageUp => {
                self.inspector_scroll = self.inspector_scroll.saturating_sub(4);
            }
            KeyCode::Char('/') => {
                self.input_mode = InputMode::Command;
                self.command_input = "/".to_string();
                self.palette_selected = 0;
            }
            KeyCode::Char(':') | KeyCode::Char('i') => {
                self.input_mode = InputMode::Command;
                self.command_input.clear();
                self.palette_selected = 0;
            }
            KeyCode::Char('c') => {
                self.input_mode = InputMode::Command;
                self.command_input = "/checkpoint ".to_string();
                self.palette_selected = 0;
            }
            KeyCode::Char('l') => {
                self.input_mode = InputMode::Command;
                self.command_input = "/larp ".to_string();
                self.palette_selected = 0;
            }
            KeyCode::Char('t') => {
                let hash = self.selected_dag_node().map(|n| hex::encode(n.node_hash));
                self.action_true_vacuum(hash.as_deref());
            }
            KeyCode::Char('e') => {
                if let Some(prefix) = self
                    .selected_dag_node()
                    .map(|n| hex::encode(n.node_hash)[..12].to_string())
                {
                    self.input_mode = InputMode::Command;
                    self.command_input = format!("/evaporate {}", prefix);
                }
            }
            KeyCode::Char('m') if self.active_tab == TuiTab::Sandboxes => {
                if let Some(sb) = self.sandboxes.get(self.sandbox_selected) {
                    let id = sb.sandbox_id.clone();
                    self.action_merge_sandbox(&id);
                }
            }
            KeyCode::Char('x') if self.active_tab == TuiTab::Sandboxes => {
                if let Some(sb) = self.sandboxes.get(self.sandbox_selected) {
                    let id = sb.sandbox_id.clone();
                    self.action_drop_sandbox(&id);
                }
            }
            KeyCode::Char('g') => self.action_gc(),
            KeyCode::Char('r') => {
                let _ = self.refresh();
                self.set_status(StatusTone::Info, "Reloaded workspace state.");
            }
            KeyCode::Esc => {
                if self.filter_query.is_some() {
                    self.filter_query = None;
                    self.dag_selected = 0;
                    self.refresh_selection_details();
                    self.set_status(StatusTone::Info, "Cleared DAG filter.");
                }
            }
            _ => {}
        }
    }
}

/// Renders the entire OpenCode-style AIF v4.5 interface into a Ratatui `Frame`.
pub fn render_tui(frame: &mut Frame, app: &TuiApp) {
    let area = frame.area();

    // Base dark canvas
    frame.render_widget(
        Block::default().style(Style::default().bg(BG_CANVAS).fg(TEXT_PRIMARY)),
        area,
    );

    let root_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Top header + tabs
            Constraint::Min(8),    // Main workspace
            Constraint::Length(1), // Status feedback strip
            Constraint::Length(3), // OpenCode-style bottom command bar
        ])
        .split(area);

    render_top_bar(frame, app, root_chunks[0]);
    render_main_workspace(frame, app, root_chunks[1]);
    render_status_line(frame, app, root_chunks[2]);
    render_command_bar(frame, app, root_chunks[3]);

    // Floating Slash-Command Palette when typing `/` in Command mode
    if app.input_mode == InputMode::Command && app.command_input.trim_start().starts_with('/') {
        render_command_palette(frame, app, root_chunks[3]);
    }

    // Centered Help Overlay when `?` or `/help` is active
    if app.show_help {
        render_help_overlay(frame, area);
    }
}

fn render_top_bar(frame: &mut Frame, app: &TuiApp, area: Rect) {
    let top_split = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(2)])
        .split(area);

    let (tv_count, total_nodes) = app.tv_stats();
    let tv_pct = if total_nodes > 0 {
        (tv_count * 100) / total_nodes
    } else {
        0
    };
    let head_short = app
        .header
        .as_ref()
        .and_then(|h| h.head_node_hash)
        .map(|h| hex::encode(h)[..8].to_string())
        .unwrap_or_else(|| "genesis".to_string());

    let tv_color = if tv_pct > 25 { AMBER } else { EMERALD };

    let is_locked = app
        .header
        .as_ref()
        .is_some_and(|h| h.readonly_locked);

    let mut header_spans = vec![
        Span::styled(
            " aif ",
            Style::default()
                .bg(CORAL)
                .fg(BG_CANVAS)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" v4.5 ", Style::default().fg(TEXT_MUTED)),
        Span::styled("│ ", Style::default().fg(BORDER_SUBTLE)),
        Span::styled(
            format!("{}.ai", sanitize_identifier(&app.project_id)),
            Style::default()
                .fg(TEXT_PRIMARY)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("  HEAD ", Style::default().fg(TEXT_MUTED)),
        Span::styled(head_short, Style::default().fg(SKY)),
        Span::styled(
            format!("  nodes:{}", total_nodes),
            Style::default().fg(TEXT_SECONDARY),
        ),
        Span::styled(
            format!("  TV:{}/{} ({}%)", tv_count, total_nodes, tv_pct),
            Style::default().fg(tv_color),
        ),
        Span::styled(
            format!("  sandboxes:{}", app.sandboxes.len()),
            Style::default().fg(if app.sandboxes.is_empty() {
                TEXT_MUTED
            } else {
                AMBER
            }),
        ),
    ];
    if is_locked {
        header_spans.push(Span::styled(
            "  [READ-ONLY]",
            Style::default().fg(CORAL).add_modifier(Modifier::BOLD),
        ));
    }

    let header_line = Line::from(header_spans);

    frame.render_widget(
        Paragraph::new(header_line).style(Style::default().bg(BG_SURFACE)),
        top_split[0],
    );

    let titles: Vec<Line> = TuiTab::ALL
        .iter()
        .map(|t| Line::from(format!(" {} ", t.title())))
        .collect();

    let tabs = Tabs::new(titles)
        .select(app.active_tab as usize)
        .style(Style::default().bg(BG_CANVAS).fg(TEXT_MUTED))
        .highlight_style(
            Style::default()
                .fg(CORAL)
                .add_modifier(Modifier::BOLD),
        )
        .divider(Span::styled("│", Style::default().fg(BORDER_SUBTLE)))
        .block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(BORDER_SUBTLE)),
        );

    frame.render_widget(tabs, top_split[1]);
}

fn render_main_workspace(frame: &mut Frame, app: &TuiApp, area: Rect) {
    if app.active_tab == TuiTab::Home {
        render_home_logo_screen(frame, app, area);
        return;
    }

    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(44), Constraint::Percentage(56)])
        .split(area);

    match app.active_tab {
        TuiTab::Home => render_home_logo_screen(frame, app, area),
        TuiTab::MemoryDag => {
            render_dag_list(frame, app, panes[0]);
            render_dag_inspector(frame, app, panes[1]);
        }
        TuiTab::Sandboxes => {
            render_sandbox_list(frame, app, panes[0]);
            render_sandbox_inspector(frame, app, panes[1]);
        }
        TuiTab::Bridges => {
            render_bridges_list(frame, app, panes[0]);
            render_bridges_inspector(frame, app, panes[1]);
        }
        TuiTab::SidecarDiff => {
            render_dag_list(frame, app, panes[0]);
            render_sidecar_diff_inspector(frame, app, panes[1]);
        }
    }
}

/// Renders the exact red-and-white AIF exploding-star ASCII logo dead-center on the screen.
fn render_home_logo_screen(frame: &mut Frame, app: &TuiApp, area: Rect) {
    let outer = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(BORDER_SUBTLE))
        .style(Style::default().bg(BG_CANVAS));
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    if inner.height < 6 || inner.width < 20 {
        return;
    }

    // Reserve 5 rows below the logo for title, workspace stats, and quick-action hints
    let footer_rows: u16 = 5;
    let avail_logo_h = inner.height.saturating_sub(footer_rows + 1);
    let logo_rows = avail_logo_h.clamp(7, 21) as usize;
    // Terminal characters are ~2x taller than wide, so cols = rows * 2 preserves exact 1:1 star geometry
    let logo_cols = ((logo_rows * 2) as u16).min(inner.width.saturating_sub(4)).max(14) as usize;

    let mut lines = build_aif_logo_lines(&app.logo_mask, logo_rows, logo_cols, app.anim_tick);

    let (tv_count, total_nodes) = app.tv_stats();
    let lock_label = if app.header.as_ref().is_some_and(|h| h.readonly_locked) {
        "editable: false (--locked)"
    } else {
        "editable: true"
    };

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "A I F  v4.5",
        Style::default()
            .fg(TEXT_PRIMARY)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(vec![
        Span::styled(
            format!("{}.ai", sanitize_identifier(&app.project_id)),
            Style::default().fg(TEXT_SECONDARY),
        ),
        Span::styled(
            format!(
                "  ·  nodes: {}  ·  TV: {}  ·  sandboxes: {}  ·  {}",
                total_nodes,
                tv_count,
                app.sandboxes.len(),
                lock_label
            ),
            Style::default().fg(TEXT_MUTED),
        ),
    ]));
    lines.push(Line::from(vec![
        Span::styled("Press ", Style::default().fg(TEXT_MUTED)),
        Span::styled("/", Style::default().fg(CORAL).add_modifier(Modifier::BOLD)),
        Span::styled(" for commands  ·  ", Style::default().fg(TEXT_MUTED)),
        Span::styled("1-4", Style::default().fg(TEXT_PRIMARY).add_modifier(Modifier::BOLD)),
        Span::styled(" to browse  ·  ", Style::default().fg(TEXT_MUTED)),
        Span::styled("i", Style::default().fg(TEXT_PRIMARY).add_modifier(Modifier::BOLD)),
        Span::styled(" to checkpoint  ·  ", Style::default().fg(TEXT_MUTED)),
        Span::styled("?", Style::default().fg(TEXT_PRIMARY).add_modifier(Modifier::BOLD)),
        Span::styled(" help", Style::default().fg(TEXT_MUTED)),
    ]));

    let content_h = lines.len() as u16;
    let top_pad = inner.height.saturating_sub(content_h) / 2;
    let centered_rect = Rect {
        x: inner.x,
        y: inner.y.saturating_add(top_pad),
        width: inner.width,
        height: content_h.min(inner.height.saturating_sub(top_pad)),
    };

    let widget = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .style(Style::default().bg(BG_CANVAS));
    frame.render_widget(widget, centered_rect);
}

fn pane_block(title: String, active: bool) -> Block<'static> {
    Block::default()
        .title(Span::styled(
            format!(" {} ", title),
            Style::default()
                .fg(if active { TEXT_PRIMARY } else { TEXT_SECONDARY })
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if active {
            BORDER_ACTIVE
        } else {
            BORDER_SUBTLE
        }))
        .style(Style::default().bg(BG_SURFACE))
}

fn render_dag_list(frame: &mut Frame, app: &TuiApp, area: Rect) {
    let nodes = app.visible_dag_nodes();
    let title = match &app.filter_query {
        Some(q) => format!("Causal DAG (filter: '{}', {})", q, nodes.len()),
        None => format!("Causal Lineage DAG ({})", nodes.len()),
    };

    if nodes.is_empty() {
        let empty = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No checkpoints yet.",
                Style::default()
                    .fg(TEXT_PRIMARY)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                "Press i (or /) and type a summary to save your first v4.5 checkpoint.",
                Style::default().fg(TEXT_MUTED),
            )),
        ])
        .wrap(Wrap { trim: true })
        .block(pane_block(title, app.input_mode == InputMode::Normal));
        frame.render_widget(empty, area);
        return;
    }

    let items: Vec<ListItem> = nodes
        .iter()
        .map(|node| {
            let (badge, badge_color) = match node.stability_class {
                StabilityClass::TrueVacuum => ("[TV] ", CORAL),
                StabilityClass::Standard => ("[STD]", SKY),
                StabilityClass::Ephemeral24h => ("[24H]", AMBER),
            };
            let short = &hex::encode(node.node_hash)[..8];
            let merge_mark = if node.merge_parent_hash.is_some() {
                " ⎇"
            } else {
                ""
            };
            let line1 = Line::from(vec![
                Span::styled(
                    badge,
                    Style::default()
                        .fg(badge_color)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!(" {}{} ", short, merge_mark), Style::default().fg(TEXT_PRIMARY)),
                Span::styled(
                    format!("({})", node.model_slug),
                    Style::default().fg(TEXT_MUTED),
                ),
            ]);
            let line2 = Line::from(Span::styled(
                format!("      {}", node.summary),
                Style::default().fg(TEXT_SECONDARY),
            ));
            ListItem::new(vec![line1, line2])
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(app.dag_selected));

    let list = List::new(items)
        .block(pane_block(title, app.input_mode == InputMode::Normal))
        .highlight_style(
            Style::default()
                .bg(BG_SELECTED)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");

    frame.render_stateful_widget(list, area, &mut state);
}

fn render_dag_inspector(frame: &mut Frame, app: &TuiApp, area: Rect) {
    let mut lines: Vec<Line> = Vec::new();
    let title = "Node & Memory Inspector".to_string();

    if let Some(node) = app.selected_dag_node() {
        let gravity_str = if node.gravity_weight.is_infinite() {
            "∞ (True Vacuum)".to_string()
        } else {
            format!("{:.2}", node.gravity_weight)
        };
        let parent_str = node
            .parent_hash
            .map(|h| hex::encode(h)[..12].to_string())
            .unwrap_or_else(|| "genesis".to_string());
        let merge_str = node
            .merge_parent_hash
            .map(|h| hex::encode(h)[..12].to_string())
            .unwrap_or_else(|| "none".to_string());
        let diff_str = node
            .diff_ref
            .map(|h| hex::encode(h)[..12].to_string())
            .unwrap_or_else(|| "none".to_string());

        lines.push(Line::from(vec![
            Span::styled("node_hash   ", Style::default().fg(TEXT_MUTED)),
            Span::styled(hex::encode(node.node_hash), Style::default().fg(TEXT_PRIMARY)),
        ]));
        lines.push(Line::from(vec![
            Span::styled("parent      ", Style::default().fg(TEXT_MUTED)),
            Span::styled(parent_str, Style::default().fg(TEXT_SECONDARY)),
            Span::styled("   merge_parent ", Style::default().fg(TEXT_MUTED)),
            Span::styled(merge_str, Style::default().fg(SKY)),
        ]));
        lines.push(Line::from(vec![
            Span::styled("stability   ", Style::default().fg(TEXT_MUTED)),
            Span::styled(
                format!("{:?}", node.stability_class),
                Style::default()
                    .fg(match node.stability_class {
                        StabilityClass::TrueVacuum => CORAL,
                        StabilityClass::Standard => EMERALD,
                        StabilityClass::Ephemeral24h => AMBER,
                    })
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("   gravity={}   decay={:.2}", gravity_str, node.decay_rate),
                Style::default().fg(TEXT_SECONDARY),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("diff_ref    ", Style::default().fg(TEXT_MUTED)),
            Span::styled(diff_str, Style::default().fg(EMERALD)),
            Span::styled("   model ", Style::default().fg(TEXT_MUTED)),
            Span::styled(node.model_slug.clone(), Style::default().fg(TEXT_SECONDARY)),
        ]));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Decrypted Orbital Blocks",
            Style::default()
                .fg(CORAL)
                .add_modifier(Modifier::BOLD),
        )));

        if node.block_ids.is_empty() {
            lines.push(Line::from(Span::styled(
                "(no payload blocks attached)",
                Style::default().fg(TEXT_MUTED),
            )));
        } else {
            for bid in &node.block_ids {
                if let Some((val, entry)) = app.blocks.get(bid) {
                    lines.push(Line::from(vec![
                        Span::styled(
                            format!("[{}] ", entry.ring.as_str()),
                            Style::default().fg(SKY).add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            format!("{} (imp={:.2})", bid, entry.importance),
                            Style::default().fg(TEXT_PRIMARY),
                        ),
                    ]));
                    let text_body = val
                        .get("content")
                        .or_else(|| val.get("summary"))
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| val.to_string());
                    for l in text_body.lines() {
                        lines.push(Line::from(Span::styled(
                            format!("  {}", l),
                            Style::default().fg(TEXT_SECONDARY),
                        )));
                    }
                    lines.push(Line::from(""));
                }
            }
        }

        if !node.audit_log.is_empty() {
            lines.push(Line::from(Span::styled(
                "Audit Log",
                Style::default().fg(AMBER).add_modifier(Modifier::BOLD),
            )));
            for entry in &node.audit_log {
                lines.push(Line::from(Span::styled(
                    format!("  • {}", entry),
                    Style::default().fg(TEXT_MUTED),
                )));
            }
        }
    } else {
        lines.push(Line::from(Span::styled(
            "Select a checkpoint on the left to inspect its encrypted DAG header and decrypted memory blocks.",
            Style::default().fg(TEXT_MUTED),
        )));
    }

    let para = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .scroll((app.inspector_scroll, 0))
        .block(pane_block(title, false));
    frame.render_widget(para, area);
}

fn render_sandbox_list(frame: &mut Frame, app: &TuiApp, area: Rect) {
    let title = format!("Ephemeral24h Sandboxes ({})", app.sandboxes.len());
    if app.sandboxes.is_empty() {
        let empty = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No active /larp sandboxes.",
                Style::default()
                    .fg(TEXT_PRIMARY)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                "Press l or run /larp <name> to isolate an experiment for 24 hours.",
                Style::default().fg(TEXT_MUTED),
            )),
        ])
        .wrap(Wrap { trim: true })
        .block(pane_block(title, app.input_mode == InputMode::Normal));
        frame.render_widget(empty, area);
        return;
    }

    let items: Vec<ListItem> = app
        .sandboxes
        .iter()
        .map(|sb| {
            let hours = sb.ttl_remaining_secs.max(0) / 3600;
            let mins = (sb.ttl_remaining_secs.max(0) % 3600) / 60;
            let role_badge = sb
                .persona_id
                .as_deref()
                .map(|p| format!(" [{}]", p))
                .unwrap_or_default();
            ListItem::new(vec![
                Line::from(vec![
                    Span::styled("[24H] ", Style::default().fg(AMBER).add_modifier(Modifier::BOLD)),
                    Span::styled(sb.sandbox_id.clone(), Style::default().fg(TEXT_PRIMARY)),
                    Span::styled(role_badge, Style::default().fg(CORAL)),
                ]),
                Line::from(Span::styled(
                    format!(
                        "      TTL {}h {:02}m · nodes:{} · INT16:{}",
                        hours, mins, sb.node_count, sb.surviving_int16_count
                    ),
                    Style::default().fg(TEXT_MUTED),
                )),
            ])
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(app.sandbox_selected));

    let list = List::new(items)
        .block(pane_block(title, app.input_mode == InputMode::Normal))
        .highlight_style(Style::default().bg(BG_SELECTED).add_modifier(Modifier::BOLD))
        .highlight_symbol("▸ ");

    frame.render_stateful_widget(list, area, &mut state);
}

fn render_sandbox_inspector(frame: &mut Frame, app: &TuiApp, area: Rect) {
    let mut lines: Vec<Line> = Vec::new();
    if let Some(ref insp) = app.sandbox_inspection {
        lines.push(Line::from(vec![
            Span::styled("Sandbox PR: ", Style::default().fg(TEXT_MUTED)),
            Span::styled(
                insp.sandbox_id.clone(),
                Style::default().fg(AMBER).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "   [m] merge  [x] drop",
                Style::default().fg(TEXT_MUTED),
            ),
        ]));
        if let Some(ref brief) = insp.larp_brief {
            lines.push(Line::from(vec![
                Span::styled("Persona   : ", Style::default().fg(TEXT_MUTED)),
                Span::styled(
                    format!("{} [{}]", brief.persona.title, brief.persona.id),
                    Style::default().fg(CORAL).add_modifier(Modifier::BOLD),
                ),
            ]));
            lines.push(Line::from(vec![
                Span::styled("Mission   : ", Style::default().fg(TEXT_MUTED)),
                Span::styled(brief.mission.clone(), Style::default().fg(TEXT_PRIMARY)),
            ]));
            lines.push(Line::from(vec![
                Span::styled("Focus     : ", Style::default().fg(TEXT_MUTED)),
                Span::styled(brief.focus.clone(), Style::default().fg(SKY)),
            ]));
            lines.push(Line::from(vec![
                Span::styled("Curated   : ", Style::default().fg(TEXT_MUTED)),
                Span::styled(
                    format!("{} parent block(s) injected", brief.curated_context.len()),
                    Style::default().fg(EMERALD),
                ),
            ]));
        }
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            format!("Surviving INT16_CORE Memories ({})", insp.surviving_memories.len()),
            Style::default().fg(CORAL).add_modifier(Modifier::BOLD),
        )));
        for m in &insp.surviving_memories {
            lines.push(Line::from(vec![
                Span::styled(format!("• {} ", m.block_id), Style::default().fg(SKY)),
                Span::styled(format!("({:.2}) ", m.importance), Style::default().fg(TEXT_MUTED)),
                Span::styled(m.summary.clone(), Style::default().fg(TEXT_PRIMARY)),
            ]));
        }
        if !insp.text_diffs.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                format!("Linked Workspace Diffs ({})", insp.text_diffs.len()),
                Style::default().fg(EMERALD).add_modifier(Modifier::BOLD),
            )));
            for (path, diff) in &insp.text_diffs {
                lines.push(Line::from(Span::styled(
                    format!("--- {}", path),
                    Style::default().fg(SKY),
                )));
                for dl in diff.lines().take(24) {
                    let color = if dl.starts_with('+') {
                        EMERALD
                    } else if dl.starts_with('-') {
                        CORAL
                    } else {
                        TEXT_SECONDARY
                    };
                    lines.push(Line::from(Span::styled(dl.to_string(), Style::default().fg(color))));
                }
            }
        }
    } else {
        lines.push(Line::from(Span::styled(
            "Select an active sandbox to review surviving INT16_CORE memories and sidecar diffs before merging.",
            Style::default().fg(TEXT_MUTED),
        )));
    }

    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((app.inspector_scroll, 0))
            .block(pane_block("PR Inspection".to_string(), false)),
        area,
    );
}

fn render_bridges_list(frame: &mut Frame, app: &TuiApp, area: Rect) {
    let title = format!("Bridge Nexus v2 ({})", app.bridges_heat.len());
    if app.bridges_heat.is_empty() {
        let empty = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No outgoing bridges linked yet.",
                Style::default().fg(TEXT_PRIMARY).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                "Link projects with `aif bridge link <project> <hash> SharedTruth`.",
                Style::default().fg(TEXT_MUTED),
            )),
        ])
        .wrap(Wrap { trim: true })
        .block(pane_block(title, app.input_mode == InputMode::Normal));
        frame.render_widget(empty, area);
        return;
    }

    let items: Vec<ListItem> = app
        .bridges_heat
        .iter()
        .map(|h| {
            let heat_tag = if h.tidal_active { "[WARM] " } else { "[COOL] " };
            let heat_col = if h.tidal_active { EMERALD } else { TEXT_MUTED };
            ListItem::new(vec![
                Line::from(vec![
                    Span::styled(heat_tag, Style::default().fg(heat_col).add_modifier(Modifier::BOLD)),
                    Span::styled(format!("{:?}", h.bridge_type), Style::default().fg(TEXT_PRIMARY)),
                ]),
                Line::from(Span::styled(
                    format!(
                        "       node:{} · coupling:{:.2}",
                        &h.target_node_hash[..h.target_node_hash.len().min(12)],
                        h.coupling_strength
                    ),
                    Style::default().fg(TEXT_MUTED),
                )),
            ])
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(app.bridge_selected));
    frame.render_stateful_widget(
        List::new(items)
            .block(pane_block(title, app.input_mode == InputMode::Normal))
            .highlight_style(Style::default().bg(BG_SELECTED).add_modifier(Modifier::BOLD))
            .highlight_symbol("▸ "),
        area,
        &mut state,
    );
}

fn render_bridges_inspector(frame: &mut Frame, app: &TuiApp, area: Rect) {
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(Span::styled(
        format!(
            "Registered Projects in ~/.aif/bridges.idx ({})",
            app.registered_projects.len()
        ),
        Style::default().fg(CORAL).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(Span::styled(
        "Hint: /project <name> to switch  ·  /open <name|uuid|path>  ·  /cd <dir>  ·  Enter to switch",
        Style::default().fg(TEXT_MUTED),
    )));
    lines.push(Line::from(""));

    for proj in &app.registered_projects {
        lines.push(Line::from(vec![
            Span::styled(
                format!("• {} ", proj.project_id),
                Style::default().fg(TEXT_PRIMARY).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("({})", format_uuid(&proj.project_uuid)),
                Style::default().fg(SKY),
            ),
        ]));
        lines.push(Line::from(Span::styled(
            format!("  {}", proj.workspace_dir),
            Style::default().fg(TEXT_MUTED),
        )));
    }

    if let Some(h) = app.bridges_heat.get(app.bridge_selected) {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Selected Bridge Details",
            Style::default().fg(EMERALD).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(Span::styled(
            format!("bridge_id: {}", h.bridge_id),
            Style::default().fg(TEXT_SECONDARY),
        )));
        lines.push(Line::from(Span::styled(
            format!("target_uuid: {}", h.target_project_uuid),
            Style::default().fg(TEXT_SECONDARY),
        )));
        lines.push(Line::from(Span::styled(
            format!("tidal_active: {}", h.tidal_active),
            Style::default().fg(if h.tidal_active { EMERALD } else { TEXT_MUTED }),
        )));
    }

    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((app.inspector_scroll, 0))
            .block(pane_block("Bridge Registry & Tidal Heat".to_string(), false)),
        area,
    );
}

fn render_sidecar_diff_inspector(frame: &mut Frame, app: &TuiApp, area: Rect) {
    let mut lines: Vec<Line> = Vec::new();
    if let Some(ref bundle) = app.selected_diff_bundle {
        lines.push(Line::from(vec![
            Span::styled("Sidecar Snapshot ", Style::default().fg(CORAL).add_modifier(Modifier::BOLD)),
            Span::styled(
                format!(
                    "files:{} · text_diffs:{} · binary_changes:{}",
                    bundle.entries.len(),
                    bundle.text_diffs.len(),
                    bundle.binary_changes.len()
                ),
                Style::default().fg(TEXT_MUTED),
            ),
        ]));
        lines.push(Line::from(""));

        if bundle.text_diffs.is_empty() && bundle.binary_changes.is_empty() {
            lines.push(Line::from(Span::styled(
                "No text or binary diffs recorded in this snapshot (clean baseline).",
                Style::default().fg(TEXT_MUTED),
            )));
        } else {
            for (path, diff) in &bundle.text_diffs {
                lines.push(Line::from(Span::styled(
                    format!("@@ {} @@", path),
                    Style::default().fg(SKY).add_modifier(Modifier::BOLD),
                )));
                for dl in diff.lines() {
                    let style = if dl.starts_with('+') {
                        Style::default().fg(EMERALD)
                    } else if dl.starts_with('-') {
                        Style::default().fg(CORAL)
                    } else {
                        Style::default().fg(TEXT_SECONDARY)
                    };
                    lines.push(Line::from(Span::styled(dl.to_string(), style)));
                }
                lines.push(Line::from(""));
            }
            for bc in &bundle.binary_changes {
                lines.push(Line::from(Span::styled(
                    format!("[BIN:{}] {} ({} bytes)", bc.status, bc.rel_path, bc.size),
                    Style::default().fg(AMBER),
                )));
            }
        }
    } else {
        lines.push(Line::from(Span::styled(
            "Selected checkpoint has no linked .aif/objects/ diff sidecar.",
            Style::default().fg(TEXT_MUTED),
        )));
    }

    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((app.inspector_scroll, 0))
            .block(pane_block("BLAKE3 + Zstd Sidecar Diff Viewer".to_string(), false)),
        area,
    );
}

fn render_status_line(frame: &mut Frame, app: &TuiApp, area: Rect) {
    let tone_color = match app.status_tone {
        StatusTone::Info => TEXT_SECONDARY,
        StatusTone::Success => EMERALD,
        StatusTone::Warning => AMBER,
        StatusTone::Error => CORAL,
    };

    let line = Line::from(vec![
        Span::styled(" ● ", Style::default().fg(tone_color)),
        Span::styled(app.status_message.clone(), Style::default().fg(tone_color)),
    ]);

    frame.render_widget(
        Paragraph::new(line).style(Style::default().bg(BG_CANVAS)),
        area,
    );
}

fn render_command_bar(frame: &mut Frame, app: &TuiApp, area: Rect) {
    let active = app.input_mode == InputMode::Command;
    let prompt_text = if active {
        Line::from(vec![
            Span::styled(" > ", Style::default().fg(CORAL).add_modifier(Modifier::BOLD)),
            Span::styled(app.command_input.clone(), Style::default().fg(TEXT_PRIMARY)),
            Span::styled("█", Style::default().fg(CORAL)),
        ])
    } else {
        Line::from(vec![
            Span::styled(" > ", Style::default().fg(TEXT_MUTED)),
            Span::styled(
                "Press / for slash commands, i to type a checkpoint summary, ? for shortcuts, q to quit",
                Style::default().fg(TEXT_MUTED),
            ),
        ])
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if active { CORAL } else { BORDER_SUBTLE }))
        .style(Style::default().bg(BG_SURFACE));

    frame.render_widget(Paragraph::new(prompt_text).block(block), area);
}

fn render_command_palette(frame: &mut Frame, app: &TuiApp, command_bar_area: Rect) {
    let matches = matching_slash_commands(&app.command_input);
    if matches.is_empty() {
        return;
    }

    let visible_rows = matches.len().min(7) as u16;
    let height = visible_rows + 2;
    let y = command_bar_area.y.saturating_sub(height);
    let palette_area = Rect {
        x: command_bar_area.x,
        y,
        width: command_bar_area.width.min(92),
        height,
    };

    frame.render_widget(Clear, palette_area);

    let items: Vec<ListItem> = matches
        .iter()
        .take(7)
        .map(|spec| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("{:<20}", spec.usage),
                    Style::default().fg(CORAL).add_modifier(Modifier::BOLD),
                ),
                Span::styled(spec.description, Style::default().fg(TEXT_SECONDARY)),
            ]))
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(app.palette_selected.min(items.len().saturating_sub(1))));

    let list = List::new(items)
        .block(
            Block::default()
                .title(Span::styled(
                    " Slash Commands (Tab to complete, Enter to run) ",
                    Style::default().fg(TEXT_PRIMARY).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(CORAL))
                .style(Style::default().bg(BG_CANVAS)),
        )
        .highlight_style(Style::default().bg(BG_SELECTED));

    frame.render_stateful_widget(list, palette_area, &mut state);
}

fn render_help_overlay(frame: &mut Frame, area: Rect) {
    let width = area.width.min(74);
    let height = area.height.min(20);
    let popup = Rect {
        x: area.x + (area.width.saturating_sub(width)) / 2,
        y: area.y + (area.height.saturating_sub(height)) / 2,
        width,
        height,
    };

    frame.render_widget(Clear, popup);

    let help_lines = vec![
        Line::from(Span::styled(
            "Navigation & Views",
            Style::default().fg(CORAL).add_modifier(Modifier::BOLD),
        )),
        Line::from("  1 / 2 / 3 / 4 or Tab    Switch between DAG, Sandboxes, Bridges, Diffs"),
        Line::from("  j / k or ↑ / ↓          Move selection up / down"),
        Line::from("  J / K or PgUp / PgDn    Scroll the right-hand inspector"),
        Line::from(""),
        Line::from(Span::styled(
            "Quick Actions (Normal Mode)",
            Style::default().fg(CORAL).add_modifier(Modifier::BOLD),
        )),
        Line::from("  / or : or i             Open OpenCode-style command bar"),
        Line::from("  c                       Pre-fill /checkpoint <summary>"),
        Line::from("  t                       Lock selected node in True Vacuum (TV)"),
        Line::from("  e                       Pre-fill /evaporate for selected TV node"),
        Line::from("  l                       Pre-fill /larp <name> to spawn 24h sandbox"),
        Line::from("  m / x                   Merge or drop selected sandbox (Tab 2)"),
        Line::from("  g / r / q               Run GC / Refresh state / Quit TUI"),
        Line::from(""),
        Line::from(Span::styled(
            "Tip: Type plain text in the command bar + Enter to save a checkpoint fast.",
            Style::default().fg(EMERALD),
        )),
    ];

    let widget = Paragraph::new(help_lines)
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .title(Span::styled(
                    " AIF v4.5 Keyboard & Command Guide (Esc or ? to close) ",
                    Style::default().fg(TEXT_PRIMARY).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(CORAL))
                .style(Style::default().bg(BG_SURFACE)),
        );

    frame.render_widget(widget, popup);
}

/// Runs the interactive terminal UI loop in alternate screen mode, restoring terminal cleanly on exit.
pub fn run_tui(
    workspace_root: &Path,
    project_id: &str,
    model_id: &str,
    aif_home: &Path,
    idx_path: &Path,
    keys: DerivedKeys,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut app = TuiApp::new(
        workspace_root.to_path_buf(),
        project_id.to_string(),
        model_id.to_string(),
        aif_home.to_path_buf(),
        idx_path.to_path_buf(),
        keys,
    )?;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let loop_result = (|| -> io::Result<()> {
        while !app.should_quit {
            terminal.draw(|f| render_tui(f, &app))?;
            if event::poll(Duration::from_millis(120))? {
                if let Event::Key(key) = event::read()? {
                    app.handle_key(key);
                }
            }
            app.anim_tick = app.anim_tick.wrapping_add(1);
        }
        Ok(())
    })();

    let _ = disable_raw_mode();
    let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen);
    let _ = terminal.show_cursor();

    loop_result?;
    Ok(())
}
