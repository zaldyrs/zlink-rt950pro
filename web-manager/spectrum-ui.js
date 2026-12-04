import { clampCenter, detectPeaks, findPeakIndex, makeSyntheticSweep, PRESETS, RECEIVER_MODES, SPANS_HZ, STEPS_HZ, sweepCsv, updatePeakHold } from "./spectrum.js";

const formatHz = (hz) => (hz / 1_000_000).toFixed(5);
const byId = (id) => document.getElementById(id);

// Independent of the radio-profile simulator. All sweeps are fabricated here.
export function mountSpectrum({ saveMemory, onUpdate }) {
  let centerHz = PRESETS.VHF.centerHz;
  let spanHz = 500_000;
  let mode = "FM";
  let marker = 50;
  let sequence = 0;
  let samples = [];
  let hold = null;
  let holdEnabled = false;
  let rows = [];
  let log = [];
  let timer = null;
  const graph = byId("spectrum-graph");
  const waterfall = byId("spectrum-waterfall");
  const status = (message) => { byId("spectrum-status").textContent = message; };
  const snapshot = () => ({ centerHz, spanHz, mode, marker, samples });

  function notify() { if (onUpdate) onUpdate(snapshot()); }
  function updateReadout() {
    const selected = samples[marker];
    byId("spectrum-center").value = formatHz(centerHz);
    byId("spectrum-marker").value = String(marker);
    byId("spectrum-marker").setAttribute("aria-valuetext", `${formatHz(selected.frequencyHz)} MHz, relative level ${selected.level} out of 100`);
    byId("spectrum-marker-text").textContent = `${formatHz(selected.frequencyHz)} MHz`;
    byId("spectrum-level").textContent = `${selected.level} / 100`;
    byId("spectrum-count").textContent = String(sequence + 1);
    byId("spectrum-start").textContent = `${formatHz(samples[0].frequencyHz)} MHz`;
    byId("spectrum-end").textContent = `${formatHz(samples.at(-1).frequencyHz)} MHz`;
  }

  function drawGraph() {
    const ctx = graph.getContext("2d");
    const w = graph.width, h = graph.height;
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = "#071a18"; ctx.fillRect(0, 0, w, h);
    ctx.strokeStyle = "#1b433c"; ctx.lineWidth = 1;
    for (let i = 0; i <= 4; i++) {
      ctx.beginPath(); ctx.moveTo(0, i * h / 4); ctx.lineTo(w, i * h / 4); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(i * w / 4, 0); ctx.lineTo(i * w / 4, h); ctx.stroke();
    }
    const path = (data, color, width) => {
      ctx.beginPath(); data.forEach((sample, i) => { const x = i * (w - 1) / (data.length - 1), y = (100 - sample.level) * (h - 1) / 100; if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y); });
      ctx.strokeStyle = color; ctx.lineWidth = width; ctx.stroke();
    };
    if (holdEnabled && hold) path(hold, "#ffc45d", 2);
    path(samples, "#43e5c4", 3);
    const x = marker * (w - 1) / (samples.length - 1);
    ctx.setLineDash([7, 5]); ctx.strokeStyle = "#c5ed5d"; ctx.lineWidth = 2;
    ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, h); ctx.stroke(); ctx.setLineDash([]);
    ctx.fillStyle = "#c5ed5d"; ctx.beginPath(); ctx.arc(x, (100 - samples[marker].level) * (h - 1) / 100, 6, 0, Math.PI * 2); ctx.fill();
  }

  function drawWaterfall() {
    const ctx = waterfall.getContext("2d");
    const w = waterfall.width, h = waterfall.height;
    ctx.fillStyle = "#071a18"; ctx.fillRect(0, 0, w, h);
    const rowHeight = h / 48;
    rows.forEach((row, rowIndex) => row.forEach((sample, index) => {
      const intensity = sample.level / 100;
      const red = Math.round(4 + 240 * Math.max(0, (intensity - 0.55) / 0.45));
      const green = Math.round(25 + 175 * intensity);
      const blue = Math.round(32 + 100 * (1 - Math.abs(intensity - 0.45)));
      ctx.fillStyle = `rgb(${red},${green},${blue})`;
      ctx.fillRect(index * w / row.length, rowIndex * rowHeight, Math.ceil(w / row.length), Math.ceil(rowHeight));
    }));
  }

  function drawLog() {
    const list = byId("spectrum-log");
    list.replaceChildren();
    if (!log.length) { const item = document.createElement("li"); item.textContent = "No synthetic peaks in the current span."; list.append(item); }
    for (const entry of log) { const item = document.createElement("li"); item.textContent = `Sweep ${entry.sequence}: ${formatHz(entry.frequencyHz)} MHz · relative ${entry.level}/100`; list.append(item); }
  }

  function refresh({ reset = false, advance = false } = {}) {
    if (reset) { sequence = 0; rows = []; hold = null; log = []; marker = 50; }
    else if (advance) sequence += 1;
    samples = makeSyntheticSweep(centerHz, spanHz, sequence);
    if (holdEnabled) hold = updatePeakHold(hold, samples);
    rows.unshift(samples); rows = rows.slice(0, 48);
    const strongest = detectPeaks(samples).reduce((best, peak) => !best || peak.level > best.level ? peak : best, null);
    if (strongest) { log.unshift({ sequence: sequence + 1, ...strongest }); log = log.slice(0, 12); }
    updateReadout(); drawGraph(); drawWaterfall(); drawLog(); notify();
  }

  function tune(hz, { preservePreset = false } = {}) {
    centerHz = clampCenter(hz, spanHz); refresh({ reset: true });
    if (!preservePreset) byId("spectrum-band").value = "CUSTOM";
    status(`Simulator tuned to ${formatHz(centerHz)} MHz. Span and levels are synthetic.`);
  }
  function pause() {
    if (timer !== null) clearInterval(timer);
    timer = null; byId("spectrum-run").textContent = "Start sweeps"; byId("spectrum-run").setAttribute("aria-pressed", "false");
  }
  function closeExpanded() {
    byId("spectrum-panel").classList.remove("is-expanded");
    byId("spectrum-expand").textContent = "Expand view"; byId("spectrum-expand").setAttribute("aria-pressed", "false");
  }

  byId("spectrum-band").addEventListener("change", (event) => {
    const preset = PRESETS[event.target.value]; if (!preset) return;
    mode = preset.mode; byId("spectrum-mode").value = mode; tune(preset.centerHz, { preservePreset: true });
  });
  byId("spectrum-mode").addEventListener("change", (event) => { if (RECEIVER_MODES.includes(event.target.value)) { mode = event.target.value; notify(); status(`Simulator mode set to ${mode}; physical support is unverified.`); } });
  byId("spectrum-span").addEventListener("change", (event) => { const next = Number(event.target.value); if (SPANS_HZ.includes(next)) { spanHz = next; tune(centerHz, { preservePreset: true }); } });
  byId("spectrum-apply").addEventListener("click", () => {
    const raw = byId("spectrum-center").value.trim();
    const mhz = Number(raw);
    if (!raw || !Number.isFinite(mhz) || mhz < 0.5 || mhz > 1300) { status("Enter a simulator frequency between 0.5 and 1300 MHz."); return; }
    tune(Math.round(mhz * 1_000_000));
  });
  for (const [id, direction] of [["spectrum-down", -1], ["spectrum-up", 1]]) byId(id).addEventListener("click", () => {
    const step = Number(byId("spectrum-step").value); if (STEPS_HZ.includes(step)) tune(centerHz + direction * step);
  });
  byId("spectrum-run").addEventListener("click", () => {
    if (timer !== null) { pause(); status("Synthetic sweeps paused."); return; }
    timer = setInterval(() => refresh({ advance: true }), 800);
    byId("spectrum-run").textContent = "Pause sweeps"; byId("spectrum-run").setAttribute("aria-pressed", "true");
    status("Synthetic sweeps running. The interval does not represent hardware performance.");
  });
  byId("spectrum-peak-hold").addEventListener("click", () => {
    holdEnabled = !holdEnabled; hold = holdEnabled ? updatePeakHold(null, samples) : null;
    byId("spectrum-peak-hold").textContent = `Peak hold ${holdEnabled ? "on" : "off"}`;
    byId("spectrum-peak-hold").setAttribute("aria-pressed", String(holdEnabled)); drawGraph();
  });
  byId("spectrum-expand").addEventListener("click", () => {
    const panel = byId("spectrum-panel");
    if (panel.classList.contains("is-expanded")) { closeExpanded(); return; }
    panel.classList.add("is-expanded"); byId("spectrum-expand").textContent = "Exit expanded view"; byId("spectrum-expand").setAttribute("aria-pressed", "true");
  });
  document.addEventListener("keydown", (event) => { if (event.key === "Escape") closeExpanded(); });
  document.addEventListener("visibilitychange", () => { if (document.hidden && timer !== null) { pause(); status("Synthetic sweeps paused while the page was hidden."); } });
  byId("spectrum-marker").addEventListener("input", (event) => { marker = Number(event.target.value); updateReadout(); drawGraph(); notify(); });
  graph.addEventListener("click", (event) => {
    const rect = graph.getBoundingClientRect(); marker = Math.min(samples.length - 1, Math.max(0, Math.round((event.clientX - rect.left) / rect.width * (samples.length - 1))));
    updateReadout(); drawGraph(); notify();
  });
  for (const [id, direction] of [["spectrum-prev", -1], ["spectrum-next", 1]]) byId(id).addEventListener("click", () => {
    const found = findPeakIndex(samples, marker, direction);
    if (found === null) { status("No synthetic peak detected in this span."); return; }
    marker = found; updateReadout(); drawGraph(); notify(); status(`Selected synthetic peak at ${formatHz(samples[marker].frequencyHz)} MHz.`);
  });
  byId("spectrum-tune-marker").addEventListener("click", () => tune(samples[marker].frequencyHz));
  byId("spectrum-save").addEventListener("click", () => {
    const selected = samples[marker];
    if (saveMemory({ name: `RX ${formatHz(selected.frequencyHz)}`, frequency: formatHz(selected.frequencyHz), mode, zone: "SIM", offset: "0", tone: "" })) {
      status(`Saved synthetic marker ${formatHz(selected.frequencyHz)} MHz to browser memory.`);
    } else status("Memory full or unavailable; marker was not saved.");
  });
  byId("spectrum-csv").addEventListener("click", () => {
    const blob = new Blob([sweepCsv(samples, sequence + 1)], { type: "text/csv;charset=utf-8" });
    const url = URL.createObjectURL(blob); const link = document.createElement("a"); link.href = url; link.download = "zlink-synthetic-sweep.csv"; link.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000); status("Exported a synthetic sweep CSV; levels are relative and uncalibrated.");
  });
  refresh();
  return {
    snapshot,
    recall(memory) {
      const frequency = Number(memory.frequency);
      if (!Number.isFinite(frequency) || frequency < 0.5 || frequency > 1300 || !RECEIVER_MODES.includes(memory.mode)) return false;
      mode = memory.mode; byId("spectrum-mode").value = mode; tune(Math.round(frequency * 1_000_000));
      return true;
    }
  };
}
