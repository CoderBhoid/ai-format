import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CUSTOM_BIT_MARKS,
  IDEA_LINKS,
  IDEA_NODES,
  MATRIX_CELL_COUNT,
  MEMORY_PRESETS,
  cellBrightness,
  computeTierProfile,
  computeTileStyle,
} from './decayVisualizer';

test('MEMORY_PRESETS defines the 4 default project folders in plain English', () => {
  assert.equal(MEMORY_PRESETS.length, 4);
  assert.deepEqual(
    MEMORY_PRESETS.map((p) => p.folder),
    ['tv/', 'int16/', 'int8/', 'int2/']
  );
  assert.deepEqual(
    MEMORY_PRESETS.map((p) => p.retention),
    [100, 100, 58, 12]
  );
  assert.deepEqual(
    MEMORY_PRESETS.map((p) => p.spacePct),
    [100, 100, 41, 6]
  );
});

test('computeTierProfile supports custom bit levels like int4, int5, int6', () => {
  const tv = computeTierProfile(16, true);
  assert.equal(tv.folder, 'tv/');
  assert.equal(tv.retention, 100);
  assert.equal(tv.showIdeaMap, false);

  const int6 = computeTierProfile(6, false);
  assert.equal(int6.folder, 'int6/');
  assert.equal(int6.label, '6-bit');
  assert.ok(int6.retention > 30 && int6.retention < 58);

  const int5 = computeTierProfile(5, false);
  assert.equal(int5.folder, 'int5/');
  assert.ok(int5.retention < int6.retention);

  const int4 = computeTierProfile(4, false);
  assert.equal(int4.folder, 'int4/');
  assert.ok(int4.retention < int5.retention && int4.retention > 12);

  const int2 = computeTierProfile(2, false);
  assert.equal(int2.folder, 'int2/');
  assert.equal(int2.retention, 12);
  assert.equal(int2.showIdeaMap, true);
  assert.ok(CUSTOM_BIT_MARKS.includes(4));
  assert.ok(CUSTOM_BIT_MARKS.includes(5));
  assert.ok(CUSTOM_BIT_MARKS.includes(6));
});

test('computeTileStyle scales tile visibility smoothly across True Vacuum, 16-bit, custom int4/int8, and 2-bit', () => {
  assert.equal(MATRIX_CELL_COUNT, 144);
  assert.equal(IDEA_NODES.length, 7);
  assert.equal(IDEA_LINKS.length, 10);
  assert.equal(cellBrightness(42), cellBrightness(42));

  let tvCoral = 0;
  let int16Coral = 0;
  let int8Visible = 0;
  let int4Visible = 0;

  for (let i = 0; i < MATRIX_CELL_COUNT; i++) {
    const sTv = computeTileStyle(i, 16, true);
    const s16 = computeTileStyle(i, 16, false);
    const s8 = computeTileStyle(i, 8, false);
    const s4 = computeTileStyle(i, 4, false);
    const s2 = computeTileStyle(i, 2, false);

    assert.equal(sTv.scale, 1);
    assert.equal(s16.scale, 1);
    if (sTv.isCoral) tvCoral++;
    if (s16.isCoral) int16Coral++;
    if (s8.opacity > 0.1) int8Visible++;
    if (s4.opacity > 0.1) int4Visible++;
    assert.ok(s2.opacity < 0.1);
  }

  assert.ok(tvCoral > int16Coral);
  assert.ok(int8Visible > int4Visible);
  assert.ok(int4Visible > 0 && int8Visible < MATRIX_CELL_COUNT);
});
