// Ported from core/shared/bootstrap/src/main/kotlin/viaduct/bootstrap/ViaductResourceIndexes.kt

pub struct ViaductResourceIndexes;

impl ViaductResourceIndexes {
    pub const EXECUTION_REGISTRY: &'static str = "META-INF/viaduct/resource-index/application/generated/viaduct.core/execution-registry-v1.index";
    pub const SCHEMA: &'static str =
        "META-INF/viaduct/resource-index/application/generated/viaduct.core/schema-v1.index";
}
