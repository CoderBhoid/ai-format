import React, { useState } from 'react';
import { AnimatePresence, motion, useReducedMotion } from 'framer-motion';
import { BlurTextReveal, CopyButton, SMOOTH_EASE, SectionOverline, SmoothReveal } from './ui';
import { cn } from '../utils/cn';

type DocTab = 'quickstart' | 'cli' | 'binary' | 'changelog';

const DOC_TABS: { id: DocTab; label: string }[] = [
  { id: 'quickstart', label: 'Quick start' },
  { id: 'cli', label: 'Commands & shortcuts' },
  { id: 'binary', label: 'How .ai files work' },
  { id: 'changelog', label: 'What’s new' },
];

export const AGENT_PROMPT = `Please set up AIF (.ai v4.5) in this project so you have private, persistent memory across every chat.

What AIF is:
AIF is a free, offline tool that stores encrypted project memory inside .aif/projects/<project-name>/ organized into 4 folders (tv, int16, int8, int2 — or custom levels like int4, int5, int6), keeps file changes in .aif/objects/, lets you pin rules forever or lock files read-only, and gives you 24-hour helper spaces for focused tasks.

1. Learn how AIF works:
Read the README and docs from the official GitHub repo:
https://github.com/CoderBhoid/ai-format

2. Install and initialize AIF (if not already installed):
- Check \`aif --version\`. If missing or older than 4.5.0, install it:
  * Linux / macOS: \`curl -fsSL https://ai.sednium.com/install.sh | sh\`
  * Windows (PowerShell): \`irm https://ai.sednium.com/install.ps1 | iex\`
  * From source: \`cargo install --git https://github.com/CoderBhoid/ai-format.git\`
- Run \`aif init\` in this project root. (If you don't have terminal access, give me the exact command to run.)

3. Add AIF to your own harness so it runs automatically at the start of every prompt:
Detect which coding harness or editor you are running in and configure its native plugin, hook, or auto-loaded rule file (for example: Claude Code hooks / CLAUDE.md, Cursor .cursor/rules/aif.mdc, OpenCode plugin / config, Windsurf .windsurfrules, Copilot .github/copilot-instructions.md, or AGENTS.md) so that:
- At the start of every prompt/session, you automatically run \`aif recall --core-and-bridge --json\` to load project memory before making changes.
- After meaningful edits or decisions, you automatically save progress with \`aif checkpoint --summary "<short summary>"\` (optionally pass \`--bits 4\` / \`--bits 6\` for custom detail folders).
- When I ask to pin a rule so it never fades (still editable), lock a file strictly read-only, customize detail tiers (like \`int4\`, \`int5\`, \`int6\`), spin up a focused helper agent (like \`/larp make an adversarial review\`), branch, undo, or share notes across projects, use the matching \`aif\` command (\`aif tv\`, \`aif --locked\`, \`aif tv --locked\`, \`aif tiers\`, \`aif larp\`, \`aif recall --sandbox <id>\`, \`aif pr\`, \`aif naif\`, \`aif blame\`, \`aif bridge\`).

4. Verify:
Save an initial checkpoint with \`aif checkpoint --summary "Initialized AIF memory" --json\` and tell me which harness hook/plugin file you configured.`;

const CLI_COMMANDS = [
  { cmd: 'aif  /  aif tui', desc: 'Open the full-screen terminal view to browse notes, file changes, helper spaces, and linked projects.' },
  { cmd: 'aif init [--project <name>] [--tiers 16,8,2]', desc: 'Create .aif/projects/<name>/ with tv, int16, int8, int2 (or your custom bit folders) and local file-diff storage.' },
  { cmd: 'aif checkpoint -s "..." [--bits <2..16>]', desc: 'Save a memory note into the matching tier folder and record a tiny line-delta backup of changed files.' },
  { cmd: 'aif tiers [--set 16,6,4,2]', desc: 'View or customize your project’s bit-depth folders (for example int4, int5, int6, int12) anytime.' },
  { cmd: 'aif tv [hash] [--locked] | --evaporate <h> --confirm', desc: 'Keep a note sharp forever in tv/ while your AI can still update it. Add --locked to make it read-only (editable: false).' },
  { cmd: 'aif --locked  /  aif --unlock --confirm', desc: 'Lock an entire project strictly read-only (editable: false) until you explicitly unlock it.' },
  { cmd: 'aif naif <hash> [--sync-files]', desc: 'Start a clean history branch from any older save (and optionally restore files to that point).' },
  { cmd: 'aif larp "<mission>" [--persona <r>] [--files <f>]', desc: 'Spin up a 24-hour helper agent with hand-picked context for one narrow job (like an adversarial code review).' },
  { cmd: 'aif recall --sandbox <id> [--json]', desc: 'Load only a helper agent’s assigned role, narrow focus, and selected parent notes.' },
  { cmd: 'aif pr [list|inspect|merge|drop]', desc: 'Review a helper agent’s findings and file changes, keep the good parts, or drop it.' },
  { cmd: 'aif blame "<query>" [--revert <hash>]', desc: 'Find when a topic or file changed in history, and optionally undo that change.' },
  { cmd: 'aif bridge [link|list|heat|prune]', desc: 'Link selected notes across different projects with private read-only keys.' },
  { cmd: 'aif cherrypick <uuid> <hash> [--with-diff]', desc: 'Copy a single note (and optional file change) from another linked project.' },
  { cmd: 'aif gc', desc: 'Clean up expired 24-hour spaces, prune unused objects, and show how much disk space you saved.' },
  { cmd: 'aif update [--check | --migrate-only]', desc: 'Download the latest release and safely upgrade older local .ai files.' },
];

const TUI_KEYS = [
  { key: '0–4 / Tab', action: 'Switch between Home, History, Helper Spaces, Linked Projects, and File Changes' },
  { key: 'j / k / ↑ / ↓', action: 'Move up and down through saved notes or helper spaces' },
  { key: 'J / K / PgUp / PgDn', action: 'Scroll the detail and file-diff preview on the right' },
  { key: '/ or : or i', action: 'Focus the bottom command bar (/tv, /tv --locked, /locked, /unlock, /larp)' },
  { key: 'Enter (plain text)', action: 'Type any short summary and press Enter to save a note right away' },
  { key: 'c / t / l / m / g', action: 'Quick keys: save note, pin TV (editable), start 24h /larp, merge test, clean up' },
  { key: '? / q', action: 'Show all keyboard shortcuts / Quit' },
];

const CHANGELOG_ENTRIES = [
  {
    version: 'v4.5',
    badge: 'Current release',
    highlight: true,
    title: 'Organized project folders, custom bit levels, history, True Vacuum, locks & terminal screen',
    items: [
      'Moved project storage cleanly inside .aif/projects/<project-name>/ with four built-in chat folders (tv/, int16/, int8/, int2/) so workspaces stay tidy and easy to manage.',
      'Added customizable detail levels (aif tiers --set 16,6,4,2 or --bits <2..16>) so you can create your own precision folders like int4/, int5/, or int6/.',
      'Added Git-style save history with branching (aif naif), causal history search & undo (aif blame --revert), and automatic upgrades from older v3/v4/v4.1 files.',
      'Separated never-fading True Vacuum (aif tv, stays editable by your AI) from strict read-only locks (aif --locked and aif tv --locked, editable: false).',
      'Added 24-hour focused helper agents (aif larp / aif pr), compact zstd line-delta code diff storage in .aif/objects/, private cross-project links, an interactive terminal screen with the centered AIF ASCII logo, and a one-command updater (aif update).',
    ],
  },
  {
    version: 'v4.1',
    badge: 'Oct 2026',
    highlight: false,
    title: 'Zero-token Git hooks, shell exit traps, multi-harness plugins & model-agnostic rebrand',
    items: [
      'Added an automatic Git post-commit hook installer in aif init so every commit records project progress into memory with zero extra AI tokens or tool calls.',
      'Added automatic shell and app close exit traps (~/.bashrc and ~/.zshrc) that checkpoint your session in milliseconds when a terminal or IDE closes.',
      'Built native plugin & multi-harness setup rules covering Claude Code, Cursor, Windsurf, Copilot, and AGENTS.md alongside the universal agent setup prompt.',
      'Rebranded AIF as deterministic, model-agnostic, local-first version control and state checkpoints for any AI coding assistant.',
    ],
  },
  {
    version: 'v4.0',
    badge: 'Oct 2026',
    highlight: false,
    title: 'Complete Rust engine rewrite, three memory rings & cross-project bridge',
    items: [
      'Rewrote the entire engine from Python into a fast, single-binary compiled Rust CLI (aif) built to run smoothly offline on everyday laptops.',
      'Introduced 256-bit single-key deterministic encryption with restricted local keychains (0600 permissions) and authenticated block unpacking.',
      'Implemented the three automatic memory rings (16-bit full detail, 8-bit trimmed summaries, and 2-bit short takeaways) plus the first cross-project bridge (bridge_nexus.ai).',
      'Added OS-level crash protection (aif scratch + SIGINT/SIGTERM signal trapping) so Ctrl+C or sudden stops never lose in-flight work, plus one-line install.sh / install.ps1 installers.',
    ],
  },
  {
    version: 'v3.0',
    badge: 'Jun 2026',
    highlight: false,
    title: 'Block-partitioned Python engine, lazy loading & linked memory graph',
    items: [
      'Shipped the first working .ai-format suite in Python (ai_format_production.py, ai_format_temporal.py, autonomous_optimizer.py, save_active_context.py, recall_context.py, and ai.bat).',
      'Added Encrypt-then-MAC authenticated encryption and partial envelope unpacking so an AI can decrypt only the exact block it needs instead of reading the whole file.',
      'Built importance-weighted decay (keeping frequently used notes sharp while compressing unused ones), crypto hash links forming a knowledge graph, and initial AGENTS.md / SKILL.md agent rules.',
    ],
  },
  {
    version: 'v2.0',
    badge: 'Early 2026',
    highlight: false,
    title: 'Forgetting curves, L1/L2/L3 memory hierarchy & cross-model fallback',
    items: [
      'Designed Ebbinghaus forgetting curves combined with attention weighting so important project facts resist fading over time.',
      'Mapped out the L1 active chat / L2 local notes / L3 encrypted .ai archive workflow to keep active chat windows fast and clean.',
      'Added compressed text fallback strategies so different AI models can share and read the same saved project history without model lock-in.',
    ],
  },
  {
    version: 'v1.0',
    badge: 'Origin',
    highlight: false,
    title: 'The .ai file format concept & security blueprint (research.md)',
    items: [
      'Authored the original .ai-format architecture paper proposing a private, compact binary alternative to messy .md, .txt, and .json note dumps.',
      'Explored low-bit memory compression (from 16-bit down to 4-bit and 2-bit), compact gist summaries, and post-quantum / authenticated local encryption (ML-KEM + AES-256-GCM / ChaCha20).',
      'Established the core principle that still powers AIF today: fast local memory that belongs strictly to you, completely offline and free.',
    ],
  },
];

export function DocPortal() {
  const [activeTab, setActiveTab] = useState<DocTab>('quickstart');
  const prefersReduced = useReducedMotion();

  const handleKeyDown = (e: React.KeyboardEvent<HTMLButtonElement>, idx: number) => {
    if (e.key === 'ArrowRight' || e.key === 'ArrowDown') {
      e.preventDefault();
      setActiveTab(DOC_TABS[(idx + 1) % DOC_TABS.length].id);
    } else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') {
      e.preventDefault();
      setActiveTab(DOC_TABS[(idx - 1 + DOC_TABS.length) % DOC_TABS.length].id);
    }
  };

  return (
    <section id="docs" aria-labelledby="docs-heading" className="py-20 sm:py-24">
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        <div className="max-w-2xl">
          <SmoothReveal>
            <SectionOverline>05. Documentation</SectionOverline>
          </SmoothReveal>
          <BlurTextReveal
            as="h2"
            id="docs-heading"
            text="One prompt to set up any AI"
            className="mt-3 font-serif text-3xl font-medium leading-[1.18] tracking-[-0.02em] text-ink-primary sm:text-4xl"
          />
          <BlurTextReveal
            as="p"
            delay={0.18}
            text="Works with any coding assistant, local model, or shell script. No accounts or lock-in."
            className="mt-4 text-base leading-relaxed text-ink-secondary"
          />
        </div>

        {/* Accessible ARIA Tablist */}
        <div
          role="tablist"
          aria-label="Documentation sections"
          className="mt-10 flex flex-wrap gap-2 border-b border-border-subtle pb-4"
        >
          {DOC_TABS.map((tab, idx) => {
            const selected = activeTab === tab.id;
            return (
              <button
                key={tab.id}
                type="button"
                role="tab"
                id={`doc-tab-${tab.id}`}
                aria-selected={selected}
                aria-controls={`doc-panel-${tab.id}`}
                tabIndex={selected ? 0 : -1}
                onClick={() => setActiveTab(tab.id)}
                onKeyDown={(e) => handleKeyDown(e, idx)}
                className={cn(
                  'press-scale hover-lift min-h-[42px] rounded-lg border px-4 py-2 text-sm font-medium cursor-pointer',
                  selected
                    ? 'border-accent bg-accent text-ink-on-accent font-semibold shadow-[0_6px_22px_-8px_rgba(249,92,75,0.65)]'
                    : 'border-border-subtle bg-surface-card text-ink-secondary hover:border-accent/50 hover:bg-surface-elevated hover:text-ink-primary'
                )}
              >
                {tab.label}
              </button>
            );
          })}
        </div>

        {/* Tabpanel */}
        <AnimatePresence mode="wait">
          <motion.div
            key={activeTab}
            role="tabpanel"
            id={`doc-panel-${activeTab}`}
            aria-labelledby={`doc-tab-${activeTab}`}
            initial={
              prefersReduced
                ? { opacity: 0 }
                : { opacity: 0, filter: 'blur(5px)', y: 8 }
            }
            animate={
              prefersReduced
                ? { opacity: 1 }
                : { opacity: 1, filter: 'blur(0px)', y: 0 }
            }
            exit={
              prefersReduced
                ? { opacity: 0 }
                : { opacity: 0, filter: 'blur(4px)', y: -6 }
            }
            transition={{ duration: prefersReduced ? 0.14 : 0.28, ease: SMOOTH_EASE }}
            className="mt-8"
          >
            {activeTab === 'quickstart' && (
              <div className="surface-elevated rounded-2xl p-6 sm:p-8">
                <div className="flex flex-wrap items-start justify-between gap-4">
                  <div className="max-w-2xl">
                    <h3 className="font-serif text-2xl font-medium text-ink-primary">
                      Paste one prompt — your AI sets up everything
                    </h3>
                    <p className="mt-2 text-sm leading-relaxed text-ink-secondary">
                      Copy this into Claude Code, Cursor, OpenCode, Windsurf, Codex, or any coding
                      AI. It learns AIF from GitHub, installs it, sets up your project folder, and
                      connects AIF to its own workflow so memory loads automatically on every
                      prompt.
                    </p>
                  </div>
                  <CopyButton
                    text={AGENT_PROMPT}
                    label="Copy setup prompt"
                    copiedLabel="Prompt copied"
                  />
                </div>

                <pre className="mt-5 max-h-[420px] overflow-auto overscroll-contain rounded-xl border border-border-subtle bg-surface-inset p-4 sm:p-5 text-xs leading-6 text-ink-secondary whitespace-pre-wrap">
                  <code>{AGENT_PROMPT}</code>
                </pre>

                <p className="mt-4 text-xs text-ink-muted">
                  Prefer to install manually? Grab the script or source code on{' '}
                  <a
                    href="https://github.com/CoderBhoid/ai-format"
                    target="_blank"
                    rel="noopener noreferrer"
                    className="link-editorial text-ink-secondary"
                  >
                    github.com/CoderBhoid/ai-format
                  </a>
                  .
                </p>
              </div>
            )}

            {activeTab === 'cli' && (
              <div className="grid grid-cols-1 gap-6 lg:grid-cols-12">
                <div className="surface-elevated rounded-2xl p-6 lg:col-span-7">
                  <h3 className="font-serif text-xl font-medium text-ink-primary">
                    CLI commands
                  </h3>
                  <p className="mt-1 text-sm text-ink-muted">
                    Add <code className="text-ink-primary">--json</code> to any command when
                    connecting scripts or automation.
                  </p>
                  <div className="mt-5 overflow-x-auto">
                    <table className="w-full border-collapse text-start text-sm">
                      <thead>
                        <tr className="border-b border-border-subtle text-xs font-semibold text-ink-muted">
                          <th scope="col" className="pb-3 pe-4 text-start font-medium">Command</th>
                          <th scope="col" className="pb-3 text-start font-medium">What it does</th>
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-border-subtle">
                        {CLI_COMMANDS.map((row) => (
                          <tr
                            key={row.cmd}
                            className="transition-colors duration-150 hover:bg-surface-elevated/60"
                          >
                            <td className="px-2 py-3 pe-4 align-top text-xs font-medium text-accent-soft whitespace-nowrap">
                              {row.cmd}
                            </td>
                            <td className="px-2 py-3 align-top text-xs leading-relaxed text-ink-secondary">
                              {row.desc}
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </div>

                <div className="surface-elevated rounded-2xl p-6 lg:col-span-5">
                  <h3 className="font-serif text-xl font-medium text-ink-primary">
                    Terminal screen shortcuts
                  </h3>
                  <p className="mt-1 text-sm text-ink-muted">
                    Fast keyboard navigation so you don’t have to memorize long command flags.
                  </p>
                  <dl className="mt-5 divide-y divide-border-subtle">
                    {TUI_KEYS.map((item) => (
                      <div
                        key={item.key}
                        className="rounded-md px-2 py-3 transition-colors duration-150 hover:bg-surface-elevated/55"
                      >
                        <dt className="text-xs font-semibold text-ink-primary">
                          {item.key}
                        </dt>
                        <dd className="mt-1 text-xs leading-relaxed text-ink-muted">
                          {item.action}
                        </dd>
                      </div>
                    ))}
                  </dl>
                </div>
              </div>
            )}

            {activeTab === 'binary' && (
              <div className="surface-elevated rounded-2xl p-6 sm:p-8">
                <h3 className="font-serif text-xl font-medium text-ink-primary">
                  How your project folder is organized
                </h3>
                <p className="mt-2 max-w-[68ch] text-sm leading-relaxed text-ink-secondary">
                  Instead of dropping loose files in your project root, AIF organizes every project
                  cleanly inside <code className="text-ink-primary">.aif/projects/&lt;project-name&gt;/</code>{' '}
                  with dedicated tier folders—and you can add custom bit levels like{' '}
                  <code className="text-ink-primary">int4/</code>,{' '}
                  <code className="text-ink-primary">int5/</code>, or{' '}
                  <code className="text-ink-primary">int6/</code> anytime. Older root-level{' '}
                  <code className="text-ink-primary">.ai</code> files still load and upgrade seamlessly.
                </p>

                <div className="mt-6 overflow-x-auto">
                  <table className="w-full border-collapse text-start text-sm">
                    <thead>
                      <tr className="border-b border-border-subtle text-xs font-semibold text-ink-muted">
                        <th scope="col" className="pb-3 pe-4 text-start font-medium">Folder or file</th>
                        <th scope="col" className="pb-3 pe-4 text-start font-medium">Detail level</th>
                        <th scope="col" className="pb-3 text-start font-medium">What lives inside</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-border-subtle text-xs">
                      <tr>
                        <td className="py-3 pe-4 font-semibold text-ink-primary">.aif/projects/&lt;name&gt;/tv/</td>
                        <td className="tabular py-3 pe-4 text-accent">Never fades</td>
                        <td className="py-3 text-ink-secondary">
                          Pinned project rules kept sharp forever while still editable by your AI (add{' '}
                          <code className="text-ink-primary">--locked</code> to make read-only).
                        </td>
                      </tr>
                      <tr>
                        <td className="py-3 pe-4 font-semibold text-ink-primary">.aif/projects/&lt;name&gt;/int16/</td>
                        <td className="tabular py-3 pe-4 text-ink-muted">16-bit full</td>
                        <td className="py-3 text-ink-secondary">
                          Recent chats, active architecture choices, and exact notes loaded at the start of each session.
                        </td>
                      </tr>
                      <tr>
                        <td className="py-3 pe-4 font-semibold text-ink-primary">.aif/projects/&lt;name&gt;/int8/</td>
                        <td className="tabular py-3 pe-4 text-ink-muted">8-bit summary</td>
                        <td className="py-3 text-ink-secondary">
                          Older working notes trimmed down to key points so they stay useful without wasting space.
                        </td>
                      </tr>
                      <tr>
                        <td className="py-3 pe-4 font-semibold text-ink-primary">.aif/projects/&lt;name&gt;/int2/</td>
                        <td className="tabular py-3 pe-4 text-ink-muted">2-bit core ideas</td>
                        <td className="py-3 text-ink-secondary">
                          Long-term takeaways distilled into tiny connected summaries.
                        </td>
                      </tr>
                      <tr>
                        <td className="py-3 pe-4 font-semibold text-ink-primary">.aif/projects/&lt;name&gt;/int&lt;N&gt;/</td>
                        <td className="tabular py-3 pe-4 text-ink-muted">Custom (1–16 bit)</td>
                        <td className="py-3 text-ink-secondary">
                          Any custom detail folders you choose (such as <code className="text-ink-primary">int4/</code>,{' '}
                          <code className="text-ink-primary">int5/</code>, or <code className="text-ink-primary">int6/</code>)
                          via <code className="text-ink-primary">aif tiers --set</code>.
                        </td>
                      </tr>
                      <tr>
                        <td className="py-3 pe-4 font-semibold text-ink-primary">.aif/objects/</td>
                        <td className="tabular py-3 pe-4 text-ink-muted">Line-deltas</td>
                        <td className="py-3 text-ink-secondary">
                          Compact zstd file-change history kept separate from chats so big diffs never slow down your AI.
                        </td>
                      </tr>
                    </tbody>
                  </table>
                </div>
              </div>
            )}

            {activeTab === 'changelog' && (
              <div className="space-y-4">
                {CHANGELOG_ENTRIES.map((release) => (
                  <article
                    key={release.version}
                    className="surface-elevated card-interactive rounded-2xl p-6"
                  >
                    <div className="flex flex-wrap items-baseline justify-between gap-2">
                      <h3 className="font-serif text-xl font-medium text-ink-primary">
                        {release.version} — {release.title}
                      </h3>
                      <span
                        className={cn(
                          'tabular text-xs font-medium',
                          release.highlight ? 'text-accent' : 'text-ink-muted'
                        )}
                      >
                        {release.badge}
                      </span>
                    </div>
                    <ul className="mt-4 list-disc space-y-2 ps-5 text-sm leading-relaxed text-ink-secondary">
                      {release.items.map((item) => (
                        <li key={item}>{item}</li>
                      ))}
                    </ul>
                  </article>
                ))}
              </div>
            )}
          </motion.div>
        </AnimatePresence>
      </div>
    </section>
  );
}
