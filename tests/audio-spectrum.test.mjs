import test from "node:test";
import assert from "node:assert/strict";
import { AUDIO_RATE, audioFft, lowPass, syntheticAudio } from "../web-manager/audio-spectrum.js";

test("FFT finds a bin-aligned synthetic audio tone at the expected level", () => {
  const binHz = 20 * AUDIO_RATE / 1024;
  const spectrum = audioFft(syntheticAudio(binHz));
  const peak = spectrum.reduce((a, b) => a.dbfs > b.dbfs ? a : b);
  assert.equal(peak.frequencyHz, binHz);
  assert.ok(Math.abs(peak.dbfs - 20 * Math.log10(0.7)) < 0.1);
});

test("low-pass attenuates a high tone more than a low tone", () => {
  const level = (hz, filtered) => {
    const raw = syntheticAudio(hz);
    const bins = audioFft(filtered ? lowPass(raw, 500) : raw);
    return bins[Math.round(hz * 1024 / AUDIO_RATE)].dbfs;
  };
  const lowHz = 10 * AUDIO_RATE / 1024, highHz = 80 * AUDIO_RATE / 1024;
  assert.ok(level(highHz, false) - level(highHz, true) > 15);
  assert.ok(level(lowHz, false) - level(lowHz, true) < 4);
});

test("FFT rejects non power-of-two and non-finite frames", () => {
  assert.throws(() => audioFft([1, 2, 3]));
  assert.throws(() => audioFft([1, NaN, 2, 3]));
  assert.throws(() => lowPass([0, 1], 0));
});
