import test from "node:test";
import assert from "node:assert/strict";
import { nextRadarRange, nextStationId, radarMarkers, memoryScreen, stepMemorySelection, SCREEN_MODES } from "../web-manager/screen-model.js";

test("radar range steps clamp at both ends", () => {
  assert.equal(nextRadarRange(0.5, -1), 0.5);
  assert.equal(nextRadarRange(0.5, 1), 1);
  assert.equal(nextRadarRange(100, 1), 100);
  assert.throws(() => nextRadarRange(3, 1), RangeError);
});

test("radar marks only stations in range and applies the simulated heading", () => {
  const stations = [{ id: "north", distance: 5, bearing: 0 }, { id: "far", distance: 11, bearing: 90 }];
  const north = radarMarkers(stations, 10, "north");
  assert.equal(north.length, 1);
  assert.equal(north[0].id, "north");
  assert.ok(Math.abs(north[0].x - 106) < 1e-9 && Math.abs(north[0].y - 48) < 1e-9);
  assert.notDeepEqual(radarMarkers(stations, 10, "heading"), north);
});

test("station selection cycles and handles missing or empty selections", () => {
  const stations = [{ id: "a" }, { id: "b" }];
  assert.equal(nextStationId(stations, "missing"), "a");
  assert.equal(nextStationId(stations, "a"), "b");
  assert.equal(nextStationId(stations, "b"), "a");
  assert.equal(nextStationId([], "a"), "");
  assert.ok(SCREEN_MODES.includes("aprs-radar") && SCREEN_MODES.includes("sat-track"));
});

test("memory selection pages through all channels, wraps, and recovers after deletion", () => {
  const memories = Array.from({length: 8}, (_, i) => ({id: `m${i}`}));
  assert.deepEqual(memoryScreen([], "m0"), {selectedId: "", start: 0, rows: []});
  assert.equal(stepMemorySelection([], "", 1), "");
  assert.equal(memoryScreen(memories, "deleted").selectedId, "m0");
  assert.equal(memoryScreen(memories, "m6").start, 6);
  assert.deepEqual(memoryScreen(memories, "m6").rows.map((m) => m.id), ["m6", "m7"]);
  assert.equal(stepMemorySelection(memories, "m5", 1), "m6");
  assert.equal(stepMemorySelection(memories, "m7", 1), "m0");
  assert.equal(stepMemorySelection(memories, "m0", -1), "m7");
  assert.throws(() => stepMemorySelection(memories, "m0", 0), RangeError);
});
