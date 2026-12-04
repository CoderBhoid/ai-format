import test from 'node:test';
import assert from 'node:assert/strict';
import {
  LOGO_GRID_SIZE,
  decodeLogoMask,
  evaluateAsciiCell,
  evaluateStarTimeline,
  sampleLogoMask,
} from './logoAscii';

test('decodeLogoMask decodes exact 96x96 AIF logo with red rays and white inner star', () => {
  const mask = decodeLogoMask();
  assert.equal(mask.length, LOGO_GRID_SIZE * LOGO_GRID_SIZE);

  let redCells = 0;
  let whiteCells = 0;
  for (let i = 0; i < mask.length; i++) {
    if (mask[i] >= 1 && mask[i] <= 5) redCells++;
    else if (mask[i] >= 6 && mask[i] <= 9) whiteCells++;
  }

  // Must preserve the exact white center + 8 red spikes
  assert.ok(redCells > 1200, `expected >1200 red cells, got ${redCells}`);
  assert.ok(whiteCells > 150, `expected >150 white core cells, got ${whiteCells}`);

  // Dead center is pure white core (>= 6)
  assert.ok(sampleLogoMask(mask, 0, 0) >= 6);

  // Cardinal spikes (N, S, E, W) reach near the edges in red (1..5)
  assert.ok(sampleLogoMask(mask, 0, -0.85) >= 1 && sampleLogoMask(mask, 0, -0.85) <= 5);
  assert.ok(sampleLogoMask(mask, 0, 0.85) >= 1 && sampleLogoMask(mask, 0, 0.85) <= 5);
  assert.ok(sampleLogoMask(mask, 0.85, 0) >= 1 && sampleLogoMask(mask, 0.85, 0) <= 5);
  assert.ok(sampleLogoMask(mask, -0.85, 0) >= 1 && sampleLogoMask(mask, -0.85, 0) <= 5);

  // Far corners are transparent (0)
  assert.equal(sampleLogoMask(mask, 0.92, 0.92), 0);
  assert.equal(sampleLogoMask(mask, -0.92, -0.92), 0);
});

test('evaluateStarTimeline progresses cleanly through dot -> ripples -> explode -> alive', () => {
  const mask = decodeLogoMask();

  // Phase 1: Small red dot
  const p1 = evaluateStarTimeline(0.2);
  assert.equal(p1.phase, 'dot');
  assert.equal(p1.ripples.length, 0);
  assert.equal(p1.logoScale, 0);
  const centerDot = evaluateAsciiCell(mask, p1, 0, 0, 0.2, 20, 12);
  assert.ok(centerDot !== null && !centerDot.isWhite);
  assert.equal(evaluateAsciiCell(mask, p1, 0.75, 0, 0.2, 40, 12), null);

  // Phase 2: Ripples radiating outward
  const p2 = evaluateStarTimeline(1.0);
  assert.equal(p2.phase, 'ripples');
  assert.ok(p2.ripples.length >= 2, 'expected active concentric ripples');
  assert.equal(p2.logoScale, 0);

  // Phase 3: Outward explosion
  const p3 = evaluateStarTimeline(1.9);
  assert.equal(p3.phase, 'explode');
  assert.ok(p3.logoScale > 0.3);
  assert.ok(p3.ripples.length >= 1);

  // Phase 4: Settled & continuing alive animation with white core + red spikes
  const p4a = evaluateStarTimeline(3.5);
  const p4b = evaluateStarTimeline(4.3);
  assert.equal(p4a.phase, 'alive');
  assert.ok(Math.abs(p4a.logoScale - 1.0) < 0.03);

  const coreCell = evaluateAsciiCell(mask, p4a, 0, 0, 3.5, 20, 12);
  const spikeCell = evaluateAsciiCell(mask, p4a, 0.65, 0, 3.5, 35, 12);
  assert.ok(coreCell !== null && coreCell.isWhite, 'center must be white in alive state');
  assert.ok(spikeCell !== null && !spikeCell.isWhite, 'outer spike must be red in alive state');
  assert.notEqual(p4a.logoScale, p4b.logoScale, 'star should breathe continuously');
});
