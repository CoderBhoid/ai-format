import { useEffect, useMemo, useState } from 'react';
import { BlurTextReveal, SectionOverline, SmoothReveal } from './ui';
import {
  CUSTOM_BIT_MARKS,
  IDEA_LINKS,
  IDEA_NODES,
  MATRIX_CELL_COUNT,
  MATRIX_COLS,
  MATRIX_ROWS,
  MEMORY_PRESETS,
  TierProfile,
  computeTierProfile,
  computeTileStyle,
} from '../utils/decayVisualizer';
import { cn } from '../utils/cn';

function SavedNotePreview({ profile }: { profile: TierProfile }) {
  const folderPath = `.aif/projects/my-app/${profile.folder}database-migration.ai`;

  if (profile.isTrueVacuum) {
    return (
      <div className="space-y-3 text-xs leading-relaxed text-ink-secondary">
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border-subtle/70 pb-2 text-[11px] text-ink-muted">
          <span className="truncate text-accent">{folderPath}</span>
          <span>Never fades · Editable</span>
        </div>
        <p className="font-semibold text-ink-primary">Project Rules — Database &amp; Privacy</p>
        <ul className="list-disc space-y-1.5 ps-4">
          <li>Keep all user sessions encrypted locally before writing to disk.</li>
          <li>Always back up the SQLite file before running a schema update.</li>
          <li>Never drop tables automatically without asking first.</li>
        </ul>
        <p className="text-[11px] text-ink-muted">
          Tip: Run <span className="text-ink-primary">aif tv --locked</span> if you want this note strictly read-only.
        </p>
      </div>
    );
  }

  if (profile.bits >= 12) {
    return (
      <div className="space-y-3 text-xs leading-relaxed text-ink-secondary">
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border-subtle/70 pb-2 text-[11px] text-ink-muted">
          <span className="truncate text-ink-secondary">{folderPath}</span>
          <span>Full conversation kept</span>
        </div>
        <p className="font-semibold text-ink-primary">Database Migration — Active Session</p>
        <p>
          Switched the local database from flat JSON files to SQLite at <span className="text-accent">sqlite://app.db</span> with
          3 automatic retries. Verified users, sessions, and settings tables all migrated cleanly and passed every check.
        </p>
        <div className="space-y-1 rounded-lg bg-surface-inset/70 p-2.5 text-[11px] text-ink-muted">
          <p className="text-status-ok">Connected to local database</p>
          <p>Checked existing tables: users, sessions, settings</p>
          <p className="text-status-ok">All 14 migration checks passed</p>
        </div>
      </div>
    );
  }

  if (profile.bits >= 7) {
    return (
      <div className="space-y-3 text-xs leading-relaxed text-ink-secondary">
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border-subtle/70 pb-2 text-[11px] text-ink-muted">
          <span className="truncate text-ink-secondary">{folderPath}</span>
          <span>Key points kept</span>
        </div>
        <p className="font-semibold text-ink-primary">Database Migration — Summary</p>
        <ul className="list-disc space-y-1.5 ps-4">
          <li>Moved local storage to <span className="text-accent">sqlite://app.db</span> (3 retries).</li>
          <li>Migrated users, sessions, and settings cleanly.</li>
          <li className="text-status-ok">All 14 checks passed.</li>
        </ul>
      </div>
    );
  }

  if (profile.bits >= 4) {
    return (
      <div className="space-y-3 text-xs leading-relaxed text-ink-secondary">
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border-subtle/70 pb-2 text-[11px] text-ink-muted">
          <span className="truncate text-ink-secondary">{folderPath}</span>
          <span>Short highlights ({profile.bits}-bit)</span>
        </div>
        <p className="font-semibold text-ink-primary">Database Migration</p>
        <p>
          Switched to SQLite (<span className="text-accent">app.db</span>, 3 retries). Users, sessions, and settings verified.
        </p>
      </div>
    );
  }

  return (
    <div className="space-y-3 text-xs leading-relaxed text-ink-secondary">
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border-subtle/70 pb-2 text-[11px] text-ink-muted">
        <span className="truncate text-ink-secondary">{folderPath}</span>
        <span>Core idea only</span>
      </div>
      <p className="font-semibold text-ink-primary">Database Migration</p>
      <p>
        Moved project storage to local SQLite and verified all tables. Linked to Auth, Privacy, and Tests.
      </p>
    </div>
  );
}

function curvedLinkPath(x1: number, y1: number, x2: number, y2: number): string {
  const mx = (x1 + x2) / 2;
  const my = (y1 + y2) / 2;
  const dx = x2 - x1;
  const dy = y2 - y1;
  // Gentle organic bend perpendicular to the segment
  const cx = mx - dy * 0.1;
  const cy = my + dx * 0.1;
  return `M ${x1} ${y1} Q ${cx.toFixed(1)} ${cy.toFixed(1)} ${x2} ${y2}`;
}

function IdeaConstellation({ visible }: { visible: boolean }) {
  return (
    <div
      data-testid="int2-concept-graph"
      className="pointer-events-none absolute inset-0 transition-opacity duration-700 ease-out"
      style={{ opacity: visible ? 1 : 0 }}
    >
      {/* Ambient warm glow behind the central idea cluster */}
      <div
        aria-hidden="true"
        className="absolute inset-0"
        style={{
          background:
            'radial-gradient(circle 48% at 51% 48%, rgba(249, 92, 75, 0.18), rgba(249, 92, 75, 0.04) 55%, transparent 80%)',
        }}
      />

      {/* Curved semantic connections + subtle concentric orbit rings */}
      <svg
        viewBox="0 0 100 100"
        preserveAspectRatio="none"
        className="absolute inset-0 h-full w-full"
        aria-hidden="true"
      >
        <defs>
          <linearGradient id="aif-idea-line" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stopColor="rgba(249, 92, 75, 0.78)" />
            <stop offset="50%" stopColor="rgba(255, 160, 148, 0.65)" />
            <stop offset="100%" stopColor="rgba(249, 92, 75, 0.35)" />
          </linearGradient>
        </defs>

        {/* Subtle memory rings centered on core hub */}
        <circle
          cx="51"
          cy="50"
          r="21"
          fill="none"
          stroke="rgba(249, 92, 75, 0.14)"
          strokeWidth="0.35"
          strokeDasharray="1.5 1.5"
        />
        <circle
          cx="51"
          cy="50"
          r="37"
          fill="none"
          stroke="rgba(248, 246, 245, 0.08)"
          strokeWidth="0.3"
        />

        {/* Smooth curved links connecting related concepts */}
        {IDEA_LINKS.map(([a, b], idx) => {
          const nA = IDEA_NODES[a];
          const nB = IDEA_NODES[b];
          const isHubLink = nA.primary || nB.primary;
          return (
            <path
              key={idx}
              d={curvedLinkPath(nA.x, nA.y, nB.x, nB.y)}
              fill="none"
              stroke={isHubLink ? 'url(#aif-idea-line)' : 'rgba(248, 246, 245, 0.24)'}
              strokeWidth={isHubLink ? 0.65 : 0.42}
              strokeLinecap="round"
            />
          );
        })}
      </svg>

      {/* Luminous concept nodes with crisp plain-English labels */}
      {IDEA_NODES.map((node) => (
        <div
          key={node.id}
          className="absolute -translate-x-1/2 -translate-y-1/2"
          style={{ left: `${node.x}%`, top: `${node.y}%` }}
        >
          <div className="relative flex flex-col items-center">
            {node.primary ? (
              <span className="relative flex h-4 w-4 items-center justify-center">
                <span className="absolute inset-0 rounded-full bg-accent/25 ring-4 ring-accent/15" />
                <span className="relative h-2.5 w-2.5 rounded-full bg-accent shadow-[0_0_14px_rgba(249,92,75,0.95)]" />
              </span>
            ) : (
              <span className="relative flex h-3 w-3 items-center justify-center">
                <span className="absolute inset-0 rounded-full bg-ink-primary/15 ring-2 ring-accent/20" />
                <span className="relative h-2 w-2 rounded-full bg-ink-primary shadow-[0_0_10px_rgba(248,246,245,0.65)]" />
              </span>
            )}
            <span
              className={cn(
                'mt-1.5 whitespace-nowrap rounded px-1.5 py-0.5 text-[11px] font-medium leading-none',
                node.primary
                  ? 'bg-surface-inset/85 text-ink-primary'
                  : 'bg-surface-inset/75 text-ink-secondary'
              )}
            >
              {node.label}
            </span>
          </div>
        </div>
      ))}
    </div>
  );
}

function Visualization({ profile }: { profile: TierProfile }) {
  const [view, setView] = useState<'visual' | 'note'>('visual');
  const cells = useMemo(
    () => Array.from({ length: MATRIX_CELL_COUNT }, (_, i) => i),
    []
  );

  return (
    <div
      data-testid="int16-int2-visualizer"
      className={cn(
        'relative flex aspect-[16/10] w-full flex-col overflow-hidden rounded-xl border bg-surface-inset p-3 transition-colors duration-500 sm:p-4',
        profile.isTrueVacuum ? 'border-accent/45' : 'border-border-subtle'
      )}
    >
      {/* Simple, jargon-free view switch (no corner micro-labels) */}
      <div className="z-20 mb-3 flex items-center justify-between border-b border-border-subtle/70 pb-2.5">
        <div className="flex gap-1 rounded-lg bg-white/[0.03] p-0.5">
          <button
            type="button"
            onClick={() => setView('visual')}
            aria-pressed={view === 'visual'}
            className={cn(
              'press-scale cursor-pointer rounded-md px-3 py-1 text-xs font-medium transition-colors',
              view === 'visual'
                ? 'bg-accent text-ink-on-accent font-semibold'
                : 'text-ink-muted hover:text-ink-primary'
            )}
          >
            Visual
          </button>
          <button
            type="button"
            onClick={() => setView('note')}
            aria-pressed={view === 'note'}
            className={cn(
              'press-scale cursor-pointer rounded-md px-3 py-1 text-xs font-medium transition-colors',
              view === 'note'
                ? 'bg-accent text-ink-on-accent font-semibold'
                : 'text-ink-muted hover:text-ink-primary'
            )}
          >
            Saved note
          </button>
        </div>
      </div>

      <div className="relative min-h-0 flex-1">
        {view === 'visual' ? (
          <div className="relative h-full w-full">
            {/* Deterministic clarity tile field */}
            <div
              className="relative grid h-full w-full gap-[3px] sm:gap-1"
              style={{
                gridTemplateColumns: `repeat(${MATRIX_COLS}, 1fr)`,
                gridTemplateRows: `repeat(${MATRIX_ROWS}, 1fr)`,
              }}
            >
              {cells.map((i) => {
                const { backgroundColor, opacity, transform } = computeTileStyle(
                  i,
                  profile.bits,
                  profile.isTrueVacuum
                );
                return (
                  <div
                    key={i}
                    className="rounded-[3px] transition-all duration-700 ease-out"
                    style={{ backgroundColor, opacity, transform }}
                  />
                );
              })}
            </div>

            {/* Subtle True Vacuum pinned indicator */}
            <div
              data-testid="true-vacuum-overlay"
              className="pointer-events-none absolute inset-0 flex items-center justify-center transition-opacity duration-500"
              style={{ opacity: profile.isTrueVacuum ? 1 : 0 }}
            >
              <div className="rounded-xl border border-accent/55 bg-surface-inset/90 px-4 py-2.5 text-center backdrop-blur-sm shadow-[0_0_32px_-8px_rgba(249,92,75,0.6)]">
                <div className="text-xs font-semibold text-accent">
                  Pinned forever · Never fades
                </div>
                <div className="mt-0.5 text-[11px] text-ink-secondary">
                  Still editable by your AI · Add --locked for read-only
                </div>
              </div>
            </div>

            {/* Upgraded 2-bit connected Idea Map */}
            <IdeaConstellation visible={profile.showIdeaMap} />
          </div>
        ) : (
          <div
            data-testid="saved-note-view"
            className="h-full w-full overflow-y-auto rounded-lg bg-canvas/60 p-4 transition-all duration-300"
          >
            <SavedNotePreview profile={profile} />
          </div>
        )}
      </div>
    </div>
  );
}

export function DecayTimeline() {
  const [selectedBits, setSelectedBits] = useState<number>(16);
  const [isTrueVacuum, setIsTrueVacuum] = useState<boolean>(true);
  const [playing, setPlaying] = useState<boolean>(false);

  const activePresetIndex = useMemo(() => {
    return MEMORY_PRESETS.findIndex(
      (p) => p.isTrueVacuum === isTrueVacuum && p.bits === selectedBits
    );
  }, [isTrueVacuum, selectedBits]);

  const profile = useMemo(
    () => computeTierProfile(selectedBits, isTrueVacuum),
    [selectedBits, isTrueVacuum]
  );

  useEffect(() => {
    if (!playing) return;
    const id = window.setInterval(() => {
      setIsTrueVacuum((prevTv) => {
        if (prevTv) {
          setSelectedBits(16);
          return false;
        }
        return false;
      });
      setSelectedBits((prevBits) => {
        if (isTrueVacuum) return 16;
        if (prevBits === 16) return 8;
        if (prevBits === 8) return 2;
        setIsTrueVacuum(true);
        return 16;
      });
    }, 2600);
    return () => window.clearInterval(id);
  }, [playing, isTrueVacuum]);

  const selectPreset = (presetIndex: number) => {
    const preset = MEMORY_PRESETS[presetIndex];
    setIsTrueVacuum(preset.isTrueVacuum);
    setSelectedBits(preset.bits);
    setPlaying(false);
  };

  const selectCustomBits = (bits: number) => {
    setIsTrueVacuum(false);
    setSelectedBits(bits);
    setPlaying(false);
  };

  return (
    <section
      id="physics"
      aria-labelledby="physics-heading"
      className="relative border-b border-border-subtle py-20 sm:py-28"
    >
      <div className="pointer-events-none absolute inset-0 bg-[radial-gradient(50%_50%_at_50%_50%,rgba(249,92,75,0.05),transparent_70%)]" />
      <div className="relative mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        <div className="max-w-2xl">
          <SmoothReveal>
            <SectionOverline>03. How memory shrinks</SectionOverline>
          </SmoothReveal>
          <BlurTextReveal
            as="h2"
            id="physics-heading"
            text="Old notes shrink on their own."
            className="mt-3 font-serif text-3xl font-medium leading-[1.18] tracking-[-0.02em] text-ink-primary sm:text-4xl"
          />
          <BlurTextReveal
            as="p"
            delay={0.18}
            text="Keep important rules sharp forever, let older chats fold down automatically, or pick your own custom detail level like 4-bit, 5-bit, or 6-bit."
            className="mt-4 text-base leading-relaxed text-ink-secondary"
          />
        </div>

        <SmoothReveal delay={0.12}>
          <div className="surface-elevated mt-12 overflow-hidden rounded-2xl p-5 sm:p-8">
            <div className="grid grid-cols-1 gap-8 lg:grid-cols-2 lg:gap-10">
              {/* Plain-English details */}
              <div className="order-2 flex flex-col lg:order-1">
                <div className="text-xs font-medium text-ink-muted">
                  {profile.subtitle}
                </div>
                <div className="mt-1.5 flex items-baseline gap-3">
                  <span
                    data-testid="active-stage-label"
                    className="font-serif text-3xl font-medium tracking-[-0.02em] text-accent sm:text-4xl"
                  >
                    {profile.label}
                  </span>
                </div>
                <h3 className="mt-2.5 text-lg font-semibold text-ink-primary">
                  {profile.title}
                </h3>
                <p className="mt-2 max-w-md text-sm leading-relaxed text-ink-muted">
                  {profile.desc}
                </p>

                {/* Detail kept meter */}
                <div className="mt-7">
                  <div className="flex items-center justify-between text-xs text-ink-muted">
                    <span>Detail kept</span>
                    <span className="tabular font-semibold text-ink-secondary">
                      {profile.retention}%
                    </span>
                  </div>
                  <div className="mt-2 h-2.5 overflow-hidden rounded-full bg-surface-inset">
                    <div
                      className="h-full rounded-full bg-gradient-to-r from-accent to-accent/60 transition-all duration-700 ease-out"
                      style={{ width: `${profile.retention}%` }}
                    />
                  </div>
                </div>

                {/* Space used & Project folder */}
                <div className="mt-6 grid grid-cols-2 gap-3">
                  <div className="rounded-lg border border-border-subtle bg-surface-inset p-4 transition-colors duration-200 hover:border-border-strong">
                    <div className="text-xs text-ink-muted">
                      Space used
                    </div>
                    <div className="tabular mt-1 text-lg font-semibold text-ink-primary">
                      {profile.spacePct}%
                    </div>
                  </div>
                  <div className="rounded-lg border border-border-subtle bg-surface-inset p-4 transition-colors duration-200 hover:border-border-strong">
                    <div className="text-xs text-ink-muted">
                      Saved folder
                    </div>
                    <div
                      data-testid="active-folder-path"
                      className="tabular mt-1 truncate text-lg font-semibold text-ink-primary"
                      title={`.aif/projects/<project>/${profile.folder}`}
                    >
                      {profile.folder}
                    </div>
                  </div>
                </div>
              </div>

              {/* Visual canvas */}
              <div className="order-1 lg:order-2">
                <Visualization profile={profile} />
              </div>
            </div>

            {/* Folder presets & custom precision slider */}
            <div className="mt-8 border-t border-border-subtle pt-6">
              <div className="flex items-center justify-between">
                <span className="text-xs font-medium text-ink-muted">
                  Default folders inside .aif/projects/&lt;name&gt;/
                </span>
                <button
                  type="button"
                  onClick={() => setPlaying((p) => !p)}
                  className="press-scale hover-lift inline-flex cursor-pointer items-center gap-2 rounded-full border border-border-strong bg-surface-inset px-4 py-2 text-xs font-medium text-ink-secondary transition-colors hover:border-accent/50 hover:text-ink-primary"
                >
                  {playing ? (
                    <>
                      <span className="flex gap-0.5" aria-hidden="true">
                        <span className="block h-3 w-1 bg-accent" />
                        <span className="block h-3 w-1 bg-accent" />
                      </span>
                      Pause
                    </>
                  ) : (
                    <>
                      <span
                        className="block h-0 w-0 border-y-4 border-l-[6px] border-y-transparent border-l-accent"
                        aria-hidden="true"
                      />
                      Auto-play
                    </>
                  )}
                </button>
              </div>

              <div className="relative mt-4 grid grid-cols-2 gap-2 sm:grid-cols-4 sm:gap-3">
                {MEMORY_PRESETS.map((preset, i) => {
                  const isActive = activePresetIndex === i;
                  return (
                    <button
                      key={preset.id}
                      type="button"
                      aria-pressed={isActive}
                      onClick={() => selectPreset(i)}
                      className={cn(
                        'group press-scale hover-lift cursor-pointer rounded-xl border p-3 text-left transition-all duration-300 sm:p-4',
                        isActive
                          ? 'border-accent/55 bg-accent/8'
                          : 'border-border-subtle bg-surface-inset hover:border-border-strong'
                      )}
                    >
                      <div className="flex items-center justify-between gap-1">
                        <span
                          className={cn(
                            'text-sm font-semibold',
                            isActive
                              ? 'text-accent'
                              : 'text-ink-primary group-hover:text-accent-hover'
                          )}
                        >
                          {preset.label}
                        </span>
                        <span className="text-xs text-ink-muted">
                          {preset.folder}
                        </span>
                      </div>
                      <div className="mt-1 text-xs text-ink-muted">
                        {preset.subtitle}
                      </div>
                    </button>
                  );
                })}
              </div>

              {/* Custom detail level selector (int2..int16, e.g. int4, int5, int6) */}
              <div className="mt-5 flex flex-col gap-3 rounded-xl border border-border-subtle bg-surface-inset/70 p-4 sm:flex-row sm:items-center sm:justify-between">
                <div className="min-w-0">
                  <label
                    htmlFor="custom-bit-slider"
                    className="block text-xs font-semibold text-ink-primary"
                  >
                    Custom detail level
                  </label>
                  <p className="mt-0.5 text-xs text-ink-muted">
                    Pick any level from 2-bit to 16-bit (like int4, int5, or int6)
                  </p>
                </div>

                <div className="flex flex-1 flex-col gap-2 sm:max-w-md">
                  <input
                    id="custom-bit-slider"
                    data-testid="custom-bit-slider"
                    type="range"
                    min={2}
                    max={16}
                    step={1}
                    value={selectedBits}
                    onChange={(e) => selectCustomBits(Number(e.target.value))}
                    aria-label="Custom detail level in bits"
                    className="h-1.5 w-full cursor-pointer appearance-none rounded-full bg-border-subtle accent-accent"
                  />
                  <div className="flex flex-wrap items-center justify-between gap-1">
                    {CUSTOM_BIT_MARKS.map((bits) => {
                      const active = !isTrueVacuum && selectedBits === bits;
                      return (
                        <button
                          key={bits}
                          type="button"
                          onClick={() => selectCustomBits(bits)}
                          aria-pressed={active}
                          className={cn(
                            'tabular cursor-pointer rounded-md px-2 py-0.5 text-[11px] font-medium transition-colors',
                            active
                              ? 'bg-accent text-ink-on-accent font-semibold'
                              : 'text-ink-muted hover:text-ink-primary'
                          )}
                        >
                          int{bits}
                        </button>
                      );
                    })}
                  </div>
                </div>
              </div>
            </div>
          </div>
        </SmoothReveal>
      </div>
    </section>
  );
}
