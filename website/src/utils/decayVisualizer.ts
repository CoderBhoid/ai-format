export interface MemoryPreset {
  id: 'tv' | 'int16' | 'int8' | 'int2';
  label: string;
  subtitle: string;
  folder: string;
  bits: number;
  isTrueVacuum: boolean;
  retention: number;
  spacePct: number;
  title: string;
  desc: string;
}

export interface TierProfile {
  label: string;
  subtitle: string;
  folder: string;
  bits: number;
  isTrueVacuum: boolean;
  retention: number;
  spacePct: number;
  title: string;
  desc: string;
  showIdeaMap: boolean;
}

export const MEMORY_PRESETS: MemoryPreset[] = [
  {
    id: 'tv',
    label: 'True Vacuum',
    subtitle: 'Never fades',
    folder: 'tv/',
    bits: 16,
    isTrueVacuum: true,
    retention: 100,
    spacePct: 100,
    title: 'Kept forever, always sharp',
    desc: 'Important project rules stay at full detail forever while your AI can still update them. Add --locked anytime to make a folder or note strictly read-only.',
  },
  {
    id: 'int16',
    label: '16-bit',
    subtitle: 'Recent & active',
    folder: 'int16/',
    bits: 16,
    isTrueVacuum: false,
    retention: 100,
    spacePct: 100,
    title: 'Full detail for active work',
    desc: 'Fresh chats, decisions, and code context saved word for word so your AI picks up right where you left off.',
  },
  {
    id: 'int8',
    label: '8-bit',
    subtitle: 'Older notes',
    folder: 'int8/',
    bits: 8,
    isTrueVacuum: false,
    retention: 58,
    spacePct: 41,
    title: 'Trimmed to key points',
    desc: 'Filler words and side chatter drop away automatically while the real decisions and facts stay clear and easy to read.',
  },
  {
    id: 'int2',
    label: '2-bit',
    subtitle: 'Long-term ideas',
    folder: 'int2/',
    bits: 2,
    isTrueVacuum: false,
    retention: 12,
    spacePct: 6,
    title: 'Connected core ideas',
    desc: 'Old conversations distill into a tiny map of linked takeaways—almost zero space used, yet your AI still remembers the big picture.',
  },
];

export const CUSTOM_BIT_MARKS = [2, 4, 5, 6, 8, 12, 16] as const;

export const MATRIX_COLS = 16;
export const MATRIX_ROWS = 9;
export const MATRIX_CELL_COUNT = MATRIX_COLS * MATRIX_ROWS;

export interface IdeaNode {
  id: string;
  label: string;
  x: number;
  y: number;
  primary: boolean;
}

export const IDEA_NODES: IdeaNode[] = [
  { id: 'auth', label: 'Auth', x: 18, y: 27, primary: false },
  { id: 'rules', label: 'Rules', x: 47, y: 19, primary: true },
  { id: 'database', label: 'Database', x: 51, y: 50, primary: true },
  { id: 'privacy', label: 'Privacy', x: 82, y: 27, primary: false },
  { id: 'history', label: 'History', x: 23, y: 72, primary: false },
  { id: 'speed', label: 'Speed', x: 78, y: 70, primary: false },
  { id: 'tests', label: 'Tests', x: 50, y: 82, primary: false },
];

export const IDEA_LINKS: [number, number][] = [
  [0, 1],
  [0, 2],
  [1, 2],
  [1, 3],
  [2, 3],
  [2, 4],
  [2, 5],
  [2, 6],
  [4, 6],
  [5, 6],
];

/**
 * Computes a complete plain-English tier profile for any bit depth (2..16)
 * or True Vacuum, including custom user-chosen tiers like int4, int5, or int6.
 */
export function computeTierProfile(bits: number, isTrueVacuum = false): TierProfile {
  const clamped = Math.max(2, Math.min(16, Math.round(bits)));

  if (isTrueVacuum) {
    const tv = MEMORY_PRESETS[0];
    return {
      label: tv.label,
      subtitle: tv.subtitle,
      folder: tv.folder,
      bits: 16,
      isTrueVacuum: true,
      retention: tv.retention,
      spacePct: tv.spacePct,
      title: tv.title,
      desc: tv.desc,
      showIdeaMap: false,
    };
  }

  const preset = MEMORY_PRESETS.find((p) => !p.isTrueVacuum && p.bits === clamped);
  if (preset) {
    return {
      label: preset.label,
      subtitle: preset.subtitle,
      folder: preset.folder,
      bits: clamped,
      isTrueVacuum: false,
      retention: preset.retention,
      spacePct: preset.spacePct,
      title: preset.title,
      desc: preset.desc,
      showIdeaMap: clamped <= 3,
    };
  }

  // Smooth curve between 2-bit (12% detail, 6% size) and 16-bit (100% detail, 100% size)
  const ratio = (clamped - 2) / 14;
  const retention = Math.round(12 + ratio * 88);
  const spacePct = Math.round(6 + Math.pow(ratio, 1.35) * 94);

  const title =
    clamped <= 3
      ? 'Ultra-compact takeaways'
      : clamped <= 6
        ? 'Short summaries & key facts'
        : clamped <= 11
          ? 'Balanced detail & compact size'
          : 'Near-full conversation detail';

  const desc =
    clamped <= 6
      ? `Custom ${clamped}-bit folder (int${clamped}/). Keeps essential facts and decisions in short bullet-style notes while trimming extra wording.`
      : `Custom ${clamped}-bit folder (int${clamped}/). Preserves most wording and technical details while gently compressing older filler lines.`;

  return {
    label: `${clamped}-bit`,
    subtitle: 'Custom level',
    folder: `int${clamped}/`,
    bits: clamped,
    isTrueVacuum: false,
    retention,
    spacePct,
    title,
    desc,
    showIdeaMap: clamped <= 3,
  };
}

/**
 * Deterministic pseudo-random brightness per tile (stable across renders).
 */
export function cellBrightness(index: number): number {
  const x = Math.sin(index * 127.1 + 311.7) * 43758.5453;
  return x - Math.floor(x);
}

export interface TileVisual {
  backgroundColor: string;
  opacity: number;
  transform: string;
  scale: number;
  isCoral: boolean;
}

/**
 * Computes visual tile styling for cell `index` at any bit-depth `2..16` or True Vacuum:
 *   - True Vacuum: full clarity with warm coral emphasis (zero fade)
 *   - 16-bit: crisp full grid
 *   - 4-bit..15-bit: smoothly prunes lower-importance tiles as bit depth drops
 *   - 2-bit / 3-bit: dims tile field cleanly beneath the connected Idea Map
 */
export function computeTileStyle(
  index: number,
  bits: number,
  isTrueVacuum = false
): TileVisual {
  const v = cellBrightness(index);
  const clamped = Math.max(2, Math.min(16, Math.round(bits)));

  let isCoral = v > 0.88;
  let opacity = 1;
  let scale = 1;

  if (isTrueVacuum) {
    isCoral = v > 0.6;
    opacity = 0.44 + v * 0.56;
    scale = 1;
  } else if (clamped >= 16) {
    opacity = 0.18 + v * 0.74;
    scale = 1;
  } else if (clamped <= 3) {
    // Subdued constellation backdrop so the 2-bit Idea Map is crystal clear
    opacity = 0.035 + v * 0.03;
    scale = 0.36;
  } else {
    // Progressive pruning threshold from 15-bit (~0.08) down to 4-bit (~0.72)
    const ratio = (clamped - 2) / 14; // 0..1
    const pruneThreshold = 0.82 - ratio * 0.78;
    if (v < pruneThreshold) {
      opacity = 0.035;
      scale = 0.44;
    } else {
      const normalized = (v - pruneThreshold) / Math.max(0.08, 1 - pruneThreshold);
      opacity = 0.36 + normalized * 0.62;
      scale = 0.86 + normalized * 0.14;
    }
  }

  return {
    backgroundColor: isCoral ? 'rgba(249,92,75,1)' : 'rgba(241,239,236,1)',
    opacity,
    transform: `scale(${scale.toFixed(3)})`,
    scale,
    isCoral,
  };
}
