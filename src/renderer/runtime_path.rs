use super::api::{DiagramKind, RenderError};
use crate::markdown::plantuml_renderer::PlantUmlRendererOps;
use std::path::PathBuf;

/// Resolves the PlantUML JAR while retaining the runtime boundary used by KRR.
pub struct RuntimePathResolver;

impl RuntimePathResolver {
    pub fn resolve(
        kind: DiagramKind,
        runtime_path: Option<PathBuf>,
    ) -> Result<PathBuf, RenderError> {
        Self::resolve_with_plantuml_cache_dir(kind, runtime_path, None)
    }

    pub fn resolve_with_plantuml_cache_dir(
        kind: DiagramKind,
        runtime_path: Option<PathBuf>,
        plantuml_cache_dir: Option<PathBuf>,
    ) -> Result<PathBuf, RenderError> {
        if let Some(path) = runtime_path {
            return Ok(path);
        }
        if kind != DiagramKind::PlantUml {
            return Err(RenderError::UnsupportedKind);
        }
        Ok(
            plantuml_cache_dir.map_or_else(PlantUmlRendererOps::default_jar_path, |path| {
                PlantUmlRendererOps::default_jar_path_for_cache_dir(&path)
            }),
        )
    }
}
