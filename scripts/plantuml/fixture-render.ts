import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { listPlantUmlFixtures } from "./fixture-list";

interface CliOptions {
  fixtures: string;
  output: string;
  renderer: string;
}

const options = parseOptions(process.argv.slice(2));
fs.mkdirSync(path.dirname(options.output), { recursive: true });
fs.mkdirSync(options.output);

for (const fileName of listPlantUmlFixtures(options.fixtures)) {
  const output = path.join(options.output, `${path.basename(fileName, path.extname(fileName))}.svg`);
  const result = spawnSync(
    options.renderer,
    ["plantuml", "render", "--input", path.join(options.fixtures, fileName), "--output", output],
    { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] },
  );
  if (result.error || result.status !== 0 || !fs.existsSync(output)) {
    const detail = result.error?.message ?? String(result.stderr).trim();
    throw new Error(`PlantUML fixture render failed: ${fileName}${detail ? `\n${detail}` : ""}`);
  }
  console.log(`rendered PlantUML fixture: ${fileName}`);
}

function parseOptions(argv: string[]): CliOptions {
  return {
    fixtures: path.resolve(value(argv, "--fixtures", "tests/fixtures/plantuml/official")),
    output: path.resolve(value(argv, "--output", "tmp/krr-plantuml-rendered")),
    renderer: value(argv, "--renderer", process.env.KRR_PLANTUML_RENDERER ?? "krr"),
  };
}

function value(argv: string[], name: string, fallback: string): string {
  const index = argv.indexOf(name);
  return index >= 0 ? (argv[index + 1] ?? fallback) : fallback;
}
