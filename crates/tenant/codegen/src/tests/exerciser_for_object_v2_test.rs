// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ExerciserForObjectV2Test.kt
use std::collections::{HashMap, HashSet};
use crate::tests::exerciser_test_grts::MissingBuilderObjectV2;
use crate::tests::exerciser_test_grts::MissingDefaultGetterObjectV2;
use crate::tests::exerciser_test_grts::MissingGetterObjectV2;
use crate::tests::exerciser_test_grts::MissingNonDefaultGetterObjectV2;
use crate::tests::exerciser_test_grts::MissingSetterObjectV2;
use crate::tests::exerciser_test_grts::ObjectV2;
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_tenant_api::tests::execution_context_mocks::execution_context;
use vd_shared_codegen::names::JavaName;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_viaductschema::tests::utils_062e958d::create_graph_ql_schema;
use vd_shared_viaductschema::tests::utils_062e958d::create_schema;
use vd_shared_invariants::failure_collector::FailureCollector;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 25
pub struct ExerciserForObjectV2Test {
    object_v2_sdl: String,
}

impl ExerciserForObjectV2Test {
    pub fn new() -> Self {
        Self { object_v2_sdl: todo!("translate StringTemplateExpression at Kotlin line 135").trim_indent() }
    }

    pub fn object_v2_has_no_failures(&self) { todo!("translate CallExpression at Kotlin line 54") }

    pub fn missing_builder(&self) { todo!("translate CallExpression at Kotlin line 70") }

    pub fn missing_getter(&self) { todo!("translate CallExpression at Kotlin line 83") }

    pub fn missing_default_getter(&self) { todo!("translate CallExpression at Kotlin line 96") }

    pub fn missing_non_default_getter(&self) { todo!("translate CallExpression at Kotlin line 109") }

    pub fn missing_setter(&self) { todo!("translate CallExpression at Kotlin line 122") }

    fn mk_object_v2_context(&self) -> Inferred { MockInternalContext::new(ViaductGraphQLSchema::new(create_graph_ql_schema(self.object_v2_sdl)), GlobalIDCodecDefault)::execution_context }

    pub fn dsl_style_builder_produces_same_result_as_chained_builder(&self) { todo!("translate CallExpression at Kotlin line 150") }

    pub fn chained_api_is_unaffected_by_dsl_constructor_addition(&self) { todo!("translate CallExpression at Kotlin line 169") }

    pub fn adding_of_object_does_not_add_constructors_to_builder(&self) {
        assert_eq!(1, todo!("translate ClassLiteralExpression at Kotlin line 179").constructors.len());
    }

    pub fn of_nested_object_exists_with_invoke_operator(&self) {
        let of_class = todo!("translate ClassLiteralExpression at Kotlin line 184").nested_classes.todo!("translate CallExpression at Kotlin line 184");
        assert_not_null(of_class, "Expected ObjectV2 to have a nested class named 'of'".to_owned());
        assert_not_null(todo!("translate PostfixExpression at Kotlin line 186").object_instance, "Expected ObjectV2.of to be a Kotlin object (singleton)".to_owned());
        let invoke_method = of_class.java.declared_methods.todo!("translate CallExpression at Kotlin line 187");
        assert_eq!(1, invoke_method.len(), "Expected exactly one 'invoke' method on ObjectV2.of".to_owned());
        assert_eq!(2, invoke_method[0].parameter_count, "Expected invoke to take (ExecutionContext, block)".to_owned());
    }
}

pub struct ExerciserForObjectV2Test_Fixture {
    pub sdl: String,
    pub data_class: KClass<KotlinAny>,
    pub schema: Inferred,
    pub graphql_schema: Inferred,
}

impl ExerciserForObjectV2Test_Fixture {
    pub fn new(sdl: String, data_class: KClass<KotlinAny>) -> Self {
        Self { sdl, data_class, schema: create_schema(sdl), graphql_schema: ViaductGraphQLSchema::new(create_graph_ql_schema(sdl)) }
    }

    pub async fn exercise_v2(&self, check: FailureCollector) -> FailureCollector { check.todo!("translate CallExpression at Kotlin line 36") }
}
