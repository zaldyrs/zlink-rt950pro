// Synthetic-only receiver model. Values are arbitrary relative levels, never
// hardware readings or calibrated dBm. No hardware or network APIs are used.
export const MIN_HZ = 500_000;
export const MAX_HZ = 1_300_000_000;
export const SWEEP_BINS = 101;
export const SPANS_HZ = Object.freeze([100_000, 250_000, 500_000, 1_000_000, 2_000_000]);
export const STEPS_HZ = Object.freeze([1_000, 5_000, 6_250, 10_000, 12_500, 25_000]);

// Both visualizations use the same relative, uncalibrated colors.
export function waterfallColor(level) {
  if (!Number.isFinite(level) || level < 0 || level > 100) throw new RangeError("Invalid relative level");
  const intensity = level / 100;
  const red = Math.round(4 + 240 * Math.max(0, (intensity - 0.55) / 0.45));
  const green = Math.round(25 + 175 * intensity);
  const blue = Math.round(32 + 100 * (1 - Math.abs(intensity - 0.45)));
  return `rgb(${red},${green},${blue})`;
}
export const RECEIVER_MODES = Object.freeze(["FM", "WFM", "AM", "USB", "LSB", "CW"]);
export const PRESETS = Object.freeze({
  HF: { label: "HF / shortwave", centerHz: 7_100_000, mode: "LSB" },
  BROADCAST: { label: "FM broadcast", centerHz: 101_700_000, mode: "WFM" },
  AIR: { label: "Air band", centerHz: 121_500_000, mode: "AM" },
  VHF: { label: "VHF", centerHz: 145_500_000, mode: "FM" },
  UHF: { label: "UHF", centerHz: 433_500_000, mode: "FM" }
});

// Fixed imaginary signals make results reproducible when a user retunes.
const SIGNALS = [
  [7_065_000, 65, 6_000], [7_112_000, 86, 4_000], [7_192_000, 49, 8_000],
  [101_550_000, 55, 42_000], [101_700_000, 83, 32_000], [101_845_000, 63, 36_000],
  [121_440_000, 58, 8_000], [121_510_000, 78, 7_000], [121_625_000, 52, 8_000],
  [145_425_000, 57, 8_000], [145_500_000, 84, 7_000], [145_625_000, 67, 10_000],
  [433_400_000, 62, 9_000], [433_500_000, 88, 7_000], [433_625_000, 51, 9_000]
];

export function clampCenter(centerHz, spanHz) {
  if (!Number.isSafeInteger(centerHz) || !SPANS_HZ.includes(spanHz)) throw new RangeError("Invalid center or span");
  return Math.min(MAX_HZ - spanHz / 2, Math.max(MIN_HZ + spanHz / 2, centerHz));
}

export function makeSyntheticSweep(centerHz, spanHz, sequence = 0) {
  if (clampCenter(centerHz, spanHz) !== centerHz || !Number.isSafeInteger(sequence) || sequence < 0) {
    throw new RangeError("Sweep outside simulator range");
  }
  const start = centerHz - spanHz / 2;
  return Array.from({ length: SWEEP_BINS }, (_, index) => {
    const frequencyHz = Math.round(start + index * spanHz / (SWEEP_BINS - 1));
    const noise = 9 + 3 * Math.sin(frequencyHz / 20_000 + sequence * 0.3) + 2 * Math.cos(frequencyHz / 7_200 - sequence * 0.21);
    const signal = SIGNALS.reduce((max, [freq, strength, width]) => {
      const x = (frequencyHz - freq) / width;
      return Math.max(max, strength * Math.exp(-0.5 * x * x));
    }, 0);
    return { frequencyHz, level: Math.round(Math.max(0, Math.min(100, noise + signal))) };
  });
}

export function detectPeaks(samples, threshold = 28) {
  return samples.map((sample, index) => ({ ...sample, index })).filter((sample, index) =>
    index > 0 && index < samples.length - 1 && sample.level >= threshold &&
    sample.level > samples[index - 1].level && sample.level >= samples[index + 1].level);
}

export function findPeakIndex(samples, currentIndex, direction) {
  const peaks = detectPeaks(samples);
  if (!peaks.length) return null;
  if (direction === 1) return (peaks.find((peak) => peak.index > currentIndex) || peaks[0]).index;
  if (direction === -1) return ([...peaks].reverse().find((peak) => peak.index < currentIndex) || peaks.at(-1)).index;
  throw new RangeError("Direction must be -1 or 1");
}

export function updatePeakHold(previous, samples) {
  if (!previous || previous.length !== samples.length || previous.some((sample, i) => sample.frequencyHz !== samples[i].frequencyHz)) {
    return samples.map((sample) => ({ ...sample }));
  }
  return samples.map((sample, index) => ({ ...sample, level: Math.max(sample.level, previous[index].level) }));
}

export function sweepCsv(samples, sequence) {
  const lines = ["source,sweep,frequency_hz,relative_level_0_to_100"];
  for (const sample of samples) lines.push(`synthetic,${sequence},${sample.frequencyHz},${sample.level}`);
  return `${lines.join("\r\n")}\r\n`;
}
