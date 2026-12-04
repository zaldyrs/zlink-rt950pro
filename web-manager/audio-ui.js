import { AUDIO_FRAME, AUDIO_RATE, audioFft, lowPass, syntheticAudio } from "./audio-spectrum.js?v=zlink-build";

export function mountAudioLab() {
  const element = (id) => document.getElementById(id);
  const canvas = element("audio-graph");
  function analyze() {
    const tone = Number(element("audio-tone").value);
    const filter = Number(element("audio-filter").value);
    let frame = syntheticAudio(tone);
    if (filter) frame = lowPass(frame, filter);
    const spectrum = audioFft(frame);
    const maxBin = Math.floor(6000 * AUDIO_FRAME / AUDIO_RATE);
    const visible = spectrum.slice(1, maxBin + 1);
    const peak = visible.reduce((best, item) => item.dbfs > best.dbfs ? item : best, visible[0]);
    element("audio-peak").textContent = `${Math.round(peak.frequencyHz)} Hz · ${peak.dbfs.toFixed(1)} dBFS`;
    element("audio-note").textContent = `Generated ${tone} Hz tone · 48 kHz / 1024 samples · ${filter ? `one-pole low-pass ${filter} Hz` : "filter off"}. No radio or microphone input.`;
    const ctx = canvas.getContext("2d"), width = canvas.width, height = canvas.height;
    ctx.fillStyle = "#071a18"; ctx.fillRect(0, 0, width, height); ctx.strokeStyle = "#1b433c"; ctx.lineWidth = 1;
    for (let i = 1; i < 4; i++) { ctx.beginPath(); ctx.moveTo(0, i * height / 4); ctx.lineTo(width, i * height / 4); ctx.stroke(); }
    ctx.beginPath();
    visible.forEach((bin, i) => { const x = i * width / (visible.length - 1), y = (0 - Math.max(-100, Math.min(0, bin.dbfs))) * height / 100; if (!i) ctx.moveTo(x, y); else ctx.lineTo(x, y); });
    ctx.strokeStyle = "#b5a7ff"; ctx.lineWidth = 3; ctx.stroke();
  }
  element("audio-analyze").addEventListener("click", analyze);
  element("audio-tone").addEventListener("change", analyze);
  element("audio-filter").addEventListener("change", analyze);
  analyze();
}
