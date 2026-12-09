use crate::markdown::plantuml_renderer::{PLANTUML_JAR_CHECKSUM, PLANTUML_JAR_VERSION};
use katana_render_support::runtime::RuntimeDescriptor;

pub(super) fn plantuml() -> RuntimeDescriptor {
    RuntimeDescriptor {
        name: "PlantUML",
        version: PLANTUML_JAR_VERSION,
        checksum: PLANTUML_JAR_CHECKSUM,
        profile_id: "katana-plantuml-jvm",
    }
}
