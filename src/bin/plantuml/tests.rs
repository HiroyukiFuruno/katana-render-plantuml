use super::{
    DiagramInputFormat, DiagramSourceOptions, MarkdownFence, MermaidMarkdownOps,
    PlantUmlMarkdownOps, RenderInputFactory, ThemeModeArg, validate_input_options,
};
use katana_render_plantuml::DiagramKind;
use std::path::PathBuf;

#[test]
fn theme_mode_values_use_canonical_names() {
    assert_eq!(ThemeModeArg::Dark.as_str(), "dark");
    assert_eq!(ThemeModeArg::Light.as_str(), "light");
}

#[test]
fn input_options_reject_mermaid_only_options() {
    let diagram_source = DiagramSourceOptions {
        input_format: DiagramInputFormat::DiagramSource,
        ..DiagramSourceOptions::default()
    };
    assert!(validate_input_options(&diagram_source, DiagramKind::PlantUml).is_err());
    let attestation = DiagramSourceOptions {
        render_attestation: Some(PathBuf::from("receipt.json")),
        ..DiagramSourceOptions::default()
    };
    assert!(validate_input_options(&attestation, DiagramKind::PlantUml).is_err());
    let attempt = DiagramSourceOptions {
        attempt_token: Some("attempt".to_string()),
        ..DiagramSourceOptions::default()
    };
    assert!(validate_input_options(&attempt, DiagramKind::PlantUml).is_err());
    assert_eq!(
        validate_input_options(&attempt, DiagramKind::Mermaid),
        Err("--attempt-token requires --render-attestation".to_string()),
    );
    assert!(
        validate_input_options(&DiagramSourceOptions::default(), DiagramKind::PlantUml).is_ok()
    );
}

#[test]
fn runtime_and_vendor_config_preserve_plantuml_boundaries() {
    let runtime = PathBuf::from("runtime.jar");
    let cache = PathBuf::from("cache");
    assert!(
        RenderInputFactory::validate_runtime_options(
            DiagramKind::PlantUml,
            Some(&runtime),
            Some(&cache),
        )
        .is_err()
    );
    assert!(
        RenderInputFactory::validate_runtime_options(DiagramKind::Mermaid, None, None,).is_ok()
    );

    let empty = RenderInputFactory::vendor_config(DiagramKind::PlantUml, None, None, None, None)
        .expect("empty vendor config");
    assert!(empty.is_null());
    let configured = RenderInputFactory::vendor_config(
        DiagramKind::PlantUml,
        Some("cyborg".to_string()),
        Some("themes".to_string()),
        Some(ThemeModeArg::Light),
        Some(cache),
    )
    .expect("plantuml vendor config");
    assert_eq!(configured["plantuml_theme"], "cyborg");
    assert_eq!(configured["plantuml_theme_from"], "themes");
    assert_eq!(configured["plantuml_theme_mode"], "light");
    assert_eq!(configured["plantuml_cache_dir"], "cache");
    assert!(
        RenderInputFactory::vendor_config(
            DiagramKind::Mermaid,
            Some("dark".to_string()),
            None,
            None,
            None,
        )
        .is_err()
    );
}

#[test]
fn markdown_extraction_handles_fences_and_plain_sources() {
    let fenced = "before\n~~~plantuml\n@startuml\nAlice -> Bob\n@enduml\n~~~\nafter";
    assert_eq!(
        PlantUmlMarkdownOps::extract(fenced.to_string()),
        "@startuml\nAlice -> Bob\n@enduml"
    );
    let backtick = "```plantuml\nAlice -> Bob\n```";
    assert_eq!(
        PlantUmlMarkdownOps::extract(backtick.to_string()),
        "Alice -> Bob"
    );
    assert_eq!(
        MermaidMarkdownOps::extract_for_languages(
            "```mermaid\nA-->B\n```".to_string(),
            &["plantuml"]
        ),
        "```mermaid\nA-->B\n```"
    );
    assert!(MermaidMarkdownOps::starts_block("``plantuml", &["plantuml"]).is_none());
    assert_eq!(MermaidMarkdownOps::ends_block("~~~", b'~', 3), true);
    let fence = MarkdownFence {
        language: None,
        marker: b'`',
        length: 3,
    };
    assert!(!MermaidMarkdownOps::ends_block(
        "~~~",
        fence.marker,
        fence.length
    ));
}
