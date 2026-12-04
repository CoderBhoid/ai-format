/**
 * Pixel-exact 96x96 image-to-ASCII bitmap decoded directly from the official AIF logo
 * (website/public/icon.png: #f95c4b coral-red 8-pointed exploding star + #ffffff inner 4-point star)
 * plus a pure 4-phase supernova animation evaluator:
 *   Phase 1 (0.00s - 0.55s): Red small dot
 *   Phase 2 (0.55s - 1.55s): Concentric red shockwave ripples
 *   Phase 3 (1.55s - 2.65s): Outward explosion into the exact AIF star logo
 *   Phase 4 (2.65s+):        Continuing plasma shimmer, breathing core, and soft tip embers
 */

export const LOGO_GRID_SIZE = 96;

// Unambiguous RLE encoding of the 96x96 area-averaged AIF logo (icon.png)
// '.' = transparent, 'a'..'e' = red star (#f95c4b) coverage 1..5, 'w'..'z' = white inner core (#ffffff) 6..9
const LOGO_RLE =
  '431.ab94.2b94.2c94.cd94.2d94.de94.2eb92.b2eb92.b2ec92.c2ec92.d2ed92.d3e92.4ea90.b4eb90.b4ec90.c4ec90.c4ed90.d4ed90.d5e90.6eb88.b6eb88.b6ec70.c17.c6ec17.c53.db15.c6ed15.bdb53.bec14.d6ed14.ceb55.ceda12.8e13.dec57.d2eb10.a8eb10.b2ed58.a3ec9.b8eb9.c3eb59.b3edb7.c8ec7.ad3ec61.c4eb6.c8ed6.b4ed63.d4ec5.d8ed5.c4ed64.b5edb3.d9e3.ad2ex2eb65.b6ec2.10eb.b2exz2ec67.c6edb10ebc2eyzxed69.d20e2zy2ea69.b3ex14ey3z2eb71.c3eyx11ey3zxec73.d2exzy8ex4zyed74.b3ey2z6ey5z2eba66.ab2c2d6e3zx2ex6z6ed2c2b54.2b2cd14e3z2y6zy12e2dc2b41.2b2c2d20ey9zy20ed2c2b28.2bc2d28ey8z27e2dc2b15.ab2c2d34ey7zx33e2d2cba8.2bc2d34ex7zy35e2dc2b14.2b2cd28e8zy29ed2c2b26.ab2c2d20ey9zy21e2d2cba39.2b2c2d12ex6z2y3z15ed2c2b53.2bc2d6e6zx2ey3z7e2d2cba65.2b2ey4zy6e2zy3ecb73.cey4zy8eyzx2ed73.b2e4z11exy3ec71.b2e3zy14ex3eb70.dey2zx19ed69.cexzy2edb10ecd6ed67.b2ezx2ec2.10eb.c6ec65.a2ex3eb3.d9e3.bd5eb64.d4eda4.d8ed5.d4ed63.c4ec6.c8ed6.c4ec61.b3edb7.c8ec7.bd3eb60.d2ed9.b8ec9.c3eb58.d2ec10.b8eb10.b2ed57.cedb12.8ea11.adec55.bec14.d7e14.ceb54.db15.d6ed15.bda52.ca16.c6ec17.c70.b6ec88.b6eb89.6eb89.6e90.d4ed90.c4ed90.c4ec90.b4ec90.b4eb91.4ea91.d3e92.d2ed92.c2ec92.b2ec92.b2eb93.2eb93.de94.2d94.cd94.2c94.bc94.2b431.';

const CHAR_TO_LEVEL: Record<string, number> = {
  '.': 0,
  a: 1,
  b: 2,
  c: 3,
  d: 4,
  e: 5,
  w: 6,
  x: 7,
  y: 8,
  z: 9,
};

const RED_GLYPHS = ' .,:;+=*#%@';
const WHITE_GLYPHS = ' .:+*#%@WM';
const RIPPLE_GLYPHS = ' .,:;-+=*';

export type StarPhase = 'dot' | 'ripples' | 'explode' | 'alive';

export interface RippleRing {
  radius: number;
  width: number;
  strength: number;
  isHot: boolean;
}

export interface StarTimelineState {
  phase: StarPhase;
  dotRadius: number;
  dotIntensity: number;
  dotHeat: number; // 0 = pure red, 1 = white-hot pre-detonation
  ripples: RippleRing[];
  logoScale: number;
  logoRevealRadius: number;
  logoAlpha: number;
  flashIntensity: number;
  burstSparkProgress: number; // 0..1 during explosion sparks
}

export interface AsciiPixel {
  char: string;
  color: string;
  isWhite: boolean;
}

let cachedMask: Uint8Array | null = null;

/**
 * Decodes the RLE-compressed 96x96 logo mask into a flat Uint8Array(9216).
 */
export function decodeLogoMask(): Uint8Array {
  if (cachedMask) return cachedMask;
  const out = new Uint8Array(LOGO_GRID_SIZE * LOGO_GRID_SIZE);
  let writeIdx = 0;
  let numStr = '';

  for (let i = 0; i < LOGO_RLE.length; i++) {
    const ch = LOGO_RLE[i];
    if (ch >= '0' && ch <= '9') {
      numStr += ch;
    } else {
      const count = numStr.length > 0 ? parseInt(numStr, 10) : 1;
      numStr = '';
      const lvl = CHAR_TO_LEVEL[ch] ?? 0;
      for (let k = 0; k < count && writeIdx < out.length; k++) {
        out[writeIdx++] = lvl;
      }
    }
  }

  cachedMask = out;
  return out;
}

/**
 * Samples the exact 96x96 logo mask at normalized coordinates nx, ny in [-1, 1].
 * Returns 0 (outside), 1..5 (red star rays), or 6..9 (pure white inner star).
 */
export function sampleLogoMask(mask: Uint8Array, nx: number, ny: number): number {
  if (nx < -1 || nx > 1 || ny < -1 || ny > 1) return 0;
  const gx = Math.min(LOGO_GRID_SIZE - 1, Math.max(0, Math.floor((nx + 1) * 0.5 * LOGO_GRID_SIZE)));
  const gy = Math.min(LOGO_GRID_SIZE - 1, Math.max(0, Math.floor((ny + 1) * 0.5 * LOGO_GRID_SIZE)));
  return mask[gy * LOGO_GRID_SIZE + gx];
}

function clamp01(v: number): number {
  return v < 0 ? 0 : v > 1 ? 1 : v;
}

function easeOutExpo(x: number): number {
  return x >= 1 ? 1 : 1 - Math.pow(2, -9 * x);
}

function easeOutBack(x: number): number {
  const c1 = 1.45;
  const c3 = c1 + 1;
  return 1 + c3 * Math.pow(x - 1, 3) + c1 * Math.pow(x - 1, 2);
}

/**
 * Computes the exact animation state at `timeSec` across all 4 phases:
 *   0.00 - 0.55s: Small glowing red dot
 *   0.55 - 1.55s: Expanding concentric red ripples + heating center dot
 *   1.55 - 2.65s: Outward supernova burst taking exact AIF logo form
 *   2.65s+:       Continuous breathing starlight, plasma waves, and subtle periodic ember ripples
 */
export function evaluateStarTimeline(timeSec: number): StarTimelineState {
  const t = Math.max(0, timeSec);
  const ripples: RippleRing[] = [];

  // Phase 1: Small pulsing red dot (0.00s - 0.55s)
  if (t < 0.55) {
    const p = t / 0.55;
    const pulse = 1 + 0.16 * Math.sin(p * Math.PI * 2.5);
    return {
      phase: 'dot',
      dotRadius: (0.048 + 0.022 * p) * pulse,
      dotIntensity: 0.72 + 0.28 * p,
      dotHeat: 0,
      ripples,
      logoScale: 0,
      logoRevealRadius: 0,
      logoAlpha: 0,
      flashIntensity: 0,
      burstSparkProgress: 0,
    };
  }

  // Phase 2: Concentric red ripples radiating from the red dot (0.55s - 1.55s)
  if (t < 1.55) {
    const local = t - 0.55; // 0 .. 1.0s
    const p = local / 1.0;

    // 3 crisp staggered concentric red ripples
    const starts = [0.0, 0.28, 0.56];
    for (const st of starts) {
      const rp = (local - st) / 0.72;
      if (rp > 0 && rp < 1.05) {
        const clamped = clamp01(rp);
        ripples.push({
          radius: 0.06 + easeOutExpo(clamped) * 0.92,
          width: 0.048 + clamped * 0.032,
          strength: (1 - clamped) * 0.92,
          isHot: false,
        });
      }
    }

    // Center dot compresses slightly then heats up right before detonation
    const heat = clamp01((p - 0.58) / 0.42);
    const radius = 0.068 + 0.03 * Math.sin(local * 14) * (1 - heat * 0.5) + heat * 0.04;

    return {
      phase: 'ripples',
      dotRadius: radius,
      dotIntensity: 0.92 + 0.08 * heat,
      dotHeat: heat * 0.85,
      ripples,
      logoScale: 0,
      logoRevealRadius: 0,
      logoAlpha: 0,
      flashIntensity: heat * 0.25,
      burstSparkProgress: 0,
    };
  }

  // Phase 3: Outward supernova explosion into exact AIF star form (1.55s - 2.65s)
  if (t < 2.65) {
    const local = t - 1.55; // 0 .. 1.1s
    const p = local / 1.1;

    // Primary explosion shockwave ring racing outward ahead of the star spikes
    const waveP = clamp01(local / 0.85);
    if (waveP < 1) {
      ripples.push({
        radius: 0.08 + easeOutExpo(waveP) * 1.24,
        width: 0.085 * (1 - waveP * 0.45),
        strength: (1 - waveP) * 1.0,
        isHot: waveP < 0.35,
      });
    }

    // Secondary echo ripple trailing slightly behind
    const echoP = clamp01((local - 0.16) / 0.92);
    if (echoP > 0 && echoP < 1) {
      ripples.push({
        radius: 0.06 + easeOutExpo(echoP) * 1.08,
        width: 0.052,
        strength: (1 - echoP) * 0.62,
        isHot: false,
      });
    }

    // Star bursts outward with spring overshoot (0.08 -> 1.06 -> 1.00)
    const scaleCurve = 0.08 + 0.92 * easeOutBack(clamp01(p * 1.05));
    const revealRadius = 0.08 + easeOutExpo(clamp01(p * 1.18)) * 1.25;
    const flash = Math.exp(-local * 5.2);

    return {
      phase: 'explode',
      dotRadius: 0.12 * Math.exp(-local * 4.0),
      dotIntensity: Math.exp(-local * 4.2),
      dotHeat: 1,
      ripples,
      logoScale: scaleCurve,
      logoRevealRadius: revealRadius,
      logoAlpha: clamp01(p * 2.4),
      flashIntensity: flash,
      burstSparkProgress: p,
    };
  }

  // Phase 4: Continuing living exploding-star animation (2.65s+)
  const aliveT = t - 2.65;
  const breath = 1.0 + 0.014 * Math.sin(aliveT * 1.65);

  // Subtle repeating energy pulse ripple every 3.6 seconds radiating quietly from the star
  const cycle = (aliveT % 3.6) / 3.6;
  if (cycle < 0.65) {
    const rp = cycle / 0.65;
    ripples.push({
      radius: 0.22 + easeOutExpo(rp) * 0.96,
      width: 0.045,
      strength: Math.sin(rp * Math.PI) * 0.36,
      isHot: false,
    });
  }

  return {
    phase: 'alive',
    dotRadius: 0,
    dotIntensity: 0,
    dotHeat: 0,
    ripples,
    logoScale: breath,
    logoRevealRadius: 1.5,
    logoAlpha: 1,
    flashIntensity: 0,
    burstSparkProgress: 0,
  };
}

/**
 * Maps a red intensity (0..1) into the official AIF coral-red (#f95c4b) spectrum.
 */
function redColorFor(v: number): string {
  if (v > 0.88) return '#ff8173';
  if (v > 0.68) return '#f95c4b'; // Exact AIF logo red rgb(249, 92, 75)
  if (v > 0.48) return '#e54737';
  if (v > 0.30) return '#b52e22';
  return '#6e1912';
}

/**
 * Maps a white core intensity (0..1) into pure white (#ffffff) with subtle warm halo border.
 */
function whiteColorFor(v: number): string {
  if (v > 0.62) return '#ffffff'; // Exact AIF logo pure white rgb(255, 255, 255)
  if (v > 0.38) return '#ffefed';
  return '#ffcbc4';
}

/**
 * Evaluates a single ASCII cell at normalized logo-space coordinates (nx, ny) for time `timeSec`.
 * Returns null when the cell should remain empty obsidian background.
 */
export function evaluateAsciiCell(
  mask: Uint8Array,
  state: StarTimelineState,
  nx: number,
  ny: number,
  timeSec: number,
  col: number,
  row: number
): AsciiPixel | null {
  const dist = Math.hypot(nx, ny);
  const angle = Math.atan2(ny, nx);

  // 1. Evaluate the exact AIF logo pixels when exploding or alive
  if (state.logoScale > 0.02 && dist <= state.logoRevealRadius) {
    const sx = nx / state.logoScale;
    const sy = ny / state.logoScale;
    const lvl = sampleLogoMask(mask, sx, sy);

    if (lvl > 0) {
      // Smooth continuous outward energy pulse along the 8 star rays
      const rayPulse =
        0.5 + 0.5 * Math.sin(dist * 9.5 - timeSec * 3.1 + Math.cos(angle * 4) * 0.7);
      const microShimmer =
        0.5 + 0.5 * Math.sin(col * 0.65 - row * 0.45 + timeSec * 2.4);

      // Edge-fade right at the expanding explosion frontier
      const edgeGate = clamp01((state.logoRevealRadius - dist) / 0.14);
      const alpha = state.logoAlpha * edgeGate;

      if (lvl >= 6) {
        // Pure white asymmetric inner 4-pointed star core (#ffffff)
        const base = (lvl - 5) / 4; // 0.25 .. 1.0
        const energy = clamp01(base * 0.8 + rayPulse * 0.14 + microShimmer * 0.08 + state.flashIntensity * 0.3);
        const gIdx = Math.min(
          WHITE_GLYPHS.length - 1,
          Math.max(1, Math.floor((0.42 + energy * 0.58) * (WHITE_GLYPHS.length - 1)))
        );
        return {
          char: WHITE_GLYPHS[gIdx],
          color: whiteColorFor(energy * alpha),
          isWhite: true,
        };
      } else {
        // Official AIF red 8-pointed star body (#f95c4b)
        const base = lvl / 5; // 0.2 .. 1.0
        const tipGlow = dist > 0.68 ? 0.12 * rayPulse : 0;
        const flashBoost = state.flashIntensity * Math.exp(-dist * 2.2) * 0.65;
        const energy = clamp01(base * 0.74 + rayPulse * 0.2 + microShimmer * 0.08 + tipGlow + flashBoost);
        const gIdx = Math.min(
          RED_GLYPHS.length - 1,
          Math.max(1, Math.floor((0.22 + energy * 0.78) * (RED_GLYPHS.length - 1)))
        );

        // Brief white-hot flash near center right at explosion ignition
        if (flashBoost > 0.42) {
          return {
            char: WHITE_GLYPHS[Math.min(WHITE_GLYPHS.length - 1, gIdx + 1)],
            color: '#fff2f0',
            isWhite: true,
          };
        }

        return {
          char: RED_GLYPHS[gIdx],
          color: redColorFor(energy * alpha),
          isWhite: false,
        };
      }
    }
  }

  // 2. Center singularity red dot (Phase 1 & Phase 2, fading out in Phase 3)
  if (state.dotRadius > 0.005 && dist < state.dotRadius * 2.1) {
    const core = Math.exp(-Math.pow(dist / state.dotRadius, 2) * 1.45) * state.dotIntensity;
    if (core > 0.16) {
      const hotCore = state.dotHeat > 0.4 && dist < state.dotRadius * 0.72;
      const gIdx = Math.min(
        RED_GLYPHS.length - 1,
        Math.max(1, Math.floor(core * (RED_GLYPHS.length - 1)))
      );
      return {
        char: hotCore ? '@' : RED_GLYPHS[gIdx],
        color: hotCore ? '#fff0ee' : redColorFor(Math.min(1, core + 0.18)),
        isWhite: hotCore,
      };
    }
  }

  // 3. Expanding concentric red ripples (Phase 2, Phase 3 shockwave, & subtle Phase 4 pulse)
  let rippleEnergy = 0;
  let rippleHot = false;
  for (const r of state.ripples) {
    const band = Math.exp(-Math.pow((dist - r.radius) / r.width, 2));
    const val = band * r.strength;
    if (val > rippleEnergy) {
      rippleEnergy = val;
      rippleHot = r.isHot && val > 0.55;
    }
  }

  if (rippleEnergy > 0.14) {
    // Subtle radial modulation so ripples shimmer organically like ASCII shockwaves
    const shimmer = 0.78 + 0.22 * Math.sin(angle * 8 + timeSec * 4.5);
    const v = clamp01(rippleEnergy * shimmer);
    if (v > 0.14) {
      const gIdx = Math.min(
        RIPPLE_GLYPHS.length - 1,
        Math.max(1, Math.floor(v * (RIPPLE_GLYPHS.length - 1)))
      );
      return {
        char: RIPPLE_GLYPHS[gIdx],
        color: rippleHot ? '#ffd6d0' : redColorFor(v * 0.92),
        isWhite: rippleHot,
      };
    }
  }

  // 4. Outward spark trails flying along the 8 star spike angles during explosion & subtle alive embers
  if (state.phase === 'explode' || state.phase === 'alive') {
    // 8 exact spike directions: 0°, 45°, 90°, 135°, 180°, -135°, -90°, -45°
    const sector = Math.round(angle / (Math.PI / 4)) * (Math.PI / 4);
    const angDiff = Math.abs(angle - sector);
    const isCardinal = Math.round(Math.abs(sector) / (Math.PI / 4)) % 2 === 0;
    const tipDist = isCardinal ? 0.96 : 0.62;

    if (angDiff < 0.055 && dist > tipDist * 0.88 && dist < tipDist + 0.26) {
      const travel =
        state.phase === 'explode'
          ? state.burstSparkProgress
          : ((timeSec * 0.45 + (isCardinal ? 0 : 0.5)) % 1);
      const sparkPos = tipDist * 0.92 + travel * 0.24;
      const sparkBand = Math.exp(-Math.pow((dist - sparkPos) / 0.045, 2));
      const fade = state.phase === 'explode' ? 1 - travel * 0.7 : Math.sin(travel * Math.PI) * 0.55;
      const sv = sparkBand * fade;
      if (sv > 0.22) {
        return {
          char: sv > 0.52 ? '*' : sv > 0.35 ? '+' : '.',
          color: redColorFor(sv * 0.9),
          isWhite: false,
        };
      }
    }
  }

  return null;
}
