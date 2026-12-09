import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { listPlantUmlFixtures } from "./fixture-list";

interface ReferenceProvenance {
  plantuml: { version: string; sha256: string };
  rasterizer: { portedSourceSha256: string };
  fixtures: Array<{ slug: string; inputSha256: string; officialPngSha256: string }>;
}

function sha256(filePath: string): string {
  return createHash("sha256").update(fs.readFileSync(filePath)).digest("hex");
}

function requireHash(filePath: string, expected: string) {
  if (!/^[a-f0-9]{64}$/.test(expected) || sha256(filePath) !== expected) {
    throw new Error(`PlantUML reference provenance mismatch: ${filePath}`);
  }
}

const [fixtures, reference, version, jarSha256] = process.argv.slice(2);
if (!fixtures || !reference || !version || !jarSha256) {
  throw new Error("Expected fixture directory, reference directory, JAR version, and JAR SHA-256");
}
const provenance = JSON.parse(
  fs.readFileSync(path.join(reference, "provenance.json"), "utf8"),
) as ReferenceProvenance;
if (provenance.plantuml.version !== version || provenance.plantuml.sha256 !== jarSha256) {
  throw new Error("PlantUML reference provenance does not match the pinned JAR");
}
const rasterizer = fileURLToPath(
  import.meta.resolve("katana-render-validation/browser-legacy/rasterize-svg-dir"),
);
requireHash(rasterizer, provenance.rasterizer.portedSourceSha256);
const inputs = listPlantUmlFixtures(fixtures);
const sourceFiles = new Map(
  inputs.map((input) => [path.basename(input, path.extname(input)), input]),
);
if (sourceFiles.size !== inputs.length) {
  throw new Error("PlantUML fixture names must be unique");
}
const remaining = new Set(sourceFiles.keys());
for (const fixture of provenance.fixtures) {
  const input = sourceFiles.get(fixture.slug);
  if (!input || !remaining.delete(fixture.slug)) {
    throw new Error(`Unexpected PlantUML reference: ${fixture.slug}`);
  }
  requireHash(path.join(fixtures, input), fixture.inputSha256);
  requireHash(path.join(reference, `${fixture.slug}.png`), fixture.officialPngSha256);
}
if (remaining.size > 0) {
  throw new Error(`Missing PlantUML reference provenance: ${[...remaining].join(", ")}`);
}
