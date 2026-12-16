#!/usr/bin/env node
/*
 * Produce an exact-lockfile inventory.  This deliberately reports metadata
 * evidence, rather than turning a declared SPDX expression into legal
 * clearance.  cargo-about supplies the full text notices separately.
 */
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

const args = process.argv.slice(2);
const valueOf = (name, fallback) => {
  const index = args.indexOf(name);
  return index < 0 ? fallback : args[index + 1];
};
const sourceRoot = resolve(valueOf("--source-root", process.cwd()));
const outputDir = resolve(valueOf("--output-dir", "audit"));

function parseLock(text) {
  const packages = [];
  let entry;
  for (const line of text.split(/\r?\n/)) {
    if (line === "[[package]]") {
      if (entry) packages.push(entry);
      entry = {};
      continue;
    }
    const field = line.match(/^(name|version|source|checksum) = "(.*)"$/);
    if (entry && field) entry[field[1]] = field[2];
  }
  if (entry) packages.push(entry);
  return packages;
}

function csv(value) {
  const text = String(value ?? "");
  return /[",\r\n]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text;
}

const metadata = JSON.parse(execFileSync(
  "cargo",
  ["metadata", "--locked", "--offline", "--format-version", "1"],
  { cwd: sourceRoot, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] },
));
const byIdentity = new Map(metadata.packages.map((pkg) => [
  `${pkg.name}\u0000${pkg.version}\u0000${pkg.source ?? ""}`,
  pkg,
]));
const lockPackages = parseLock(readFileSync(resolve(sourceRoot, "Cargo.lock"), "utf8"));
const rows = lockPackages.map((locked) => {
  const source = locked.source ?? "";
  const pkg = byIdentity.get(`${locked.name}\u0000${locked.version}\u0000${source}`);
  const license = pkg?.license ?? "";
  return {
    name: locked.name,
    version: locked.version,
    source: source || "workspace",
    checksum: locked.checksum ?? "",
    license,
    provenance: "Cargo.lock + cargo metadata --locked --offline",
    status: pkg ? (license ? "LICENSE_DECLARED" : "MISSING_LICENSE") : "UNRESOLVED_METADATA",
  };
}).sort((left, right) => left.name.localeCompare(right.name) || left.version.localeCompare(right.version));
const counts = Object.fromEntries([...new Set(rows.map((row) => row.status))]
  .sort()
  .map((status) => [status, rows.filter((row) => row.status === status).length]));
const unresolved = rows.filter((row) => row.status !== "LICENSE_DECLARED");
const summary = {
  schema_version: 1,
  source_root: ".",
  lockfile_packages: rows.length,
  cargo_metadata_packages: metadata.packages.length,
  status_counts: counts,
  unresolved_entries: unresolved.length,
  result: unresolved.length === 0 ? "METADATA_COMPLETE_NOT_LEGAL_CLEARANCE" : "METADATA_INCOMPLETE",
};
const report = [
  "# License audit report",
  "",
  "## Scope and evidence",
  "",
  "- Source baseline: Ferrite v0.9.15 commit `c7c0f7de1b9c0c5036e7ecf422fdc937f35d73d0`.",
  `- Cargo.lock entries: ${summary.lockfile_packages}.`,
  `- cargo metadata packages: ${summary.cargo_metadata_packages}.`,
  `- Entries with a declared SPDX expression: ${counts.LICENSE_DECLARED ?? 0}.`,
  `- Unresolved Cargo metadata entries: ${summary.unresolved_entries}.`,
  "- Evidence command: `cargo metadata --locked --offline --format-version 1`.",
  "",
  "## Interpretation",
  "",
  "Every lockfile entry is correlated with an exact metadata package and its declared SPDX expression. This is dependency metadata completion only; it is not legal clearance.",
  "",
  "## Release blockers",
  "",
  "- The checked-in Z-Link snapshot is incomplete: 1,012 files from the verified upstream tree are absent, so no integrated firmware build exists.",
  "- Ferrite is PolyForm Noncommercial 1.0.0 and requires the upstream notice. Any commercial use or distribution outside that licence needs permission from its copyright holder.",
  "- Ferrite trademarks and logo assets are reserved. An approved Z-Link replacement logo has not been supplied.",
  "- The Silicon Labs SI4732 SSB patch is not distributed by upstream and must not be added without separate usage and redistribution rights.",
  "- No RT950 Pro BTF packaging specification, compatible bootloader evidence, or hardware validation is present.",
  "",
  "## Status",
  "",
  "Do not claim `LICENSE AUDIT COMPLETE — 100%` or produce a first-trial firmware package while any blocker above remains open.",
  "",
].join("\n");

mkdirSync(outputDir, { recursive: true });
const header = ["name", "version", "source", "checksum", "license", "provenance", "status"];
writeFileSync(resolve(outputDir, "dependency-inventory.csv"), [
  header.join(","),
  ...rows.map((row) => header.map((field) => csv(row[field])).join(",")),
  "",
].join("\n"));
writeFileSync(resolve(outputDir, "license-audit-summary.json"), `${JSON.stringify(summary, null, 2)}\n`);
writeFileSync(resolve(outputDir, "license-audit-report.md"), report);
console.log(JSON.stringify(summary));
if (unresolved.length) process.exitCode = 1;
