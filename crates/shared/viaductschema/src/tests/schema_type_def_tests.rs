// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/SchemaTypeDefTests.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 11
pub struct SchemaTypeDefTests {
    custom_root_types_sdl: String,
    standard_names_with_schema_sdl: String,
    no_schema_block_sdl: String,
}

impl SchemaTypeDefTests {
    pub fn new() -> Self {
        Self { custom_root_types_sdl: todo!("translate StringTemplateExpression at Kotlin line 15").trim_indent(), standard_names_with_schema_sdl: todo!("translate StringTemplateExpression at Kotlin line 27").trim_indent(), no_schema_block_sdl: todo!("translate StringTemplateExpression at Kotlin line 39").trim_indent() }
    }

    pub fn gj_schema_raw_has_custom_schema_is_true_for_custom_root_type_names(&self) {
        let schema = ViaductSchema::from_type_definition_registry(read_types(self.custom_root_types_sdl));
        assert!(schema.has_custom_schema, "hasCustomSchema should be true for custom root types".to_owned());
        assert_eq!("CustomQuery".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 53"));
        assert_eq!("CustomMutation".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 54"));
        assert_eq!("CustomSubscription".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 55"));
    }

    pub fn gj_schema_raw_has_custom_schema_is_false_for_standard_names_with_explicit_schema_block(&self) {
        let schema = ViaductSchema::from_type_definition_registry(read_types(self.standard_names_with_schema_sdl));
        assert_false(schema.has_custom_schema, "hasCustomSchema should be false for standard names even with schema block".to_owned());
        assert_eq!("Query".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 63"));
        assert_eq!("Mutation".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 64"));
        assert_eq!("Subscription".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 65"));
    }

    pub fn gj_schema_raw_has_custom_schema_is_false_without_explicit_schema_block(&self) {
        let schema = ViaductSchema::from_type_definition_registry(read_types(self.no_schema_block_sdl));
        assert_false(schema.has_custom_schema, "hasCustomSchema should be false when no schema block is present".to_owned());
    }

    pub fn gj_schema_has_custom_schema_is_true_for_custom_root_type_names(&self) {
        let schema = ViaductSchema::from_graph_ql_schema(read_types(self.custom_root_types_sdl));
        assert!(schema.has_custom_schema, "hasCustomSchema should be true for custom root types".to_owned());
        assert_eq!("CustomQuery".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 82"));
        assert_eq!("CustomMutation".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 83"));
        assert_eq!("CustomSubscription".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 84"));
    }

    pub fn gj_schema_has_custom_schema_is_false_for_standard_names_with_explicit_schema_block(&self) {
        let schema = ViaductSchema::from_graph_ql_schema(read_types(self.standard_names_with_schema_sdl));
        assert_false(schema.has_custom_schema, "hasCustomSchema should be false for standard names even with schema block".to_owned());
        assert_eq!("Query".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 92"));
        assert_eq!("Mutation".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 93"));
        assert_eq!("Subscription".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 94"));
    }

    pub fn gj_schema_has_custom_schema_is_false_without_explicit_schema_block(&self) {
        let schema = ViaductSchema::from_graph_ql_schema(read_types(self.no_schema_block_sdl));
        assert_false(schema.has_custom_schema, "hasCustomSchema should be false when no schema block is present".to_owned());
    }
}
