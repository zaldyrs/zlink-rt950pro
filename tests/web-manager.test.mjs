import assert from "node:assert/strict";
import test from "node:test";
import { createInitialState, firmwareGate, normaliseFrequency, parseBackup, radarPoint, stationsForBand, updateMemoryList, validateMemory, validateProfile } from "../web-manager/app.js";

test("initial state is safe and starts with an A profile", () => {
  const state = createInitialState();
  assert.equal(state.activeProfile, "A");
  assert.equal(state.aprs.txEnabled, false);
  assert.equal(firmwareGate().enabled, false);
});

test("frequencies are bounded and normalized to five decimals", () => {
  assert.equal(normaliseFrequency("145.5"), "145.50000");
  assert.equal(normaliseFrequency("0.49"), null);
  assert.equal(normaliseFrequency("invalid"), null);
  assert.equal(normaliseFrequency("1300.1"), null);
});

test("memory accepts normalized safe fields and rejects incomplete input", () => {
  const memory = validateMemory({ name: " Test   channel ", frequency: "439.9", mode: "FM", offset: "-5" });
  assert.match(memory.id, /^mem-/);
  assert.deepEqual({ ...memory, id: "generated" }, { id: "generated", name: "Test channel", frequency: "439.90000", mode: "FM", zone: "Local", offset: "-5.00000", tone: "", favorite: false });
  assert.equal(validateMemory({ name: "", frequency: "145.5" }), null);
});

test("channel edit preserves other entries and full stores reject additions", () => {
  const original = createInitialState().memories;
  const edited = { ...original[0], frequency: "146.52000", favorite: true };
  const updated = updateMemoryList(original, edited, edited.id);
  assert.equal(updated[0].frequency, "146.52000");
  assert.deepEqual(updated[1], original[1]);
  assert.equal(original[0].frequency, "145.50000");
  assert.throws(() => updateMemoryList(original, edited), /Duplicate/);
  assert.throws(() => updateMemoryList(original, edited, "missing"), /not found/);
  const full = Array.from({ length: 128 }, (_, id) => ({ ...original[0], id: `channel-${id}` }));
  assert.throws(() => updateMemoryList(full, { ...edited, id: "new" }), /128/);
  assert.equal(updateMemoryList(full, { ...full[0], name: "Updated" }, full[0].id).length, 128);
});

test("radar plot stays within its drawable field and responds to heading mode", () => {
  const station = { bearing: 90, distance: 5 };
  const north = radarPoint(station, 10, "north");
  const heading = radarPoint(station, 10, "heading");
  assert.ok(north.x > .5 && north.x < .94 && north.y > .49 && north.y < .51);
  assert.notDeepEqual(north, heading);
  assert.equal(radarPoint({ bearing: 90, distance: 11 }, 10, "north"), null);
  assert.equal(radarPoint({ bearing: 360, distance: 1 }, 10, "north"), null);
  assert.equal(radarPoint(station, 0, "north"), null);
});

test("seek catalog returns independent result sets", () => {
  const first = stationsForBand("VHF"); const second = stationsForBand("VHF");
  first[0].name = "Changed";
  assert.equal(second[0].name, "Local calling");
  assert.equal(stationsForBand("unknown").length, 3);
});

test("version 2 simulator backup round-trips independent profiles and saved settings", () => {
  const original = createInitialState();
  original.activeProfile = "C";
  original.memories = original.memories.map((memory) => ({ ...memory, favorite: false }));
  original.aprs.callsign = "TEST";
  original.satellite.tx = "145.12345";
  original.profiles[1] = validateProfile({ ...original.profiles[1], frequency: "433.12345", mode: "AM", use: "Local simulation" });
  const restored = parseBackup(JSON.parse(JSON.stringify(original)));
  assert.equal(restored.activeProfile, "C");
  assert.equal(restored.aprs.callsign, "TEST");
  assert.deepEqual(restored.memories, original.memories);
  assert.deepEqual(restored.aprs.stations, original.aprs.stations);
  assert.equal(restored.satellite.tx, "145.12345");
  assert.equal(restored.profiles[1].frequency, "433.12345");
  assert.equal(restored.profiles[1].mode, "AM");
  assert.equal(restored.profiles[0].frequency, "145.50000");
  assert.equal(restored.profiles[2].frequency, "101.70000");
});

test("legacy v1 backups migrate to independent default profiles without losing data", () => {
  const legacy = createInitialState();
  legacy.version = 1;
  delete legacy.profiles;
  legacy.aprs.callsign = "TEST";
  legacy.memories[0].name = "My channel";
  const restored = parseBackup(legacy);
  assert.equal(restored.version, 2);
  assert.deepEqual(restored.profiles.map((profile) => profile.id), ["A", "B", "C"]);
  assert.equal(restored.memories[0].name, "My channel");
  assert.equal(restored.aprs.callsign, "TEST");
  restored.profiles[0].frequency = "123.00000";
  assert.equal(createInitialState().profiles[0].frequency, "145.50000");
});

test("profile imports require three unique complete valid profiles", () => {
  const missing = createInitialState();
  delete missing.profiles;
  assert.throws(() => parseBackup(missing), /profiles/);
  const duplicate = createInitialState();
  duplicate.profiles[1] = { ...duplicate.profiles[0] };
  assert.throws(() => parseBackup(duplicate), /profiles/);
  const invalid = createInitialState();
  invalid.profiles[1].frequency = "bad";
  assert.throws(() => parseBackup(invalid), /profiles/);
  assert.equal(validateProfile({ ...createInitialState().profiles[0], mode: "TX" }), null);
});

test("invalid backups are rejected instead of being replaced by defaults", () => {
  assert.throws(() => parseBackup({ version: 999 }));
  const badStation = createInitialState();
  badStation.aprs.stations[0].distance = "2.4";
  assert.throws(() => parseBackup(badStation), /station/);
  const duplicate = createInitialState();
  duplicate.memories.push({ ...duplicate.memories[0] });
  assert.throws(() => parseBackup(duplicate), /channel/);
  const badAprs = createInitialState();
  badAprs.aprs.frequency = "bad";
  assert.throws(() => parseBackup(badAprs), /APRS/);
});

test("older memories remain readable and WFM favorites survive export", () => {
  const state = createInitialState();
  state.memories.push(validateMemory({ id: "wfm", name: "FM radio", frequency: "101.7", mode: "WFM", favorite: true }));
  const restored = parseBackup(JSON.parse(JSON.stringify(state)));
  assert.equal(restored.memories[0].favorite, false);
  assert.equal(restored.memories.at(-1).mode, "WFM");
  assert.equal(restored.memories.at(-1).favorite, true);
});
