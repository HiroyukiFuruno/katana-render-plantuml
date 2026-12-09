set shell := ["bash", "-uc"]

CARGO := "cargo"
FIXTURES := "tests/fixtures/plantuml/official"

PLANTUML_JAR_VERSION := "1.2026.10"
PLANTUML_REFERENCE := FIXTURES + "/official-dark-v" + PLANTUML_JAR_VERSION
PLANTUML_JAR_CHECKSUM := "fb9e2711a860400317106bcbeb37f57595e7d1803af3b9d7892241fa3d2bddb8"
PLANTUML_MAVEN_ROOT := "https://repo.maven.apache.org/maven2/net/sourceforge/plantuml/plantuml-lgpl"
PLANTUML_MAVEN_FALLBACK_ROOT := "https://maven-central.storage-download.googleapis.com/maven2/net/sourceforge/plantuml/plantuml-lgpl"
PLANTUML_CACHE_DIR := env_var_or_default("KRR_PLANTUML_CACHE_DIR", `bash scripts/plantuml/cache-dir.sh`)
PLANTUML_CACHE_JAR := PLANTUML_CACHE_DIR + "/" + PLANTUML_JAR_VERSION + "/plantuml.jar"

plantuml-install version=PLANTUML_JAR_VERSION output=PLANTUML_CACHE_JAR:
    @set -euo pipefail; \
    artifact="{{version}}/plantuml-lgpl-{{version}}.jar"; \
    urls=("{{PLANTUML_MAVEN_ROOT}}/$artifact" "{{PLANTUML_MAVEN_FALLBACK_ROOT}}/$artifact" "{{PLANTUML_MAVEN_ROOT}}/$artifact"); \
    target="{{output}}"; \
    expected="{{PLANTUML_JAR_CHECKSUM}}"; \
    if [ -f "$target" ] && [ ! -L "$target" ] && [ "$(bash scripts/plantuml/sha256-file.sh "$target")" = "$expected" ]; then exit 0; fi; \
    max_attempts="${#urls[@]}"; \
    retry_delay="${KRR_PLANTUML_DOWNLOAD_RETRY_DELAY_SECONDS:-1}"; \
    case "$retry_delay" in ''|*[!0-9]*) echo "PlantUML retry delay must be a non-negative integer: $retry_delay" >&2; exit 1;; esac; \
    mkdir -p "$(dirname "$target")"; \
    tmp="$(mktemp "$target.XXXXXXXX")"; \
    trap 'rm -f -- "$tmp"' EXIT; \
    downloaded=false; \
    for attempt in $(seq 1 "$max_attempts"); do \
      if curl --fail --silent --show-error --location "${urls[attempt - 1]}" --output "$tmp"; then downloaded=true; break; fi; \
      if [ "$attempt" -lt "$max_attempts" ]; then echo "PlantUML download failed (attempt $attempt/$max_attempts); retrying" >&2; sleep "$retry_delay"; fi; \
    done; \
    if [ "$downloaded" != true ]; then echo "PlantUML download failed after $max_attempts attempts" >&2; exit 1; fi; \
    actual="$(bash scripts/plantuml/sha256-file.sh "$tmp")"; \
    if [ "$actual" != "$expected" ]; then \
      echo "PlantUML checksum mismatch: expected=$expected actual=$actual" >&2; \
      exit 1; \
    fi; \
    mv "$tmp" "$target"; \
    echo "installed PlantUML {{version}} to $target"

plantuml-test: plantuml-install
    {{CARGO}} test --locked --all-targets

plantuml-reference-output output: plantuml-install
    bun run scripts/plantuml/diagram-update.ts --fixtures "{{FIXTURES}}" --output "{{output}}/svg" --jar "{{PLANTUML_CACHE_JAR}}" --dark-mode
    bun run scripts/plantuml/rasterize-reference.ts --input "{{output}}/svg" --output "{{output}}/png" --theme dark
    bun run scripts/plantuml/verify-reference.ts "{{FIXTURES}}" "{{output}}/png" "{{PLANTUML_JAR_VERSION}}" "{{PLANTUML_JAR_CHECKSUM}}" --record-from "{{PLANTUML_CACHE_JAR}}" "{{output}}/svg"

plantuml-compare-ci min_score='100' output='tmp/plantuml-compare-ci' reference=PLANTUML_REFERENCE: plantuml-install
    bun run scripts/plantuml/verify-reference.ts "{{FIXTURES}}" "{{reference}}" "{{PLANTUML_JAR_VERSION}}" "{{PLANTUML_JAR_CHECKSUM}}"
    {{CARGO}} build --locked --bin plantuml
    @set -euo pipefail; \
      binary="${CARGO_TARGET_DIR:-target}/debug/plantuml"; \
      if [ ! -x "$binary" ] && [ -x "$binary.exe" ]; then binary="$binary.exe"; fi; \
      mkdir -p "{{output}}"; \
      run_dir="$(mktemp -d "{{output}}/run.XXXXXXXX")"; \
      echo "PlantUML comparison output: $run_dir"; \
      bun run scripts/plantuml/fixture-render.ts --fixtures "{{FIXTURES}}" --output "$run_dir/rendered" --renderer "$binary"; \
      bun run scripts/plantuml/rasterize-reference.ts --input "$run_dir/rendered" --output "$run_dir/rendered-browser" --theme dark; \
      bun run scripts/plantuml/reference-compare.ts --fixtures "{{FIXTURES}}" --official "{{reference}}" --katana "$run_dir/rendered-browser" --output "$run_dir/comparison" --min-score "{{min_score}}"
