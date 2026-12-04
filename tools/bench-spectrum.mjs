// Browser-model computation only: no display, radio, or RF measurements.
import { performance } from "node:perf_hooks";
import { makeSyntheticSweep } from "../web-manager/spectrum.js";

const warmup = 100;
const iterations = 2_000;
let checksum = 0;
for (let i = 0; i < warmup; i++) checksum += makeSyntheticSweep(145_500_000, 500_000, i)[50].level;
const start = performance.now();
for (let i = 0; i < iterations; i++) checksum += makeSyntheticSweep(145_500_000, 500_000, i)[50].level;
const elapsedMs = performance.now() - start;
console.log(JSON.stringify({ kind: "synthetic-generator-only", node: process.version, platform: process.platform, architecture: process.arch, bins: 101, iterations, elapsedMs: Number(elapsedMs.toFixed(2)), meanMsPerSweep: Number((elapsedMs / iterations).toFixed(4)), checksum }));
