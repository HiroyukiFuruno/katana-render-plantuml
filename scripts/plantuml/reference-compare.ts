import fs from "node:fs";
import path from "node:path";
import {
  CliOptions,
  type CliParsedOptions,
  CropRect,
} from "katana-render-validation/reference-score/reference_compare_options";
import { MagickOps } from "katana-render-validation/reference-score/reference_image_ops";
import type { ReferencePair } from "katana-render-validation/reference-score/reference_pair";
import {
  ReferenceCompareReport,
  ReferenceCompareReportLabels,
} from "katana-render-validation/reference-score/reference_report";
import {
  ReferenceScorer,
  ReferenceScores,
  type ReferenceScorePolicy,
} from "katana-render-validation/reference-score/reference_score";
import { plantUmlFixtureSlugs } from "./fixture-list";

class PlantUmlReferenceScorePolicy implements ReferenceScorePolicy {
  constructor(private readonly minScore: number) {}

  thresholdFor(slug: string) {
    return { slug, minScore: this.minScore, reason: "" };
  }
}

function pngSlugs(directory: string, role: string): string[] {
  const slugs = fs
    .readdirSync(directory)
    .filter((fileName) => fileName.endsWith(".png"))
    .map((fileName) => path.basename(fileName, ".png"))
    .sort();
  if (slugs.length === 0) {
    throw new Error(`PlantUML ${role} PNG inventory is empty: ${directory}`);
  }
  return slugs;
}

function requireExactPlantUmlInventory(
  fixturesDir: string,
  officialDir: string,
  katanaDir: string,
): string[] {
  const expected = plantUmlFixtureSlugs(fixturesDir);
  if (expected.length === 0) {
    throw new Error(`PlantUML fixture source inventory is empty: ${fixturesDir}`);
  }
  const official = pngSlugs(officialDir, "official");
  const katana = pngSlugs(katanaDir, "candidate");
  const expectedJson = JSON.stringify(expected);
  if (JSON.stringify(official) !== expectedJson) {
    throw new Error(
      `PlantUML official PNG inventory mismatch; expected=${expected.join(",")}; actual=${official.join(",")}`,
    );
  }
  if (JSON.stringify(katana) !== expectedJson) {
    throw new Error(
      `PlantUML candidate PNG inventory mismatch; expected=${expected.join(",")}; actual=${katana.join(",")}`,
    );
  }
  return expected;
}

function buildPlantUmlPairs(options: CliParsedOptions): ReferencePair[] {
  const fixturesDir = options.fixturesDir ?? path.dirname(options.officialDir);
  const slugs = requireExactPlantUmlInventory(
    fixturesDir,
    options.officialDir,
    options.katanaDir,
  );
  return slugs.map((slug) => {
    const officialPath = path.join(options.officialDir, `${slug}.png`);
    const katanaPath = path.join(options.katanaDir, `${slug}.png`);
    return {
      slug,
      officialPath,
      katanaPath,
      // PlantUMLのcatalogはSVG pair artifactを持たず、共有採点器はPNG pathだけを消費する。
      officialSvgPath: officialPath,
      katanaSvgPath: katanaPath,
    };
  });
}

const PlantUmlCliOptions = {
  parse(argv: string[]): CliParsedOptions {
    return {
      officialDir: path.resolve(
        CliOptions.get(argv, "--official", "tests/fixtures/plantuml/official/official-dark"),
      ),
      katanaDir: path.resolve(
        CliOptions.get(argv, "--katana", "tmp/krr-plantuml/rendered-browser"),
      ),
      fixturesDir: path.resolve(
        CliOptions.get(
          argv,
          "--fixtures",
          path.dirname(
            CliOptions.get(argv, "--official", "tests/fixtures/plantuml/official/official-dark"),
          ),
        ),
      ),
      outputDir: path.resolve(CliOptions.get(argv, "--output", "tmp/krr-plantuml/comparison")),
      katanaCrop: CropRect.parseOptional(CliOptions.get(argv, "--katana-crop", "none")),
      baselineScoresPath: null,
      minScore: CliOptions.number(argv, "--min-score", 100),
      theme: "dark",
    };
  },
};

class PlantUmlReferenceCompare {
  constructor(private options: CliParsedOptions) {}

  run() {
    const pairs = buildPlantUmlPairs(this.options);
    const magick = new MagickOps(this.options.outputDir, this.options.katanaCrop, "dark");
    magick.prepare();

    const normalized = pairs.map((pair) => magick.renderPair(pair));
    const scores = new ReferenceScorer(
      magick,
      new PlantUmlReferenceScorePolicy(this.options.minScore),
    ).score(normalized);
    const contactSheet = magick.renderContactSheet(normalized.map((it) => it.pairImagePath));

    new ReferenceCompareReport(
      this.options.outputDir,
      ReferenceCompareReportLabels.plantuml(),
    ).write(pairs, scores, contactSheet);
    this.printSummary(scores, contactSheet);
    process.exitCode = scores.every((score) => score.passed) ? 0 : 1;
  }

  private printSummary(scores: ReturnType<ReferenceScorer["score"]>, contactSheet: string) {
    console.log(`pairs: ${scores.length}`);
    console.log(`minimum score: ${ReferenceScores.minimum(scores).toFixed(2)}`);
    console.log(`contact: ${contactSheet}`);
  }
}

new PlantUmlReferenceCompare(PlantUmlCliOptions.parse(process.argv.slice(2))).run();
