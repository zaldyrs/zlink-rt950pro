import assert from "node:assert/strict";
import test from "node:test";
import { createInitialState, firmwareGate, normaliseFrequency, radarPoint, stationsForBand, validateMemory } from "../web-manager/app.js";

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
  assert.deepEqual({ ...memory, id: "generated" }, { id: "generated", name: "Test channel", frequency: "439.90000", mode: "FM", zone: "Local", offset: "-5.00000", tone: "" });
  assert.equal(validateMemory({ name: "", frequency: "145.5" }), null);
});

test("radar plot stays within its drawable field and responds to heading mode", () => {
  const station = { bearing: 90, distance: 5 };
  const north = radarPoint(station, 10, "north");
  const heading = radarPoint(station, 10, "heading");
  assert.ok(north.x > .5 && north.x < .94 && north.y > .49 && north.y < .51);
  assert.notDeepEqual(north, heading);
});

test("seek catalog returns independent result sets", () => {
  const first = stationsForBand("VHF"); const second = stationsForBand("VHF");
  first[0].name = "Changed";
  assert.equal(second[0].name, "Local calling");
  assert.equal(stationsForBand("unknown").length, 3);
});
