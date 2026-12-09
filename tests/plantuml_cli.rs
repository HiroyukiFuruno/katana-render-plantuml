use katana_render_plantuml::{DiagramKind, PLANTUML_JAR_VERSION, RuntimePathResolver};
use std::path::{Path, PathBuf};
use std::process::Command;

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("katana-plantuml-cli-{name}-{}", std::process::id()))
}

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_plantuml"))
}

fn installed_fixture_jar() -> Result<Option<PathBuf>, Box<dyn std::error::Error>> {
    let jar = RuntimePathResolver::resolve(DiagramKind::PlantUml, None)?;
    let java_available = Command::new("java")
        .arg("-version")
        .output()
        .is_ok_and(|output| output.status.success());
    let required = std::env::var_os("KRR_PLANTUML_REQUIRE_FIXTURES").is_some();
    fixture_jar(&jar, required, java_available).map_err(Into::into)
}

fn fixture_jar(
    path: &Path,
    required: bool,
    java_available: bool,
) -> Result<Option<PathBuf>, String> {
    if path.is_file() && java_available {
        return Ok(Some(path.to_path_buf()));
    }
    if required {
        return Err(format!(
            "installed PlantUML {} JAR and Java 21 are required",
            PLANTUML_JAR_VERSION
        ));
    }
    Ok(None)
}

#[test]
fn cli_fixture_availability_allows_an_offline_missing_jar() -> Result<(), Box<dyn std::error::Error>>
{
    let directory = tempfile::tempdir()?;
    assert_eq!(
        fixture_jar(&directory.path().join("missing.jar"), false, false)?,
        None
    );
    Ok(())
}

#[test]
fn cli_fixture_availability_requires_a_missing_jar_when_forced()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let error = fixture_jar(&directory.path().join("missing.jar"), true, true)
        .expect_err("required fixtures must reject a missing JAR");
    assert!(error.contains("PlantUML") && error.contains("Java 21"));
    Ok(())
}

#[test]
fn cli_plantuml_raw_fallback_logs_warning() -> Result<(), Box<dyn std::error::Error>> {
    let input = temp_path("fallback.puml");
    std::fs::write(&input, "@startuml\nAlice -> Bob: hello\n@enduml\n")?;

    let output = cli()
        .args(["plantuml", "render", "--input"])
        .arg(&input)
        .arg("--runtime")
        .arg(temp_path("missing.jar"))
        .output()?;

    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout)?.contains("```plantuml"));
    assert!(String::from_utf8(output.stderr)?.contains("plantuml-runtime-unavailable"));
    let _ = std::fs::remove_file(input);
    Ok(())
}

#[test]
fn cli_plantuml_rejects_runtime_and_cache_conflict() -> Result<(), Box<dyn std::error::Error>> {
    let output = cli()
        .args(["plantuml", "render", "--input"])
        .arg(temp_path("unread.puml"))
        .arg("--runtime")
        .arg(temp_path("runtime.jar"))
        .arg("--cache-dir")
        .arg(temp_path("cache"))
        .output()?;

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr)?;
    assert!(stderr.contains("--runtime and --cache-dir"), "{stderr}");
    assert!(!stderr.contains("failed to read"), "{stderr}");
    Ok(())
}

#[test]
fn cli_plantuml_renders_with_the_installed_jar() -> Result<(), Box<dyn std::error::Error>> {
    let Some(jar) = installed_fixture_jar()? else {
        return Ok(());
    };
    let output_path = temp_path("render.svg");
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/plantuml/official/01-sequence.puml");

    let output = cli()
        .args(["plantuml", "render", "--input"])
        .arg(fixture)
        .arg("--runtime")
        .arg(&jar)
        .arg("--output")
        .arg(&output_path)
        .output()?;

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let svg = std::fs::read_to_string(&output_path)?;
    assert!(svg.contains("<svg"));
    let _ = std::fs::remove_file(output_path);
    Ok(())
}

#[test]
fn cli_plantuml_renders_from_the_default_and_explicit_cache()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/plantuml/official/01-sequence.puml");
    let Some(jar) = installed_fixture_jar()? else {
        return Ok(());
    };
    let cache = jar
        .parent()
        .and_then(|path| path.parent())
        .ok_or("JAR cache root is missing")?;
    let default = cli()
        .args(["plantuml", "render", "--input"])
        .arg(&fixture)
        .output()?;
    let cached = cli()
        .args(["plantuml", "render", "--input"])
        .arg(&fixture)
        .arg("--cache-dir")
        .arg(cache)
        .output()?;
    for output in [default, cached] {
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8(output.stdout)?.contains("<svg"));
    }
    Ok(())
}

#[test]
fn cli_plantuml_reports_input_and_output_failures() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let missing = cli()
        .args(["plantuml", "render", "--input"])
        .arg(directory.path().join("missing.puml"))
        .output()?;
    assert!(!missing.status.success());
    assert!(String::from_utf8(missing.stderr)?.contains("failed to read"));

    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/plantuml/official/01-sequence.puml");
    let unwritable = cli()
        .args(["plantuml", "render", "--input"])
        .arg(fixture)
        .arg("--output")
        .arg(directory.path())
        .output()?;
    assert!(!unwritable.status.success());
    assert!(String::from_utf8(unwritable.stderr)?.contains("failed to write"));
    Ok(())
}

#[test]
fn cli_plantuml_reports_invalid_themes() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/plantuml/official/01-sequence.puml");
    let output = cli()
        .args(["plantuml", "render", "--input"])
        .arg(fixture)
        .args(["--theme", "bad theme"])
        .output()?;
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr)?.contains("invalid PlantUML config"));
    Ok(())
}
