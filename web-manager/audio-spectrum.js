// Software-only test signals and FFT; no microphone, radio or I/Q input.
export const AUDIO_RATE = 48_000;
export const AUDIO_FRAME = 1024;

export function syntheticAudio(toneHz, count = AUDIO_FRAME, sampleRate = AUDIO_RATE) {
  if (!Number.isFinite(toneHz) || toneHz <= 0 || toneHz >= sampleRate / 2 || !Number.isInteger(count) || count < 4) throw new RangeError("Invalid test signal");
  return Float64Array.from({ length: count }, (_, i) => 0.7 * Math.sin(2 * Math.PI * toneHz * i / sampleRate));
}

// One-pole digital low-pass, initialized at zero. This is a demonstrator, not
// a measured RF/audio filter or a ready-to-use embedded implementation.
export function lowPass(samples, cutoffHz, sampleRate = AUDIO_RATE) {
  if (!Number.isFinite(cutoffHz) || cutoffHz <= 0 || cutoffHz >= sampleRate / 2) throw new RangeError("Invalid cutoff");
  const alpha = 1 - Math.exp(-2 * Math.PI * cutoffHz / sampleRate);
  let value = 0;
  return Float64Array.from(samples, (sample) => { value += alpha * (sample - value); return value; });
}

export function audioFft(samples, sampleRate = AUDIO_RATE) {
  const n = samples.length;
  if (!Number.isSafeInteger(n) || n < 4 || n > 65536 || (n & (n - 1)) !== 0 || !Number.isFinite(sampleRate) || sampleRate <= 0 || !Array.from(samples).every(Number.isFinite)) throw new RangeError("FFT requires finite samples and a power-of-two frame");
  const real = new Float64Array(n), imag = new Float64Array(n);
  let windowSum = 0;
  for (let i = 0; i < n; i++) { const window = 0.5 - 0.5 * Math.cos(2 * Math.PI * i / (n - 1)); real[i] = samples[i] * window; windowSum += window; }
  for (let i = 1, j = 0; i < n; i++) {
    let bit = n >> 1;
    for (; j & bit; bit >>= 1) j ^= bit;
    j ^= bit;
    if (i < j) { const temp = real[i]; real[i] = real[j]; real[j] = temp; }
  }
  for (let size = 2; size <= n; size *= 2) {
    for (let start = 0; start < n; start += size) {
      for (let j = 0; j < size / 2; j++) {
        const angle = -2 * Math.PI * j / size, c = Math.cos(angle), s = Math.sin(angle);
        const a = start + j, b = a + size / 2;
        const r = real[b] * c - imag[b] * s, im = real[b] * s + imag[b] * c;
        real[b] = real[a] - r; imag[b] = imag[a] - im; real[a] += r; imag[a] += im;
      }
    }
  }
  return Array.from({ length: n / 2 + 1 }, (_, i) => {
    const scale = i === 0 || i === n / 2 ? 1 : 2;
    const magnitude = Math.hypot(real[i], imag[i]) * scale / windowSum;
    return { frequencyHz: i * sampleRate / n, dbfs: Math.max(-100, 20 * Math.log10(Math.max(magnitude, 1e-5))) };
  });
}
