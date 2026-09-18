// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ExerciserForInputV2Test.kt
use std::collections::{HashMap, HashSet};
use crate::tests::exerciser_test_grts::InputV2;
use crate::tests::exerciser_test_grts::MissingBuilderBuildInputV2;
use crate::tests::exerciser_test_grts::MissingBuilderConstructorInputV2;
use crate::tests::exerciser_test_grts::MissingBuilderInputV2;
use crate::tests::exerciser_test_grts::MissingBuilderSetterInputV2;
use crate::tests::exerciser_test_grts::MissingGetterImplInputV2;
use crate::tests::exerciser_test_grts::MissingPropertyInputV2;
use crate::tests::exerciser_test_grts::MissingToBuilderInputV2;
use crate::tests::exerciser_test_grts::TestArgObject;
use crate::tests::exerciser_test_grts::Under_Score_Object;
use vd_shared_codegen::names::JavaName;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_viaductschema::tests::utils_062e958d::create_graph_ql_schema;
use vd_shared_viaductschema::tests::utils_062e958d::create_schema;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 22
pub struct ExerciserForInputV2Test {

}

impl ExerciserForInputV2Test {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn input_v2_has_no_failures(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 71").trim_indent(), todo!("translate ClassLiteralExpression at Kotlin line 79"))::exercise_input_v2()::assert_empty("\n".to_owned());
    }

    pub fn missing_builder(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 86").trim_indent(), todo!("translate ClassLiteralExpression at Kotlin line 91"))::exercise_input_v2()::assert_contains_labels("INPUT_BUILDER_CLASS_EXISTS".to_owned());
    }

    pub fn missing_builder_build(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 98").trim_indent(), todo!("translate ClassLiteralExpression at Kotlin line 103"))::exercise_input_v2()::assert_contains_labels("INPUT_BUILDER_BUILD_EXISTS".to_owned());
    }

    pub fn missing_builder_setter(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 110").trim_indent(), todo!("translate ClassLiteralExpression at Kotlin line 115"))::exercise_input_v2()::assert_contains_labels("INPUT_BUILDER_SETTER_EXISTS".to_owned());
    }

    pub fn missing_property(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 122").trim_indent(), todo!("translate ClassLiteralExpression at Kotlin line 127"))::exercise_input_v2()::assert_contains_labels("INPUT_PROPERTY_EXISTS".to_owned());
    }

    pub fn missing_to_builder(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 134").trim_indent(), todo!("translate ClassLiteralExpression at Kotlin line 139"))::exercise_input_v2()::assert_contains_labels("INPUT_TOBUILDER_EXISTS".to_owned());
    }

    pub fn missing_getter_impl(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 146").trim_indent(), todo!("translate ClassLiteralExpression at Kotlin line 157"))::exercise_input_v2()::assert_contains_labels("OBJECT_GETTER_VALUE".to_owned());
    }

    pub fn missing_builder_constructor(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 164").trim_indent(), todo!("translate ClassLiteralExpression at Kotlin line 169"))::exercise_input_v2()::assert_contains_labels("INPUT_BUILDER_PUBLIC_CONSTRUCTOR_EXISTS".to_owned());
    }

    pub fn test_arg_input(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 176").trim_indent(), todo!("translate ClassLiteralExpression at Kotlin line 194"))::exercise_arg_input_v2()::assert_empty("\n".to_owned());
    }

    pub fn test_arg_input_with_underscore_type_name(&self) {
        todo!("translate AnnotatedExpression at Kotlin line 200");
    }
}

pub struct ExerciserForInputV2Test_Fixture {
    pub sdl: String,
    pub data_class: KClass<KotlinAny>,
    pub schema: Inferred,
    pub graphql_schema: Inferred,
}

impl ExerciserForInputV2Test_Fixture {
    pub fn new(sdl: String, data_class: KClass<KotlinAny>) -> Self {
        Self { sdl, data_class, schema: create_schema(sdl), graphql_schema: ViaductGraphQLSchema::new(create_graph_ql_schema(sdl)) }
    }

    pub fn exercise_input_v2(&self, check: FailureCollector) -> FailureCollector { check.todo!("translate CallExpression at Kotlin line 31") }

    pub fn exercise_arg_input_v2(&self, check: FailureCollector) -> FailureCollector { check.todo!("translate CallExpression at Kotlin line 47") }
}
