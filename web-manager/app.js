import { mountSpectrum } from "./spectrum-ui.js?v=zlink-build";
import { mountAudioLab } from "./audio-ui.js?v=zlink-build";
import { stationGeometry, dopplerEstimate } from "./navigation.js?v=zlink-build";
import { nextRadarRange, nextStationId, radarMarkers, memoryScreen, stepMemorySelection, SCREEN_MODES } from "./screen-model.js?v=zlink-build";
import { waterfallColor, SPANS_HZ } from "./spectrum.js?v=zlink-build";

export const APP_VERSION = "0.6.0-alpha.0";
export const STORAGE_KEY = "zlink-rt950pro.simulator.v2";
export const LEGACY_STORAGE_KEY = "zlink-rt950pro.simulator.v1";

export const PROFILES = Object.freeze([
  { id: "A", name: "Profile A", band: "VHF", frequency: "145.50000", mode: "FM", bandwidth: "12.5 kHz", use: "Simplex calling" },
  { id: "B", name: "Profile B", band: "UHF", frequency: "439.90000", mode: "FM", bandwidth: "12.5 kHz", use: "Repeater receive" },
  { id: "C", name: "Profile C", band: "WIDE", frequency: "101.70000", mode: "FM", bandwidth: "200 kHz", use: "Broadcast receiver" }
]);

const DEFAULT_STATIONS = Object.freeze([
  { id: "ydb0aa", call: "YB0AA-7", distance: 2.4, bearing: 34, speed: 12, course: 42, age: "2 min", stale: false, symbol: "car", trail: [[29, 2.2], [31, 2.3], [34, 2.4]] },
  { id: "yc1sat", call: "YC1SAT-9", distance: 7.9, bearing: 137, speed: 0, course: 0, age: "7 min", stale: false, symbol: "home", trail: [[134, 8.1], [136, 8], [137, 7.9]] },
  { id: "yd1hkr", call: "YD1HKR-5", distance: 14.1, bearing: 283, speed: 46, course: 275, age: "31 min", stale: true, symbol: "car", trail: [[278, 13.3], [280, 13.8], [283, 14.1]] }
]);

const SEEK_CATALOG = Object.freeze({
  VHF: [
    { name: "Local calling", frequency: "145.50000", mode: "FM", signal: "S8", zone: "VHF", offset: "0.00000", tone: "" },
    { name: "Town repeater", frequency: "145.65000", mode: "FM", signal: "S6", zone: "Repeaters", offset: "-0.60000", tone: "88.5" },
    { name: "APRS monitor", frequency: "144.39000", mode: "FM", signal: "S3", zone: "Data", offset: "0.00000", tone: "" }
  ],
  UHF: [
    { name: "UHF calling", frequency: "433.50000", mode: "FM", signal: "S5", zone: "UHF", offset: "0.00000", tone: "" },
    { name: "Hilltop repeater", frequency: "439.90000", mode: "FM", signal: "S7", zone: "Repeaters", offset: "-5.00000", tone: "103.5" },
    { name: "UHF simplex", frequency: "446.02500", mode: "FM", signal: "S2", zone: "UHF", offset: "0.00000", tone: "" }
  ],
  WIDE: [
    { name: "FM broadcast", frequency: "101.70000", mode: "FM", signal: "S9", zone: "Broadcast", offset: "0.00000", tone: "" },
    { name: "HF utility sample", frequency: "7.10000", mode: "LSB", signal: "S4", zone: "HF", offset: "0.00000", tone: "" },
    { name: "Air band sample", frequency: "121.50000", mode: "AM", signal: "S1", zone: "Air", offset: "0.00000", tone: "" }
  ]
});

function deepCopy(value) {
  return JSON.parse(JSON.stringify(value));
}

export function createInitialState() {
  return {
    version: 2,
    activeProfile: "A",
    profiles: deepCopy(PROFILES),
    screenMode: "home",
    memories: [
      { id: "mem-local", name: "Local calling", frequency: "145.50000", mode: "FM", zone: "VHF", offset: "0.00000", tone: "" },
      { id: "mem-aprs", name: "APRS monitor", frequency: "144.39000", mode: "FM", zone: "Data", offset: "0.00000", tone: "" }
    ],
    lastSeek: [],
    radar: { rangeKm: 20, orientation: "north", selectedStation: "ydb0aa" },
    aprs: {
      callsign: "YB0ZLK", ssid: "7", grid: "OI33", frequency: "144.39000", symbol: "/>" ,
      comment: "Z-Link Control Lab", interval: "300", path: "WIDE1-1", gpsSource: "Internal GPS",
      smartBeacon: true, txEnabled: false, messaging: true, kiss: false, stations: deepCopy(DEFAULT_STATIONS)
    },
    satellite: { name: "SO-50", rx: "436.79500", tx: "145.85000", mode: "FM" }
  };
}

export function normaliseFrequency(value) {
  const number = typeof value === "number" ? value : Number(String(value).trim());
  if (!Number.isFinite(number) || number < 0.5 || number > 1300) return null;
  return number.toFixed(5);
}

export function validateProfile(input) {
  const original = PROFILES.find((profile) => profile.id === input?.id);
  const frequency = normaliseFrequency(input?.frequency);
  if (!original || !frequency || !["VHF", "UHF", "WIDE"].includes(input.band) ||
      !["FM", "WFM", "AM", "USB", "LSB", "CW"].includes(input.mode) ||
      !["12.5 kHz", "25 kHz", "200 kHz", "2.4 kHz"].includes(input.bandwidth)) return null;
  return { ...original, frequency, band: input.band, mode: input.mode, bandwidth: input.bandwidth,
    use: typeof input.use === "string" && input.use.length <= 32 ? input.use : "Local simulation" };
}

function validatedProfiles(profiles) {
  if (!Array.isArray(profiles) || profiles.length !== PROFILES.length) return null;
  const result = profiles.map(validateProfile);
  if (result.some((profile) => !profile) || new Set(result.map((profile) => profile.id)).size !== PROFILES.length) return null;
  return PROFILES.map((profile) => result.find((item) => item.id === profile.id));
}

export function validateMemory(input) {
  const frequency = normaliseFrequency(input.frequency);
  const name = String(input.name ?? "").trim().replace(/\s+/g, " ");
  if (!name || name.length > 18 || !frequency) return null;
  return {
    id: input.id || `mem-${Date.now().toString(36)}`,
    name,
    frequency,
    mode: ["FM", "WFM", "AM", "USB", "LSB", "CW"].includes(input.mode) ? input.mode : "FM",
    zone: String(input.zone ?? "Local").trim().slice(0, 14) || "Local",
    offset: normaliseOffset(input.offset),
    tone: String(input.tone ?? "").trim().slice(0, 10),
    favorite: input.favorite === true
  };
}

// The browser's storage limit is also enforced by the backup importer.
export function updateMemoryList(memories, memory, editId = null) {
  if (!Array.isArray(memories) || !memory || typeof memory.id !== "string" || !memory.id || !validateMemory(memory)) throw new Error("Invalid memory.");
  if (editId !== null) {
    if (memory.id !== editId || !memories.some((item) => item.id === editId)) throw new Error("Channel to edit was not found.");
    return memories.map((item) => item.id === editId ? memory : item);
  }
  if (memories.length >= 128) throw new Error("The simulator supports at most 128 channels.");
  if (memories.some((item) => item.id === memory.id)) throw new Error("Duplicate channel identifier.");
  return [...memories, memory];
}

function normaliseOffset(value) {
  const raw = String(value ?? "").trim();
  if (!raw) return "0.00000";
  const number = Number(raw);
  return Number.isFinite(number) && Math.abs(number) <= 100 ? number.toFixed(5) : "0.00000";
}

export function stationsForBand(band) {
  return deepCopy(SEEK_CATALOG[band] || SEEK_CATALOG.WIDE);
}

export function radarPoint(station, rangeKm, orientation = "north") {
  if (!Number.isFinite(rangeKm) || rangeKm <= 0 || !Number.isFinite(station?.distance) || station.distance < 0 || station.distance > rangeKm ||
      !Number.isFinite(station.bearing) || station.bearing < 0 || station.bearing >= 360) return null;
  const angle = (station.bearing + (orientation === "heading" ? -38 : 0) - 90) * Math.PI / 180;
  const normalized = station.distance / rangeKm;
  return { x: .5 + Math.cos(angle) * normalized * .43, y: .5 + Math.sin(angle) * normalized * .43 };
}

export function firmwareGate() {
  return Object.freeze({
    enabled: false,
    reason: "M0 has no verified bootloader protocol, signed image format, backup/recovery proof, or device compatibility test."
  });
}

// Imports must be validated before touching the current state. Unlike normal
// startup recovery, an invalid backup must never silently become defaults.
export function parseBackup(candidate) {
  if (!candidate || typeof candidate !== "object" || Array.isArray(candidate) || ![1, 2].includes(candidate.version) ||
      !PROFILES.some((profile) => profile.id === candidate.activeProfile) ||
      !Array.isArray(candidate.memories) || candidate.memories.length > 128 ||
      !candidate.aprs || typeof candidate.aprs !== "object" || !Array.isArray(candidate.aprs.stations) ||
      candidate.aprs.stations.length > 256 || !validSatellite(candidate.satellite) ||
      !candidate.radar || !validRange(candidate.radar.rangeKm) ||
      !["north", "heading"].includes(candidate.radar.orientation)) {
    throw new Error("Unsupported or incomplete simulator backup.");
  }
  if ((candidate.version === 2 || candidate.profiles !== undefined) && !validatedProfiles(candidate.profiles)) {
    throw new Error("Invalid or incomplete radio profiles.");
  }
  const ids = new Set();
  for (const memory of candidate.memories) {
    if (!memory || typeof memory.id !== "string" || !memory.id.trim() || ids.has(memory.id) ||
        !validateMemory(memory) || !["FM", "WFM", "AM", "USB", "LSB", "CW"].includes(memory.mode)) {
      throw new Error("Invalid or duplicate channel memory.");
    }
    ids.add(memory.id);
  }
  const stationIds = new Set();
  for (const station of candidate.aprs.stations) {
    if (!validStation(station) || stationIds.has(station.id)) throw new Error("Invalid or duplicate APRS station.");
    stationIds.add(station.id);
  }
  if (!normaliseFrequency(candidate.aprs.frequency) ||
      typeof candidate.aprs.callsign !== "string" || !candidate.aprs.callsign.trim() ||
      typeof candidate.aprs.grid !== "string" || !candidate.aprs.grid.trim() ||
      !["300", "600", "900"].includes(String(candidate.aprs.interval))) {
    throw new Error("Invalid APRS configuration.");
  }
  return cleanState(candidate);
}

function cleanState(candidate) {
  const base = createInitialState();
  if (!candidate || ![1, 2].includes(candidate.version) || !PROFILES.some((profile) => profile.id === candidate.activeProfile)) return base;
  const memories = Array.isArray(candidate.memories) ? candidate.memories.map(validateMemory).filter(Boolean).slice(0, 128) : base.memories;
  const stations = Array.isArray(candidate.aprs?.stations) ? candidate.aprs.stations.filter(validStation).slice(0, 256) : base.aprs.stations;
  return {
    ...base,
    activeProfile: candidate.activeProfile,
    profiles: validatedProfiles(candidate.profiles) || base.profiles,
    screenMode: SCREEN_MODES.includes(candidate.screenMode) ? candidate.screenMode : base.screenMode,
    memories,
    radar: { rangeKm: validRange(candidate.radar?.rangeKm) ? Number(candidate.radar.rangeKm) : base.radar.rangeKm, orientation: candidate.radar?.orientation === "heading" ? "heading" : "north", selectedStation: String(candidate.radar?.selectedStation || "") },
    aprs: { ...base.aprs, ...pickAprs(candidate.aprs), stations },
    satellite: validSatellite(candidate.satellite) ? { name: String(candidate.satellite.name).slice(0, 28), rx: normaliseFrequency(candidate.satellite.rx), tx: normaliseFrequency(candidate.satellite.tx), mode: candidate.satellite.mode } : base.satellite
  };
}

function validRange(value) { return [0.5, 1, 2, 5, 10, 20, 50, 100].includes(Number(value)); }
function validStation(station) {
  return station && typeof station.id === "string" && station.id.length > 0 && typeof station.call === "string" && station.call.length > 0 &&
    typeof station.distance === "number" && Number.isFinite(station.distance) && station.distance >= 0 &&
    typeof station.bearing === "number" && Number.isFinite(station.bearing) && station.bearing >= 0 && station.bearing < 360 &&
    (station.trail === undefined || (Array.isArray(station.trail) && station.trail.every((point) =>
      Array.isArray(point) && point.length === 2 && point.every((n) => typeof n === "number" && Number.isFinite(n)) && point[1] >= 0)));
}
function validSatellite(value) { return value && typeof value.name === "string" && value.name.trim().length > 0 && normaliseFrequency(value.rx) && normaliseFrequency(value.tx) && ["FM", "USB", "LSB", "CW"].includes(value.mode); }
function pickAprs(aprs) {
  if (!aprs || typeof aprs !== "object") return {};
  const text = (key, max, fallback) => typeof aprs[key] === "string" ? aprs[key].trim().slice(0, max) || fallback : fallback;
  return {
    callsign: text("callsign", 9, "YB0ZLK"), ssid: text("ssid", 2, "7"), grid: text("grid", 8, "OI33"),
    frequency: normaliseFrequency(aprs.frequency) || "144.39000", symbol: text("symbol", 2, "/>"), comment: text("comment", 36, ""),
    interval: ["300", "600", "900"].includes(String(aprs.interval)) ? String(aprs.interval) : "300", path: text("path", 32, ""),
    gpsSource: aprs.gpsSource === "Manual location" ? "Manual location" : "Internal GPS", smartBeacon: Boolean(aprs.smartBeacon),
    txEnabled: Boolean(aprs.txEnabled), messaging: Boolean(aprs.messaging), kiss: Boolean(aprs.kiss)
  };
}

function escapeHtml(value) {
  return String(value).replace(/[&<>'"]/g, (character) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", "'": "&#39;", '"': "&quot;" })[character]);
}

function loadState() {
  try {
    const stored = localStorage.getItem(STORAGE_KEY) ?? localStorage.getItem(LEGACY_STORAGE_KEY);
    return cleanState(JSON.parse(stored));
  } catch { return createInitialState(); }
}

function boot() {
  let state = loadState();
  let spectrumSnapshot = null;
  let spectrum = null;
  let editingMemoryId = null;
  let selectedMemoryId = "";
  const byId = (id) => document.getElementById(id);
  const activeProfile = () => state.profiles.find((profile) => profile.id === state.activeProfile) || state.profiles[0];
  const save = () => localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
  const setStatus = (message) => { byId("action-status").textContent = message; };
  const memoryStatus = (message) => { byId("memory-status").textContent = message; setStatus(message); };
  const newMemoryId = () => {
    let id;
    do { id = `mem-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`; } while (state.memories.some((memory) => memory.id === id));
    return id;
  };
  const storeMemories = (next) => {
    const previous = state.memories;
    state.memories = next;
    try { save(); return true; } catch { state.memories = previous; memoryStatus("Could not save channel to browser storage; no changes were made."); return false; }
  };
  const cancelMemoryEdit = () => {
    editingMemoryId = null; byId("memory-form").reset(); byId("memory-submit").textContent = "Save memory"; byId("memory-cancel").hidden = true;
  };

  function render() {
    const profile = activeProfile();
    byId("profiles").innerHTML = state.profiles.map((item) => `<button class="profile-button" role="tab" aria-selected="${item.id === state.activeProfile}" data-profile="${item.id}" type="button"><strong>${item.id}</strong><span>${escapeHtml(item.band)} · ${escapeHtml(item.mode)}</span></button>`).join("");
    byId("active-profile-name").textContent = profile.name;
    byId("active-profile-badge").textContent = profile.band;
    byId("active-frequency").textContent = profile.frequency;
    byId("active-mode").textContent = profile.mode;
    byId("active-bandwidth").textContent = profile.bandwidth;
    byId("active-use").textContent = profile.use;
    const profileForm = byId("profile-form");
    for (const key of ["frequency", "mode", "band", "bandwidth"]) profileForm.elements[key].value = profile[key];
    byId("profile-form-title").textContent = `Edit profile ${profile.id}`;
    byId("memory-count").textContent = `${state.memories.length} ${state.memories.length === 1 ? "channel" : "channels"}`;
    const search = byId("memory-search").value.trim().toLowerCase();
    const visible = state.memories.filter((memory) => `${memory.name} ${memory.frequency} ${memory.zone}`.toLowerCase().includes(search));
    byId("memory-rows").innerHTML = visible.length ? visible.map((memory) => `<tr><td title="${escapeHtml(memory.zone)} · ${escapeHtml(memory.offset)} · ${escapeHtml(memory.tone)}">${escapeHtml(memory.name)}</td><td>${escapeHtml(memory.frequency)}</td><td>${escapeHtml(memory.mode)}</td><td><button class="button button-quiet favorite-button" data-favorite-memory="${escapeHtml(memory.id)}" type="button" aria-pressed="${Boolean(memory.favorite)}" aria-label="Favorite ${escapeHtml(memory.name)}">${memory.favorite ? "★" : "☆"}</button></td><td><button class="button button-quiet memory-tune" data-tune-memory="${escapeHtml(memory.id)}" type="button" aria-label="Tune simulator to ${escapeHtml(memory.name)}">Tune</button> <button class="button button-quiet memory-tune" data-edit-memory="${escapeHtml(memory.id)}" type="button" aria-label="Edit ${escapeHtml(memory.name)}">Edit</button> <button class="button button-quiet memory-tune" data-copy-memory="${escapeHtml(memory.id)}" type="button" aria-label="Copy ${escapeHtml(memory.name)}">Copy</button> <button class="icon-button" data-delete-memory="${escapeHtml(memory.id)}" type="button" aria-label="Delete ${escapeHtml(memory.name)}">Delete</button></td></tr>`).join("") : "<tr><td colspan=\"5\" class=\"muted\">No matching channels.</td></tr>";
    byId("seek-results").innerHTML = state.lastSeek.map((item, index) => `<article class="seek-card"><h3>${escapeHtml(item.name)}</h3><p>${escapeHtml(item.frequency)} · ${escapeHtml(item.mode)}</p><span class="signal">${escapeHtml(item.signal)} simulated</span><button class="button button-quiet" data-save-seek="${index}" type="button">Save to memory</button></article>`).join("") || "<p class=\"muted\">Select Seek band to populate the receiver scan.</p>";
    byId("radar-range").value = String(state.radar.rangeKm);
    byId("radar-orientation").value = state.radar.orientation;
    renderRadar(); renderStationList(); renderAprs(); renderSatellite(); renderScreen();
  }

  function renderAprs() {
    const form = byId("aprs-form");
    for (const [key, value] of Object.entries(state.aprs)) {
      if (!form.elements[key]) continue;
      if (form.elements[key].type === "checkbox") form.elements[key].checked = Boolean(value);
      else form.elements[key].value = value;
    }
    byId("aprs-summary").textContent = `${state.aprs.callsign}-${state.aprs.ssid} · ${state.aprs.frequency} MHz · ${state.aprs.gpsSource} · TX ${state.aprs.txEnabled ? "simulated enabled" : "disabled"}.`;
  }

  function renderSatellite() {
    const form = byId("satellite-form");
    for (const [key, value] of Object.entries(state.satellite)) form.elements[key].value = value;
    byId("satellite-summary").innerHTML = `<div><dt>Plan</dt><dd>${escapeHtml(state.satellite.name)}</dd></div><div><dt>RX / downlink</dt><dd>${escapeHtml(state.satellite.rx)} MHz</dd></div><div><dt>TX / uplink</dt><dd>${escapeHtml(state.satellite.tx)} MHz</dd></div><div><dt>Predictor</dt><dd>Needs TLE + GPS</dd></div>`;
  }

  function renderScreen() {
    const mode = state.screenMode;
    const profile = activeProfile();
    const station = state.aprs.stations.find((item) => item.id === state.radar.selectedStation) || null;
    const value = (input, suffix = "") => input === undefined || input === null || input === "" ? "—" : `${escapeHtml(input)}${suffix}`;
    const markers = radarMarkers(state.aprs.stations, state.radar.rangeKm, state.radar.orientation);
    const plotted = markers.map((marker) => `<circle cx="${marker.x.toFixed(1)}" cy="${marker.y.toFixed(1)}" r="${marker.id === station?.id ? 5 : 3.5}" fill="${marker.id === station?.id ? "#43f55c" : "#19c7ac"}"/>`).join("");
    const memoryPage = memoryScreen(state.memories, selectedMemoryId);
    selectedMemoryId = memoryPage.selectedId;
    const screen = {
      startup: { label: "STARTUP · SIMULATOR", html: `<div class="screen-boot"><svg class="screen-boot-globe" viewBox="0 0 120 60" aria-hidden="true"><g fill="none" stroke="#4edbff" stroke-width="2"><path d="M15 49a45 45 0 0 1 90 0M31 49c0-24 10-45 29-45s29 21 29 45M60 4v45M20 32h80M16 44h88"/><path d="M60 1v9M55 6h10"/></g></svg><div class="screen-boot-name">Z-Link OS</div><div class="screen-boot-version">v0.6.0</div><svg class="screen-boot-art" viewBox="0 0 224 116" aria-hidden="true"><defs><radialGradient id="boot-glow"><stop stop-color="#146a9d" stop-opacity=".8"/><stop offset="1" stop-color="#050d16" stop-opacity="0"/></radialGradient></defs><ellipse cx="112" cy="62" rx="110" ry="57" fill="url(#boot-glow)"/><path d="M0 89l28-19 13 7 18-22 22 24 18-12 21 18 25-22 17 17 15-9 15 13 18-10 14 10v22H0z" fill="#0b375b"/><path d="M0 100l24-13 21 7 25-17 25 21 20-14 19 17 24-14 21 9 22-12 23 13v19H0z" fill="#071b30"/><g fill="#0a1621" stroke="#55bce7" stroke-width="1.5"><rect x="99" y="33" width="27" height="65" rx="4"/><path d="M105 33V13M121 33V6M103 61h19v22h-19z"/><rect x="104" y="39" width="17" height="14" rx="1"/></g><g fill="#55bce7"><circle cx="107" cy="68" r="1.3"/><circle cx="113" cy="68" r="1.3"/><circle cx="119" cy="68" r="1.3"/><circle cx="107" cy="74" r="1.3"/><circle cx="113" cy="74" r="1.3"/><circle cx="119" cy="74" r="1.3"/></g></svg><div class="screen-boot-model">RT-950 Pro</div><div class="screen-boot-bar" aria-hidden="true"><span></span></div><button class="screen-boot-continue" type="button" data-screen-link="home">SIMULATOR PREVIEW · HOME</button></div>` },
      home: { label: "HOME / MAIN MENU", html: `<div class="screen-home-note">SIMULATOR · GPS unavailable<br>Choose an application</div><div class="screen-home-grid"><button data-screen-link="communication"><b>▣</b>Comm</button><button data-screen-link="receiver"><b>∿</b>Receiver</button><button data-screen-link="sat-select"><b>✦</b>Satellite</button><button data-screen-link="aprs-radar"><b>◎</b>APRS</button><button data-screen-link="settings"><b>⚙</b>Settings</button><button data-screen-link="connection"><b>▤</b>Web</button></div>` },
      communication: { label: "COMMUNICATION · VFO", html: `${state.profiles.map((p) => `<div class="screen-profile ${p.id === state.activeProfile ? "active" : ""}"><b>${p.id}</b><strong>${escapeHtml(p.frequency)}</strong><span>${escapeHtml(p.mode)}</span></div>`).join("")}<div class="screen-highlight">SIMULATED · TX OFF</div><button class="screen-nav" data-screen-link="memory" type="button">MEM · channel memory</button>` },
      memory: { label: "CHANNEL MEMORY · SIM", html: `${memoryPage.rows.length ? memoryPage.rows.map((m, i) => `<div class="screen-memory ${m.id === selectedMemoryId ? "selected" : ""}"><b>${String(memoryPage.start + i + 1).padStart(3, "0")}</b> <span>${escapeHtml(m.name)}</span><small>${escapeHtml(m.frequency)}</small></div>`).join("") : '<div class="screen-row">No saved channels</div>'}<p class="screen-home-note">${memoryPage.rows.length ? `Showing ${memoryPage.start + 1}–${memoryPage.start + memoryPage.rows.length} of ${state.memories.length}. ` : ""}Edit in browser memory.</p><button class="screen-nav" data-screen-link="communication" type="button">BACK · communication</button>` },
      scan: { label: "SCAN", html: `<div class="screen-menu selected">Synthetic seek</div><div class="screen-menu">VFO scan · unavailable</div><div class="screen-menu">Memory scan · unavailable</div><div class="screen-menu">Zone scan · unavailable</div><div class="screen-menu">Priority scan · unavailable</div><p class="screen-home-note">Only the browser sample catalog can be searched.</p>` },
      receiver: { label: "UNIVERSAL RECEIVER", html: `<div class="screen-rx-frequency">${escapeHtml(profile.frequency)}</div><div class="screen-rx-mode"><strong>${escapeHtml(profile.mode)}</strong><span>BW ${escapeHtml(profile.bandwidth)}</span></div><div class="screen-row"><span>SIGNAL</span><b>UNAVAILABLE</b></div><p class="screen-home-note">Browser preview · no RF input</p>` },
      spectrum: { label: "SPECTRUM · SYNTHETIC", html: spectrumSnapshot ? `<div class="screen-row"><span>SWEEP</span><b>${escapeHtml(spectrumSnapshot.mode)} · SIM</b></div><div class="screen-frequency">${(spectrumSnapshot.centerHz / 1_000_000).toFixed(5)}</div><div class="screen-row"><span>SPAN</span><b>${spectrumSnapshot.spanHz / 1000} kHz</b></div><svg viewBox="0 0 200 75" role="img" aria-label="Synthetic swept signal" width="200" height="75"><rect width="200" height="75" fill="#153b35"/><polyline fill="none" stroke="#c5ed5d" stroke-width="2" points="${spectrumSnapshot.samples.map((s, i) => `${(i * 2).toFixed(0)},${(72 - s.level * .68).toFixed(0)}`).join(" ")}"/></svg><div class="screen-highlight">NO LIVE RF DATA</div>` : `<div class="screen-highlight">SIMULATOR ONLY</div>` },
      waterfall: { label: "WATERFALL · SYNTHETIC", html: spectrumSnapshot ? `<div class="screen-row"><span>${(spectrumSnapshot.centerHz / 1_000_000).toFixed(5)} MHz</span><b>${spectrumSnapshot.running ? "RUNNING" : "HELD"}</b></div><canvas id="screen-waterfall" width="212" height="150" aria-label="Synthetic sweep history waterfall"></canvas><div class="screen-row"><span>SPAN ${spectrumSnapshot.spanHz / 1000} kHz</span><b>${spectrumSnapshot.rows.length} sweeps</b></div><div class="screen-radar-note">Synthetic relative levels · no live RF</div>` : `<div class="screen-home-note">No synthetic sweeps yet.</div>` },
      navigation: { label: "NAVIGATION & SAT", html: `<div class="screen-row"><span>APRS</span><b>${state.aprs.stations.length} stations</b></div><div class="screen-row"><span>SAT</span><b>${escapeHtml(state.satellite.name)}</b></div><div class="screen-row"><span>GPS</span><b>SIMULATION</b></div><div class="screen-highlight">TRACK: not connected</div>` },
      decoder: { label: "DIGITAL DECODER", html: `<div class="screen-menu">CW · unavailable</div><div class="screen-menu">FT8 · unavailable</div><div class="screen-menu">FT4 · unavailable</div><div class="screen-menu">RTTY · unavailable</div><div class="screen-menu">SSTV · unavailable</div><p class="screen-home-note">No decoder or radio audio connected.</p>` },
      "aprs-radar": { label: "APRS RADAR · SIM", html: `<div class="screen-radar-heading"><span>${state.radar.orientation === "north" ? "NORTH UP" : "HDG 38° SIM"}</span><span>${state.radar.rangeKm < 1 ? "500 m" : `${state.radar.rangeKm} km`}</span></div><svg class="screen-radar" viewBox="0 0 212 164" role="img" aria-label="Synthetic APRS radar"><g fill="none" stroke="#168cc9" stroke-width="1"><circle cx="106" cy="82" r="68"/><circle cx="106" cy="82" r="45"/><circle cx="106" cy="82" r="22"/><path d="M38 82h136 M106 14v136"/></g><path d="M106 75l-6 13h12z" fill="#43f55c"/>${plotted}</svg><div class="screen-radar-detail">${station ? `${escapeHtml(station.call)} · ${value(station.distance, " km")} · ${value(station.bearing, "°")}` : "No station selected"}</div><div class="screen-radar-note">${markers.length} in range · no real GPS / packets</div>` },
      "aprs-station": { label: "APRS STATION · SIM", html: station ? `<div class="screen-station-call">${escapeHtml(station.call)}</div><div class="screen-row"><span>Distance</span><b>${value(station.distance, " km")}</b></div><div class="screen-row"><span>Bearing</span><b>${value(station.bearing, "°")}</b></div><div class="screen-row"><span>Position</span><b>Unavailable</b></div><div class="screen-row"><span>Speed / course</span><b>${value(station.speed, " km/h")} / ${value(station.course, "°")}</b></div><div class="screen-row"><span>Altitude</span><b>Unavailable</b></div><div class="screen-row"><span>Last RX</span><b>${value(station.age)}</b></div><div class="screen-row"><span>Message</span><b>Unavailable</b></div>` : `<div class="screen-home-note">No station selected.</div>` },
      "aprs-setup": { label: "APRS SETUP · SIM", html: `<div class="screen-row"><span>Callsign</span><b>${escapeHtml(state.aprs.callsign)}-${escapeHtml(state.aprs.ssid)}</b></div><div class="screen-row"><span>Frequency</span><b>${escapeHtml(state.aprs.frequency)} MHz</b></div><div class="screen-row"><span>Symbol</span><b>${escapeHtml(state.aprs.symbol)}</b></div><div class="screen-row"><span>Interval</span><b>${escapeHtml(state.aprs.interval)} s</b></div><div class="screen-row"><span>Path</span><b>${escapeHtml(state.aprs.path || "—")}</b></div><div class="screen-row"><span>TX</span><b>NO RADIO</b></div><p class="screen-home-note">Edit settings in the browser form.</p>` },
      "sat-select": { label: "SATELLITE · SIM", html: `<div class="screen-menu selected">${escapeHtml(state.satellite.name)}</div><div class="screen-home-note">One browser-local sample plan.<br>No satellite status or TLE database.</div>` },
      "sat-track": { label: "SATELLITE TRACK · SIM", html: `<div class="screen-station-call">${escapeHtml(state.satellite.name)}</div><div class="screen-row"><span>AOS / LOS</span><b>Unavailable</b></div><div class="screen-row"><span>Azimuth / elevation</span><b>Unavailable</b></div><div class="screen-row"><span>GPS / UTC / TLE</span><b>Unavailable</b></div><div class="screen-split"><div><span>UPLINK · TX</span><b>${escapeHtml(state.satellite.tx)}</b></div><div><span>DOWNLINK · RX</span><b>${escapeHtml(state.satellite.rx)}</b></div></div><p class="screen-home-note">No orbit prediction or radio control.</p>` },
      "sat-doppler": { label: "DOPPLER · SIM", html: `<div class="screen-row"><span>Uplink nominal</span><b>${escapeHtml(state.satellite.tx)} MHz</b></div><div class="screen-row"><span>Uplink corrected</span><b>Unavailable</b></div><div class="screen-row"><span>Downlink nominal</span><b>${escapeHtml(state.satellite.rx)} MHz</b></div><div class="screen-row"><span>Downlink corrected</span><b>Unavailable</b></div><div class="screen-row"><span>Automatic</span><b>OFF</b></div><p class="screen-home-note">Manual estimate is in the browser form.</p>` },
      settings: { label: "SETTINGS · SIM", html: `<div class="screen-settings"><button data-screen-link="communication" type="button"><span>Radio</span><b>›</b></button><button data-screen-link="receiver" type="button"><span>Receiver / SDR</span><b>›</b></button><button data-screen-link="aprs-setup" type="button"><span>APRS</span><b>›</b></button><button data-screen-link="sat-select" type="button"><span>Satellite</span><b>›</b></button><button type="button" disabled><span>GPS</span><small>Unavailable</small></button><button type="button" disabled><span>Display</span><small>Unavailable</small></button><button type="button" disabled><span>System</span><small>Unavailable</small></button></div><p class="screen-home-note">Browser settings only · no device connected</p>` },
      connection: { label: "WEB MANAGER", html: `<div class="screen-row"><span>CABLE</span><b>NOT CONNECTED</b></div><div class="screen-row"><span>USB / SERIAL</span><b>DISABLED</b></div><div class="screen-row"><span>FLASH</span><b>LOCKED</b></div><div class="screen-highlight">Safety gate active</div>` }
    }[mode];
    byId("radio-screen").classList.toggle("is-startup", mode === "startup");
    byId("screen-mode-label").textContent = screen.label;
    byId("screen-body").innerHTML = screen.html;
    const key = (label, link) => `<button type="button" data-screen-link="${link}">${label}</button>`;
    const action = (label, name) => `<button type="button" data-screen-action="${name}">${label}</button>`;
    const off = (label) => `<button type="button" disabled>${label}</button>`;
    const softkeys = {
      communication: [off("VFO"), key("MR", "memory"), key("SCAN", "scan"), key("MEM", "memory")],
      memory: [selectedMemoryId ? action("PREV", "memory-prev") : off("PREV"), selectedMemoryId ? action("NEXT", "memory-next") : off("NEXT"), selectedMemoryId ? action("TUNE", "memory-tune") : off("TUNE"), key("BACK", "communication")],
      scan: [off("SET"), action("SEEK", "seek"), key("BACK", "communication")],
      receiver: [key("SCOPE", "spectrum"), key("WATER", "waterfall"), key("MEM", "memory"), key("MORE", "decoder")],
      spectrum: [action("SPAN", "spectrum-span"), action("MARK", "spectrum-mark"), action("TUNE", "spectrum-tune"), key("WATER", "waterfall")],
      waterfall: [action("SPAN", "spectrum-span"), off("GAIN"), action(spectrumSnapshot?.running ? "HOLD" : "RUN", "spectrum-toggle"), key("SCOPE", "spectrum")],
      "aprs-radar": [action("ZOOM−", "range-down"), action("VIEW", "orientation"), action("ZOOM+", "range-up"), key("DETAIL", "aprs-station")],
      "aprs-station": [off("MSG"), action("NEXT", "next-station"), key("SETUP", "aprs-setup"), key("RADAR", "aprs-radar")],
      "aprs-setup": [off("SAVE"), off("DEFAULT"), key("RADAR", "aprs-radar")],
      "sat-select": [key("TRACK", "sat-track"), off("PASS"), off("TLE"), key("HOME", "home")],
      "sat-track": [key("LIST", "sat-select"), key("DOPPLER", "sat-doppler"), off("MAP"), key("HOME", "home")],
      "sat-doppler": [off("RESET"), off("MANUAL"), off("APPLY"), key("BACK", "sat-track")],
      settings: [key("HOME", "home"), off("SIM ONLY")],
      decoder: [off("START"), off("SETTINGS"), off("LOG"), key("BACK", "receiver")]
    };
    byId("screen-softkeys").innerHTML = (softkeys[mode] || [key("HOME", "home"), off("SIMULATION"), off("TX OFF")]).join("");
    if (mode === "waterfall" && spectrumSnapshot) {
      const canvas = byId("screen-waterfall"); const ctx = canvas.getContext("2d");
      ctx.fillStyle = "#050d16"; ctx.fillRect(0, 0, canvas.width, canvas.height);
      const rowHeight = canvas.height / 48;
      spectrumSnapshot.rows.forEach((row, y) => row.forEach((sample, x) => {
        ctx.fillStyle = waterfallColor(sample.level);
        ctx.fillRect(x * canvas.width / row.length, y * rowHeight, Math.ceil(canvas.width / row.length), Math.ceil(rowHeight));
      }));
    }
  }

  function renderStationList() {
    const stations = state.aprs.stations;
    byId("station-list").innerHTML = stations.length ? stations.map((station) => `<button class="station-item ${state.radar.selectedStation === station.id ? "selected" : ""}" data-station="${escapeHtml(station.id)}" type="button"><b>${escapeHtml(station.call)} ${station.stale ? "· stale" : ""}</b><span>${station.distance.toFixed(1)} km · ${station.bearing}° · ${station.speed} km/h</span></button>`).join("") : "<p class=\"muted\">No stations. History cleared locally.</p>";
  }

  function renderRadar() {
    const canvas = byId("radar"); const context = canvas.getContext("2d"); const size = canvas.width; const center = size / 2; const radius = size * .43;
    context.clearRect(0, 0, size, size); context.fillStyle = "#061916"; context.fillRect(0, 0, size, size);
    context.strokeStyle = "#285d52"; context.lineWidth = 2;
    for (const ratio of [.25, .5, .75, 1]) { context.beginPath(); context.arc(center, center, radius * ratio, 0, Math.PI * 2); context.stroke(); }
    context.beginPath(); context.moveTo(center - radius, center); context.lineTo(center + radius, center); context.moveTo(center, center - radius); context.lineTo(center, center + radius); context.stroke();
    context.fillStyle = "#a8d8cb"; context.font = "18px sans-serif"; context.textAlign = "center"; context.fillText(state.radar.orientation === "north" ? "N" : "HDG", center, center - radius - 12);
    context.fillStyle = "#c5ed5d"; context.beginPath(); context.arc(center, center, 9, 0, Math.PI * 2); context.fill();
    state.aprs.stations.forEach((station) => {
      const point = radarPoint(station, state.radar.rangeKm, state.radar.orientation); if (!point) return; const x = point.x * size; const y = point.y * size;
      context.strokeStyle = station.stale ? "#8f6b5b" : "#3abca4"; context.lineWidth = 2; context.beginPath();
      let drawing = false; station.trail?.forEach((trail) => { const t = radarPoint({ bearing: trail[0], distance: trail[1] }, state.radar.rangeKm, state.radar.orientation); if (!t) { drawing = false; return; } if (drawing) context.lineTo(t.x * size, t.y * size); else context.moveTo(t.x * size, t.y * size); drawing = true; }); context.stroke();
      context.fillStyle = station.stale ? "#ff9b7d" : "#43e5c4"; context.beginPath(); context.arc(x, y, state.radar.selectedStation === station.id ? 10 : 7, 0, Math.PI * 2); context.fill();
      context.fillStyle = "#e9fff9"; context.font = "15px sans-serif"; context.textAlign = x < center ? "right" : "left"; context.fillText(station.call, x + (x < center ? -11 : 11), y - 10);
    });
  }

  function handleMemorySubmit(event) {
    event.preventDefault();
    const existing = state.memories.find((item) => item.id === editingMemoryId);
    const memory = validateMemory({ ...Object.fromEntries(new FormData(event.currentTarget)), id: editingMemoryId || newMemoryId(), favorite: existing?.favorite });
    if (!memory) { memoryStatus("Memory not saved: use a name up to 18 characters and a frequency from 0.5 to 1300 MHz."); return; }
    try {
      const next = updateMemoryList(state.memories, memory, editingMemoryId);
      if (!storeMemories(next)) return;
      cancelMemoryEdit(); render(); memoryStatus(`Saved ${memory.name} to local simulator memory.`);
    } catch (error) { memoryStatus(error.message); }
  }

  byId("profile-form").addEventListener("submit", (event) => {
    event.preventDefault();
    const input = Object.fromEntries(new FormData(event.currentTarget));
    const profile = validateProfile({ ...input, id: state.activeProfile, use: "Local simulation" });
    if (!profile) { byId("profile-status").textContent = "Profile not saved: check frequency, band, mode and bandwidth."; return; }
    const previous = state.profiles;
    state.profiles = previous.map((item) => item.id === profile.id ? profile : item);
    try { save(); } catch { state.profiles = previous; byId("profile-status").textContent = "Could not save to browser storage; profile was not changed."; return; }
    render(); byId("profile-status").textContent = `Saved profile ${profile.id} locally. No radio was changed.`;
  });

  function handleAprsSubmit(event) {
    event.preventDefault(); const form = event.currentTarget; const data = Object.fromEntries(new FormData(form));
    const next = pickAprs({ ...data, smartBeacon: form.elements.smartBeacon.checked, txEnabled: form.elements.txEnabled.checked, messaging: form.elements.messaging.checked, kiss: form.elements.kiss.checked });
    if (!normaliseFrequency(data.frequency)) { setStatus("APRS setup not saved: enter a valid frequency."); return; }
    state.aprs = { ...state.aprs, ...next }; save(); render(); setStatus("Saved APRS settings locally. No beacon is transmitted.");
  }

  function handleSatelliteSubmit(event) {
    event.preventDefault(); const input = Object.fromEntries(new FormData(event.currentTarget));
    if (!validSatellite(input)) { setStatus("Satellite plan not saved: use a name, valid RX/TX frequencies and mode."); return; }
    state.satellite = { name: input.name.trim().slice(0, 28), rx: normaliseFrequency(input.rx), tx: normaliseFrequency(input.tx), mode: input.mode }; save(); render(); byId("doppler-result").textContent = "Plan changed. Recalculate the estimate."; setStatus("Saved satellite split plan locally. It does not command RF hardware.");
  }

  byId("profiles").addEventListener("click", (event) => { const button = event.target.closest("[data-profile]"); if (!button) return; state.activeProfile = button.dataset.profile; save(); render(); });
  byId("seek-button").addEventListener("click", () => { state.lastSeek = stationsForBand(activeProfile().band); save(); render(); setStatus(`Loaded ${state.lastSeek.length} simulated ${activeProfile().band} receiver results.`); });
  byId("seek-results").addEventListener("click", (event) => {
    const button = event.target.closest("[data-save-seek]"); if (!button) return;
    const entry = state.lastSeek[Number(button.dataset.saveSeek)]; if (!entry) return;
    const memory = validateMemory({ ...entry, id: newMemoryId() });
    try { if (memory && storeMemories(updateMemoryList(state.memories, memory))) { render(); memoryStatus(`Saved ${memory.name} from simulated seek results.`); } }
    catch (error) { memoryStatus(error.message); }
  });
  byId("memory-rows").addEventListener("click", (event) => {
    const tune = event.target.closest("[data-tune-memory]");
    if (tune) { const memory = state.memories.find((item) => item.id === tune.dataset.tuneMemory); if (memory && spectrum?.recall(memory)) setStatus(`Tuned the synthetic receiver to ${memory.name}.`); return; }
    const edit = event.target.closest("[data-edit-memory]");
    if (edit) {
      const memory = state.memories.find((item) => item.id === edit.dataset.editMemory); if (!memory) return;
      editingMemoryId = memory.id; const form = byId("memory-form");
      for (const key of ["name", "frequency", "mode", "zone", "offset", "tone"]) form.elements[key].value = memory[key];
      byId("memory-submit").textContent = "Update memory"; byId("memory-cancel").hidden = false;
      memoryStatus(`Editing ${memory.name}.`); form.elements.name.focus(); return;
    }
    const copy = event.target.closest("[data-copy-memory]");
    if (copy) {
      const source = state.memories.find((item) => item.id === copy.dataset.copyMemory); if (!source) return;
      const memory = { ...source, id: newMemoryId(), name: `${source.name.slice(0, 13)} copy` };
      try { if (storeMemories(updateMemoryList(state.memories, memory))) { render(); memoryStatus(`Copied ${source.name} locally.`); } }
      catch (error) { memoryStatus(error.message); } return;
    }
    const favorite = event.target.closest("[data-favorite-memory]");
    if (favorite) { const next = state.memories.map((memory) => memory.id === favorite.dataset.favoriteMemory ? { ...memory, favorite: !memory.favorite } : memory); if (storeMemories(next)) { render(); memoryStatus("Updated local favorite."); } return; }
    const button = event.target.closest("[data-delete-memory]"); if (!button) return;
    const memory = state.memories.find((item) => item.id === button.dataset.deleteMemory); if (!memory || !window.confirm(`Delete ${memory.name} from browser memory?`)) return;
    if (storeMemories(state.memories.filter((item) => item.id !== memory.id))) { if (editingMemoryId === memory.id) cancelMemoryEdit(); render(); memoryStatus("Deleted one local memory entry."); }
  });
  byId("memory-form").addEventListener("submit", handleMemorySubmit);
  byId("memory-cancel").addEventListener("click", () => { cancelMemoryEdit(); memoryStatus("Channel edit cancelled."); });
  byId("memory-search").addEventListener("input", render);
  byId("aprs-form").addEventListener("submit", handleAprsSubmit);
  byId("satellite-form").addEventListener("submit", handleSatelliteSubmit);
  byId("geometry-form").addEventListener("submit", (event) => {
    event.preventDefault();
    const form = event.currentTarget.elements;
    try {
      const result = stationGeometry({ lat: form.fromLat.valueAsNumber, lon: form.fromLon.valueAsNumber }, { lat: form.toLat.valueAsNumber, lon: form.toLon.valueAsNumber });
      byId("geometry-result").textContent = `Distance ${result.distanceKm.toFixed(2)} km · Initial bearing ${result.bearingDeg === null ? "unavailable" : `${result.bearingDeg.toFixed(1)}°`}. Spherical Earth approximation.`;
    } catch (error) { byId("geometry-result").textContent = error.message; }
  });
  byId("doppler-form").addEventListener("submit", (event) => {
    event.preventDefault();
    try {
      const result = dopplerEstimate(Number(state.satellite.rx) * 1e6, Number(state.satellite.tx) * 1e6, event.currentTarget.elements.speed.valueAsNumber);
      byId("doppler-result").textContent = `Estimated RX ${(result.rxHz / 1e6).toFixed(6)} MHz (${result.rxOffsetHz.toFixed(0)} Hz); TX ${(result.txHz / 1e6).toFixed(6)} MHz (${result.txOffsetHz.toFixed(0)} Hz).`;
    } catch (error) { byId("doppler-result").textContent = error.message; }
  });
  byId("radar-range").addEventListener("change", (event) => { state.radar.rangeKm = Number(event.target.value); save(); render(); });
  byId("radar-orientation").addEventListener("change", (event) => { state.radar.orientation = event.target.value; save(); render(); });
  byId("station-list").addEventListener("click", (event) => { const item = event.target.closest("[data-station]"); if (!item) return; state.radar.selectedStation = item.dataset.station; save(); render(); });
  byId("clear-stations").addEventListener("click", () => { state.aprs.stations = []; state.radar.selectedStation = ""; save(); render(); setStatus("Cleared local APRS station history."); });
  document.querySelectorAll("[data-screen-mode]").forEach((button) => button.addEventListener("click", () => { state.screenMode = button.dataset.screenMode; save(); renderScreen(); }));
  byId("radio-screen").addEventListener("click", (event) => {
    const link = event.target.closest("[data-screen-link]");
    if (link && SCREEN_MODES.includes(link.dataset.screenLink)) { state.screenMode = link.dataset.screenLink; save(); renderScreen(); return; }
    const button = event.target.closest("[data-screen-action]"); if (!button) return;
    switch (button.dataset.screenAction) {
      case "memory-prev": selectedMemoryId = stepMemorySelection(state.memories, selectedMemoryId, -1); renderScreen(); return;
      case "memory-next": selectedMemoryId = stepMemorySelection(state.memories, selectedMemoryId, 1); renderScreen(); return;
      case "memory-tune": {
        const memory = state.memories.find((item) => item.id === selectedMemoryId);
        if (!memory || !spectrum) return;
        const profile = validateProfile({ ...activeProfile(), frequency: memory.frequency, mode: memory.mode });
        if (!profile) { setStatus("Channel cannot be recalled in this simulator."); return; }
        const oldProfiles = state.profiles, oldMode = state.screenMode;
        state.profiles = state.profiles.map((item) => item.id === profile.id ? profile : item);
        state.screenMode = "communication";
        try { save(); } catch { state.profiles = oldProfiles; state.screenMode = oldMode; setStatus("Could not save the simulated profile; no channel was recalled."); return; }
        spectrum.recall(memory); render(); setStatus(`Recalled ${memory.name} on simulator profile ${profile.id}.`); return;
      }
      case "range-down": state.radar.rangeKm = nextRadarRange(state.radar.rangeKm, -1); break;
      case "range-up": state.radar.rangeKm = nextRadarRange(state.radar.rangeKm, 1); break;
      case "orientation": state.radar.orientation = state.radar.orientation === "north" ? "heading" : "north"; break;
      case "next-station": state.radar.selectedStation = nextStationId(state.aprs.stations, state.radar.selectedStation); break;
      case "seek": byId("seek-button").click(); return;
      case "spectrum-span": {
        const control = byId("spectrum-span"); const index = SPANS_HZ.indexOf(Number(control.value));
        control.value = String(SPANS_HZ[(index + 1) % SPANS_HZ.length]); control.dispatchEvent(new Event("change")); return;
      }
      case "spectrum-mark": byId("spectrum-next").click(); return;
      case "spectrum-tune": byId("spectrum-tune-marker").click(); return;
      case "spectrum-toggle": byId("spectrum-run").click(); return;
      default: return;
    }
    save(); render();
  });
  byId("export-button").addEventListener("click", () => { const blob = new Blob([JSON.stringify(state, null, 2)], { type: "application/json" }); const url = URL.createObjectURL(blob); const link = document.createElement("a"); link.href = url; link.download = "zlink-rt950pro-simulator-backup.json"; link.click(); URL.revokeObjectURL(url); setStatus("Exported simulator JSON. Keep it somewhere safe."); });
  byId("import-file").addEventListener("change", async (event) => {
    const file = event.target.files?.[0]; if (!file) return;
    try {
      if (file.size > 1024 * 1024) throw new Error("Backup is larger than 1 MiB.");
      const restored = parseBackup(JSON.parse(await file.text()));
      if (!window.confirm("Replace the current browser-local simulator data with this backup? Export your current data first if you want to keep it.")) {
        setStatus("Import cancelled; current data was not changed.");
      } else {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(restored));
        state = restored; cancelMemoryEdit(); render(); setStatus("Imported local simulator JSON.");
      }
    } catch (error) { setStatus(`Import failed; current data was not changed. ${error.message}`); }
    event.target.value = "";
  });
  byId("reset-button").addEventListener("click", () => { if (!window.confirm("Reset only the browser-local Z-Link simulator data?")) return; state = createInitialState(); save(); cancelMemoryEdit(); render(); setStatus("Reset browser-local simulator data."); });
  spectrum = mountSpectrum({
    saveMemory: (input) => {
      if (state.memories.length >= 128) return false;
      let id; do { id = `sim-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`; } while (state.memories.some((memory) => memory.id === id));
      const memory = validateMemory({ ...input, id });
      if (!memory) return false;
      const previous = state.memories;
      state.memories = [...previous, memory];
      try { save(); } catch { state.memories = previous; return false; }
      render(); setStatus(`Saved ${memory.name} to local simulator memory.`); return true;
    },
    onUpdate: (value) => { spectrumSnapshot = value; if (["spectrum", "waterfall"].includes(state.screenMode)) renderScreen(); }
  });
  mountAudioLab();
  render();
}

if (typeof document !== "undefined") boot();
