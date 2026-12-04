import { useEffect, useRef } from 'react';
import {
  decodeLogoMask,
  evaluateAsciiCell,
  evaluateStarTimeline,
} from '../utils/logoAscii';

const BG_STARS = Array.from({ length: 42 }, (_, i) => {
  const s1 = Math.sin(i * 127.1 + 311.7) * 43758.5453;
  const s2 = Math.sin(i * 269.5 + 183.3) * 43758.5453;
  const s3 = Math.sin(i * 419.2 + 71.9) * 43758.5453;
  return {
    nx: s1 - Math.floor(s1),
    ny: s2 - Math.floor(s2),
    bright: 0.22 + 0.45 * (s3 - Math.floor(s3)),
    phase: (s1 + s2) * 6.28,
  };
});

/**
 * Animated ASCII version of the official AIF exploding-star logo (#f95c4b red rays + #ffffff inner core):
 *   1. Starts as a small glowing red dot
 *   2. Sends out concentric red ripples
 *   3. Explodes outward into the exact 8-pointed AIF logo silhouette & colors
 *   4. Continues with living plasma shimmer, breathing core, and soft tip embers
 * Click or tap to replay the burst sequence.
 */
export function AsciiExplodingStar({ className }: { className?: string }) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const startTimeRef = useRef<number>(0);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d', { alpha: false });
    if (!ctx) return;

    const mask = decodeLogoMask();
    const prefersReducedMotion =
      typeof window !== 'undefined' &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches;

    let rafId = 0;
    let width = 0;
    let height = 0;
    let cols = 0;
    let rows = 0;
    let cellW = 7;
    let cellH = 11.5;

    const resize = () => {
      const rect = canvas.getBoundingClientRect();
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      width = Math.max(220, Math.floor(rect.width));
      height = Math.max(160, Math.floor(rect.height));
      canvas.width = Math.floor(width * dpr);
      canvas.height = Math.floor(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

      // High-density monospace grid so all 8 razor-sharp spikes and inner white star stay crisp on both phones & desktop
      const isCompact = width < 560;
      cellW = isCompact ? 4.8 : 6.8;
      cellH = isCompact ? 7.8 : 11.0;
      cols = Math.ceil(width / cellW);
      rows = Math.ceil(height / cellH);
      ctx.font = `600 ${Math.round(cellH * 0.88)}px "Urbanist", -apple-system, sans-serif`;
      ctx.textBaseline = 'top';
    };

    const drawFrame = (timeSec: number) => {
      ctx.fillStyle = '#090808';
      ctx.fillRect(0, 0, width, height);

      const cx = width * 0.5;
      const cy = height * 0.5;
      const starRadius = Math.min(width, height) * 0.455;
      const state = evaluateStarTimeline(timeSec);

      // Expose current animation phase as data attribute for observability/testing
      canvas.dataset.phase = state.phase;

      // Subtle red-warm ambient halo behind the star once ignited
      if (state.logoAlpha > 0.01 || state.dotIntensity > 0.01) {
        const glowStrength =
          state.phase === 'dot'
            ? 0.14
            : state.phase === 'ripples'
              ? 0.20 + state.dotHeat * 0.14
              : 0.22 + state.flashIntensity * 0.26;
        const glowR =
          state.phase === 'dot' || state.phase === 'ripples'
            ? starRadius * (0.45 + state.dotHeat * 0.35)
            : starRadius * 1.05;
        const grad = ctx.createRadialGradient(cx, cy, 0, cx, cy, glowR);
        grad.addColorStop(0, `rgba(249, 92, 75, ${glowStrength.toFixed(3)})`);
        grad.addColorStop(0.45, `rgba(249, 92, 75, ${(glowStrength * 0.32).toFixed(3)})`);
        grad.addColorStop(1, 'rgba(9, 8, 8, 0)');
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, width, height);
      }

      // Faint background starfield
      for (const s of BG_STARS) {
        const sx = s.nx * width;
        const sy = s.ny * height;
        const twinkle = 0.65 + 0.35 * Math.sin(timeSec * 0.85 + s.phase);
        ctx.fillStyle = `rgba(249, 232, 229, ${(s.bright * 0.34 * twinkle).toFixed(3)})`;
        ctx.fillText(s.bright > 0.55 ? '+' : '.', sx, sy);
      }

      // Render every ASCII grid cell through the exact image-to-ASCII exploding star engine
      for (let r = 0; r < rows; r++) {
        const py = r * cellH;
        const ny = (py + cellH * 0.5 - cy) / starRadius;

        for (let c = 0; c < cols; c++) {
          const px = c * cellW;
          const nx = (px + cellW * 0.5 - cx) / starRadius;

          // Quick bounding cull outside active ripple/spark zone
          if (Math.abs(nx) > 1.38 || Math.abs(ny) > 1.38) continue;

          const pixel = evaluateAsciiCell(mask, state, nx, ny, timeSec, c, r);
          if (!pixel) continue;

          ctx.fillStyle = pixel.color;
          ctx.fillText(pixel.char, px, py);
        }
      }
    };

    resize();
    const ro = new ResizeObserver(resize);
    ro.observe(canvas);

    if (prefersReducedMotion) {
      drawFrame(3.4);
    } else {
      startTimeRef.current = performance.now();
      const tick = (now: number) => {
        drawFrame((now - startTimeRef.current) / 1000);
        rafId = window.requestAnimationFrame(tick);
      };
      rafId = window.requestAnimationFrame(tick);
    }

    return () => {
      ro.disconnect();
      if (rafId) window.cancelAnimationFrame(rafId);
    };
  }, []);

  const handleReplay = () => {
    startTimeRef.current = performance.now();
  };

  return (
    <canvas
      ref={canvasRef}
      onClick={handleReplay}
      title="Click to replay star burst"
      data-testid="ascii-exploding-star"
      aria-hidden="true"
      className={className}
    />
  );
}
