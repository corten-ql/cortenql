// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/test/DefaultReverseSchemaContractTest.kt
use std::collections::{HashMap, HashSet};
use crate::filtered_schema::SchemaFilter;
use crate::viaduct_reverse_schema::ViaductReverseSchema;
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 14
pub struct DefaultReverseSchemaContractTest {

}

impl DefaultReverseSchemaContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_reverse_schema(&self, sdl: String) -> ViaductReverseSchema {
        let schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(sdl));
        return ViaductReverseSchema::from(schema);
    }

    pub fn filtered_schema_unfiltered_def_throws_when_passed_to_filtered_reverse_schema(&self) {
        let original = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 28").trim_indent()));
        let removed_from_original = todo!("translate PostfixExpression at Kotlin line 35");
        assert_not_null(removed_from_original, "Removed should exist in original".to_owned());
        let filtered = original.filter(exclude_by_name("Removed".to_owned()));
        assert_null(filtered.types["Removed".to_owned()], "Removed should not exist in filtered".to_owned());
        let rev = ViaductReverseSchema::from(filtered);
        todo!("translate CallExpression at Kotlin line 42");
        todo!("translate CallExpression at Kotlin line 45");
    }

    pub fn filtered_schema_defs_from_filtered_schema_work_normally(&self) {
        let original = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 54").trim_indent()));
        let filtered = original.filter(exclude_by_name("Removed".to_owned()));
        let rev = ViaductReverseSchema::from(filtered);
        let kept_filtered = todo!("translate PostfixExpression at Kotlin line 65");
        let inbound = rev.inbound_fields(kept_filtered);
        assert!(inbound.todo!("translate CallExpression at Kotlin line 67"), "Query.kept should reference Kept".to_owned());
    }

    pub fn filtered_schema_kept_def_from_original_still_rejected(&self) {
        let original = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 76").trim_indent()));
        let filtered = original.filter(include_all());
        let rev = ViaductReverseSchema::from(filtered);
        let kept_from_original = todo!("translate PostfixExpression at Kotlin line 85");
        todo!("translate CallExpression at Kotlin line 86");
    }
}

pub struct DefaultReverseSchemaContractTest_Companion {

}

impl DefaultReverseSchemaContractTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn exclude_by_name(&self, names: String) -> SchemaFilter {
        let excluded = names.to_set();
        return todo!("translate ObjectLiteralExpression at Kotlin line 94");
    }

    fn include_all(&self) -> SchemaFilter { todo!("translate ObjectLiteralExpression at Kotlin line 109") }
}
