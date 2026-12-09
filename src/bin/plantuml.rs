use clap::{Args, Parser, Subcommand, ValueEnum};
use katana_render_plantuml::{
    DiagramKind, PlantUmlRenderer, PlantUmlRendererOps, PlantUmlThemeCatalog, RenderConfig,
    RenderContext, RenderInput, RenderPolicy, Renderer,
};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "krr",
    bin_name = "krr",
    version,
    about = "katana-render-runtime CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Plantuml {
        #[command(subcommand)]
        action: DiagramAction,
    },
}

#[derive(Subcommand)]
enum DiagramAction {
    Render {
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        runtime: Option<PathBuf>,
        #[arg(long, long_help = PlantUmlThemeCatalog::HELP_TEXT)]
        theme: Option<String>,
        #[arg(long = "theme-from")]
        theme_from: Option<String>,
        #[arg(long = "theme-mode", value_enum)]
        theme_mode: Option<ThemeModeArg>,
        #[arg(long = "cache-dir")]
        cache_dir: Option<PathBuf>,
        #[command(flatten)]
        source_options: DiagramSourceOptions,
    },
}

#[derive(Debug, Default, Args)]
struct DiagramSourceOptions {
    #[arg(long, value_enum, default_value = "auto")]
    input_format: DiagramInputFormat,
    #[arg(long, requires_all = ["output", "attempt_token"])]
    render_attestation: Option<PathBuf>,
    #[arg(long, requires = "render_attestation")]
    attempt_token: Option<String>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum DiagramInputFormat {
    #[default]
    Auto,
    DiagramSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum ThemeModeArg {
    Dark,
    Light,
}

impl ThemeModeArg {
    fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

fn main() {
    let result = match Cli::parse().command {
        Commands::Plantuml { action } => run(action),
    };
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run(action: DiagramAction) -> Result<(), String> {
    let DiagramAction::Render {
        input,
        output,
        runtime,
        theme,
        theme_from,
        theme_mode,
        cache_dir,
        source_options,
    } = action;
    validate_input_options(&source_options, DiagramKind::PlantUml)?;
    RenderInputFactory::validate_runtime_options(
        DiagramKind::PlantUml,
        runtime.as_ref(),
        cache_dir.as_ref(),
    )?;
    let raw_source = fs::read_to_string(&input)
        .map_err(|error| format!("failed to read {}: {error}", input.display()))?;
    let source = PlantUmlMarkdownOps::extract(raw_source);
    let vendor_config = RenderInputFactory::vendor_config(
        DiagramKind::PlantUml,
        theme,
        theme_from,
        theme_mode,
        cache_dir.clone(),
    )?;
    let renderer = if let Some(path) = runtime {
        PlantUmlRenderer::with_runtime_path(path)
    } else if let Some(path) = cache_dir {
        PlantUmlRenderer::with_cache_dir(path)
    } else {
        PlantUmlRenderer::with_runtime_path(PlantUmlRendererOps::default_jar_path())
    };
    let input = RenderInput {
        kind: DiagramKind::PlantUml,
        source,
        config: RenderConfig { vendor_config },
        policy: RenderPolicy::default(),
        context: RenderContext::default(),
    };
    let rendered = renderer.render(&input).map_err(|error| error.to_string())?;
    for warning in &rendered.diagnostics.warnings {
        eprintln!("{warning}");
    }
    match output {
        Some(path) => fs::write(&path, rendered.svg.as_bytes())
            .map_err(|error| format!("failed to write {}: {error}", path.display())),
        None => {
            print!("{}", rendered.svg);
            Ok(())
        }
    }
}

fn validate_input_options(options: &DiagramSourceOptions, kind: DiagramKind) -> Result<(), String> {
    if kind != DiagramKind::Mermaid
        && (options.input_format != DiagramInputFormat::Auto
            || options.render_attestation.is_some()
            || options.attempt_token.is_some())
    {
        return Err("--input-format and render attestation are supported only for mermaid".into());
    }
    if options.render_attestation.is_none() && options.attempt_token.is_some() {
        return Err("--attempt-token requires --render-attestation".into());
    }
    Ok(())
}

struct RenderInputFactory;

impl RenderInputFactory {
    fn validate_runtime_options(
        kind: DiagramKind,
        runtime: Option<&PathBuf>,
        cache_dir: Option<&PathBuf>,
    ) -> Result<(), String> {
        if kind == DiagramKind::PlantUml && runtime.is_some() && cache_dir.is_some() {
            return Err("--runtime and --cache-dir cannot be used together for plantuml".into());
        }
        Ok(())
    }

    fn vendor_config(
        kind: DiagramKind,
        theme: Option<String>,
        theme_from: Option<String>,
        theme_mode: Option<ThemeModeArg>,
        cache_dir: Option<PathBuf>,
    ) -> Result<serde_json::Value, String> {
        if Self::has_no_vendor_config(&theme, &theme_from, &theme_mode, &cache_dir) {
            return Ok(serde_json::Value::Null);
        }
        Self::ensure_plantuml_vendor_config(kind)?;
        Ok(Self::plantuml_vendor_config(
            theme, theme_from, theme_mode, cache_dir,
        ))
    }

    fn has_no_vendor_config(
        theme: &Option<String>,
        theme_from: &Option<String>,
        theme_mode: &Option<ThemeModeArg>,
        cache_dir: &Option<PathBuf>,
    ) -> bool {
        theme.is_none() && theme_from.is_none() && theme_mode.is_none() && cache_dir.is_none()
    }

    fn ensure_plantuml_vendor_config(kind: DiagramKind) -> Result<(), String> {
        if kind == DiagramKind::PlantUml {
            return Ok(());
        }
        Err("--theme, --theme-from, --theme-mode, and --cache-dir are currently supported only for plantuml".into())
    }

    fn plantuml_vendor_config(
        theme: Option<String>,
        theme_from: Option<String>,
        theme_mode: Option<ThemeModeArg>,
        cache_dir: Option<PathBuf>,
    ) -> serde_json::Value {
        serde_json::json!({
            "plantuml_theme": Self::string_or_empty(theme),
            "plantuml_theme_from": Self::string_or_empty(theme_from),
            "plantuml_theme_mode": theme_mode.map_or("", ThemeModeArg::as_str),
            "plantuml_cache_dir": cache_dir
                .map_or_else(String::new, |it| it.display().to_string()),
        })
    }

    fn string_or_empty(value: Option<String>) -> String {
        value.into_iter().collect()
    }
}

const MIN_MARKDOWN_FENCE_MARKERS: usize = 3;

struct MarkdownFence {
    language: Option<&'static str>,
    marker: u8,
    length: usize,
}

struct MermaidMarkdownOps;

impl MermaidMarkdownOps {
    fn extract_for_languages(source: String, languages: &[&'static str]) -> String {
        let mut lines: Vec<&str> = Vec::new();
        let mut fence: Option<MarkdownFence> = None;
        for line in source.lines() {
            let Some(open) = &fence else {
                fence = Self::starts_block(line, languages);
                continue;
            };
            if Self::ends_block(line, open.marker, open.length) {
                if open.language.is_some() {
                    return lines.join("\n");
                }
                fence = None;
            } else if open.language.is_some() {
                lines.push(line);
            }
        }
        source
    }

    fn starts_block(line: &str, languages: &[&'static str]) -> Option<MarkdownFence> {
        let line = line.trim();
        let bytes = line.as_bytes();
        let marker = *bytes.first()?;
        if !matches!(marker, b'`' | b'~') {
            return None;
        }
        let length = bytes.iter().take_while(|it| **it == marker).count();
        if length < MIN_MARKDOWN_FENCE_MARKERS {
            return None;
        }
        let info = &line[length..];
        let tag = info.split_whitespace().next();
        Some(MarkdownFence {
            language: languages
                .iter()
                .copied()
                .find(|language| Some(*language) == tag),
            marker,
            length,
        })
    }

    fn ends_block(line: &str, marker: u8, min_count: usize) -> bool {
        let bytes = line.trim().as_bytes();
        bytes.len() >= min_count && bytes.iter().all(|byte| *byte == marker)
    }
}

struct PlantUmlMarkdownOps;

impl PlantUmlMarkdownOps {
    fn extract(source: String) -> String {
        MermaidMarkdownOps::extract_for_languages(source, &["plantuml"])
    }
}

#[cfg(test)]
#[path = "plantuml/tests.rs"]
mod tests;
