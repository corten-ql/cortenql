// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/SelectiveResolverNotAllowedOnMutationsTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockSchema;

// Kotlin line 10
pub struct SelectiveResolverNotAllowedOnMutationsTest {
    schema: Inferred,
}

impl SelectiveResolverNotAllowedOnMutationsTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 12").trim_indent()) }
    }

    pub fn selective_resolver_on_root_mutation_field_throws(&self) {
        todo!("translate CallExpression at Kotlin line 32");
    }

    pub fn selective_resolver_on_mutation_namespace_type_field_throws(&self) {
        todo!("translate CallExpression at Kotlin line 39");
    }

    pub fn selective_resolver_on_query_field_passes(&self) {
        todo!("translate CallExpression at Kotlin line 46");
    }

    pub fn non_selective_resolver_on_a_mutation_namespace_field_passes(&self) {
        todo!("translate CallExpression at Kotlin line 53");
    }

    pub fn non_selective_resolver_on_a_root_mutation_field_passes(&self) {
        todo!("translate CallExpression at Kotlin line 60");
    }

    fn validate(&self, type_name: String, field_name: String, is_selective: bool) {
        let resolver = MockFieldUnbatchedResolverExecutor::new(is_selective, format!("{}.{}", type_name, field_name));
        let ctx = FieldResolverExecutorValidationCtx::new(Coordinate::new(type_name, field_name), resolver);
        SelectiveResolverNotAllowedOnMutations::new(self.schema)::validate(ctx);
    }
}
