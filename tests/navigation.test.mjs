import test from "node:test";
import assert from "node:assert/strict";
import { stationGeometry, dopplerEstimate } from "../web-manager/navigation.js";

test("geodesic calculations handle cardinal, antimeridian and unavailable bearings", () => {
  const east = stationGeometry({lat: 0, lon: 0}, {lat: 0, lon: 1});
  assert.ok(Math.abs(east.distanceKm - 111.195) < 0.01);
  assert.ok(Math.abs(east.bearingDeg - 90) < 1e-9);
  const across = stationGeometry({lat: 0, lon: 179}, {lat: 0, lon: -179});
  assert.ok(Math.abs(across.distanceKm - 222.39) < 0.02);
  assert.ok(Math.abs(across.bearingDeg - 90) < 1e-9);
  assert.equal(stationGeometry({lat: 0, lon: 0}, {lat: 0, lon: 0}).bearingDeg, null);
  assert.equal(stationGeometry({lat: 0, lon: 0}, {lat: 0, lon: 180}).bearingDeg, null);
  assert.throws(() => stationGeometry({lat: 91, lon: 0}, {lat: 0, lon: 0}), RangeError);
  assert.throws(() => stationGeometry({lat: NaN, lon: 0}, {lat: 0, lon: 0}), RangeError);
});

test("manual Doppler estimate changes RX and TX in opposite directions", () => {
  const down = 436_000_000, up = 145_000_000;
  const atRest = dopplerEstimate(down, up, 0);
  assert.equal(atRest.rxHz, down); assert.equal(atRest.txHz, up);
  const receding = dopplerEstimate(down, up, 7500);
  assert.ok(Math.abs(receding.rxOffsetHz + 10907.55) < 0.1);
  assert.ok(Math.abs(receding.txOffsetHz - 3627.51) < 0.1);
  const approaching = dopplerEstimate(down, up, -7500);
  assert.ok(approaching.rxHz > down && approaching.txHz < up);
  assert.throws(() => dopplerEstimate(down, up, 20001), RangeError);
  assert.throws(() => dopplerEstimate(0, up, 0), RangeError);
});
