import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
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

const [fixtures, reference, version, jarSha256, mode, jar, officialSvg] = process.argv.slice(2);
if (!fixtures || !reference || !version || !jarSha256) {
  throw new Error("Expected fixture directory, reference directory, JAR version, and JAR SHA-256");
}
const rasterizer = fileURLToPath(
  import.meta.resolve("katana-render-validation/browser-legacy/rasterize-svg-dir"),
);
const inputs = listPlantUmlFixtures(fixtures);
const sourceFiles = new Map(
  inputs.map((input) => [path.basename(input, path.extname(input)), input]),
);
if (sourceFiles.size !== inputs.length) {
  throw new Error("PlantUML fixture names must be unique");
}
const receiptPath = path.join(reference, "provenance.json");
if (mode !== undefined) {
  if (mode !== "--record-from" || !jar || !officialSvg) {
    throw new Error("Expected --record-from, verified JAR, and official SVG directory");
  }
  requireHash(jar, jarSha256);
  const receipt = {
    plantuml: { version, sha256: jarSha256 },
    platform: { system: process.platform, arch: process.arch },
    javaVersion: execFileSync("java", ["--version"], { encoding: "utf8" }).split("\n")[0],
    rasterizer: { portedSourceSha256: sha256(rasterizer), theme: "dark" },
    fixtures: [...sourceFiles].map(([slug, input]) => ({
      slug,
      inputSha256: sha256(path.join(fixtures, input)),
      officialSvgSha256: sha256(path.join(officialSvg, `${slug}.svg`)),
      officialPngSha256: sha256(path.join(reference, `${slug}.png`)),
    })),
  };
  fs.writeFileSync(receiptPath, JSON.stringify(receipt, null, 2) + "\n", { flag: "wx" });
}
const provenance = JSON.parse(fs.readFileSync(receiptPath, "utf8")) as ReferenceProvenance;
if (provenance.plantuml.version !== version || provenance.plantuml.sha256 !== jarSha256) {
  throw new Error("PlantUML reference provenance does not match the pinned JAR");
}
requireHash(rasterizer, provenance.rasterizer.portedSourceSha256);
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
