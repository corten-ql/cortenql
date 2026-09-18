// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/rewriter/FieldRewriterMetadataTest.kt
use std::collections::{HashMap, HashSet};
use crate::field_rewriter_metadata::FieldRewriterMetadata;
use crate::late_resolved_variable::LateResolvedVariable;

// Kotlin line 8
pub struct FieldRewriterMetadataTest {

}

impl FieldRewriterMetadataTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_field_rewriter_metadata_properties(&self) {
        let prefix = "testPrefix".to_owned();
        let class_path = "testClassPath".to_owned();
        let late_resolved_variables = map_of(todo!("translate BinaryExpression at Kotlin line 13"));
        let metadata = FieldRewriterMetadata::new(prefix, class_path, late_resolved_variables);
        assert_eq!(prefix, metadata.prefix);
        assert_eq!(class_path, metadata.class_path);
        assert_eq!(late_resolved_variables, metadata.late_resolved_variables);
    }

    pub fn test_field_rewriter_metadata_equality(&self) {
        let prefix = "testPrefix".to_owned();
        let class_path = "testClassPath".to_owned();
        let late_resolved_variables = map_of(todo!("translate BinaryExpression at Kotlin line 26"));
        let metadata1 = FieldRewriterMetadata::new(prefix, class_path, late_resolved_variables);
        let metadata2 = FieldRewriterMetadata::new(prefix, class_path, late_resolved_variables);
        assert_eq!(metadata1, metadata2);
    }
}

// Kotlin line 35
pub struct LateResolvedVariableImpl {
    name: String,
    value: String,
}

impl LateResolvedVariableImpl {
    pub fn new(name: String, value: String) -> Self {
        Self { name, value }
    }

    pub async fn resolve(&self) -> Option<KotlinAny> {
        return self.value;
    }
}
