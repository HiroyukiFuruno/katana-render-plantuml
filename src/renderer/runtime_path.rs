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

#[cfg(test)]
mod tests {
    use super::RuntimePathResolver;
    use crate::markdown::plantuml_renderer::test_support::{env_guard, EnvOverride};
    use crate::renderer::api::{DiagramKind, RenderError};

    #[test]
    fn explicit_runtime_path_is_returned_without_kind_resolution() {
        let path = RuntimePathResolver::resolve(DiagramKind::Mermaid, Some("runtime.js".into()))
            .expect("explicit runtime path");
        assert_eq!(path, std::path::PathBuf::from("runtime.js"));
    }

    #[test]
    fn non_plantuml_without_runtime_is_rejected() {
        assert!(matches!(
            RuntimePathResolver::resolve(DiagramKind::Mermaid, None),
            Err(RenderError::UnsupportedKind)
        ));
    }

    #[test]
    fn plantuml_cache_root_uses_the_versioned_jar_path() -> Result<(), String> {
        let _guard = env_guard()?;
        let jar_keys = ["KRR_PLANTUML_JAR", "KDR_PLANTUML_JAR", "PLANTUML_JAR"];
        let original = jar_keys.map(std::env::var_os);
        let cache = tempfile::tempdir().expect("temporary cache root");
        let path = {
            let _krr_jar = EnvOverride::unset(jar_keys[0]);
            let _kdr_jar = EnvOverride::unset(jar_keys[1]);
            let _plantuml_jar = EnvOverride::unset(jar_keys[2]);
            RuntimePathResolver::resolve_with_plantuml_cache_dir(
                DiagramKind::PlantUml,
                None,
                Some(cache.path().to_path_buf()),
            )
            .map_err(|error| format!("resolve PlantUML cache path: {error:?}"))?
        };
        assert_eq!(
            path,
            cache
                .path()
                .join(crate::PLANTUML_JAR_VERSION)
                .join("plantuml.jar")
        );
        for (key, expected) in jar_keys.into_iter().zip(original) {
            assert_eq!(std::env::var_os(key), expected, "restored {key}");
        }
        Ok(())
    }
}
