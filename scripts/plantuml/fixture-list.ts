import fs from "node:fs";

export function listPlantUmlFixtures(directory: string): string[] {
  return fs
    .readdirSync(directory)
    .filter((fileName) => fileName !== "README.md")
    .filter((fileName) => fileName.endsWith(".puml") || fileName.endsWith(".md"))
    .sort();
}

export function plantUmlFixtureSlugs(directory: string): string[] {
  return listPlantUmlFixtures(directory).map((fileName) =>
    fileName.slice(0, fileName.lastIndexOf(".")),
  );
}
