import test from "node:test";
import assert from "node:assert/strict";
import { clampCenter, detectPeaks, findPeakIndex, makeSyntheticSweep, sweepCsv, updatePeakHold, waterfallColor, SWEEP_BINS } from "../web-manager/spectrum.js";

test("synthetic sweep covers the selected span with bounded relative levels", () => {
  const samples = makeSyntheticSweep(145_500_000, 500_000, 0);
  assert.equal(samples.length, SWEEP_BINS);
  assert.equal(samples[0].frequencyHz, 145_250_000);
  assert.equal(samples.at(-1).frequencyHz, 145_750_000);
  assert.ok(samples.every((s) => s.level >= 0 && s.level <= 100));
  assert.ok(detectPeaks(samples).some((s) => Math.abs(s.frequencyHz - 145_500_000) <= 5_000));
  assert.deepEqual(samples, makeSyntheticSweep(145_500_000, 500_000, 0));
});

test("peak seek wraps and peak hold resets on a different frequency grid", () => {
  const samples = [{frequencyHz: 1, level: 0}, {frequencyHz: 2, level: 40}, {frequencyHz: 3, level: 0}, {frequencyHz: 4, level: 60}, {frequencyHz: 5, level: 0}];
  assert.equal(findPeakIndex(samples, 1, 1), 3);
  assert.equal(findPeakIndex(samples, 3, 1), 1);
  assert.equal(findPeakIndex(samples, 1, -1), 3);
  assert.equal(findPeakIndex([{frequencyHz: 1, level: 0}], 0, 1), null);
  const held = updatePeakHold(samples, samples.map((s) => ({...s, level: 2})));
  assert.equal(held[3].level, 60);
  assert.equal(updatePeakHold(held, samples.map((s) => ({frequencyHz: s.frequencyHz + 10, level: 2})))[3].level, 2);
});

test("bounds and CSV preserve synthetic data provenance", () => {
  assert.equal(clampCenter(500_000, 100_000), 550_000);
  assert.throws(() => makeSyntheticSweep(500_000, 100_000));
  assert.throws(() => makeSyntheticSweep(145_500_000, 3));
  const csv = sweepCsv([{ frequencyHz: 145_500_000, level: 89 }], 4);
  assert.equal(csv, "source,sweep,frequency_hz,relative_level_0_to_100\r\nsynthetic,4,145500000,89\r\n");
});

test("waterfall relative-level palette has bounded, distinguishable endpoints", () => {
  assert.equal(waterfallColor(0), "rgb(4,25,87)");
  assert.equal(waterfallColor(100), "rgb(244,200,77)");
  assert.throws(() => waterfallColor(-1), RangeError);
  assert.throws(() => waterfallColor(NaN), RangeError);
});
