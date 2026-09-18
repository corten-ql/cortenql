// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ExerciserForInputV2.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::input_type_factory::InputTypeFactory;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::tests::execution_context_mocks::MockExecutionContext;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;

// Kotlin line 15
pub fn exercise_arg_input_v2(receiver: Exerciser, field: Field, schema: ViaductGraphQLSchema) {
    let argument_name = cfg.argument_type_name(field);
    let input_clazz = check.todo!("translate CallExpression at Kotlin line 20");
    input_clazz.unwrap_or_else(|| return);
    let builder_clazz = check.todo!("translate CallExpression at Kotlin line 24");
    builder_clazz.unwrap_or_else(|| return);
    exercise_builder_roundtrip(input_clazz, builder_clazz, field.args, build_graphql_input_object_type(field, schema), schema);
}

// Kotlin line 37
pub fn exercise_input_v2(receiver: Exerciser, expected: Input, schema: ViaductGraphQLSchema) {
    let input_clazz = check.todo!("translate CallExpression at Kotlin line 41");
    input_clazz.unwrap_or_else(|| return);
    let builder_clazz = check.todo!("translate CallExpression at Kotlin line 45");
    builder_clazz.unwrap_or_else(|| return);
    let public_builder_ctor = builder_clazz.constructors.todo!("translate CallExpression at Kotlin line 49");
    check.is_not_null(public_builder_ctor, "INPUT_BUILDER_PUBLIC_CONSTRUCTOR_EXISTS".to_owned());
    exercise_input_value_builder_contract(builder_clazz, input_clazz);
    exercise_of_object(input_clazz.kotlin);
    exercise_builder_roundtrip(input_clazz, builder_clazz, expected.fields, schema.schema.get_type_as(expected.name), schema);
    exercise_reflection_object(input_clazz.kotlin, expected);
}

// Kotlin line 67
fn exercise_input_value_builder_contract(receiver: Exerciser, builder_clazz: Class<KotlinAny>, input_clazz: Class<KotlinAny>) {
    let input_value_builder_interface = builder_clazz.interfaces.todo!("translate CallExpression at Kotlin line 72");
    check.is_not_null(input_value_builder_interface, "INPUT_BUILDER_IMPLEMENTS_INPUT_VALUE_BUILDER".to_owned());
}

// Kotlin line 78
fn exercise_of_object(receiver: Exerciser, cls: KClass<KotlinAny>) {
    check.todo!("translate CallExpression at Kotlin line 79");
}

// Kotlin line 87
fn exercise_builder_roundtrip(receiver: Exerciser, input_clazz: Class<KotlinAny>, builder_clazz: Class<KotlinAny>, fields: Vec<HasDefaultValue>, graph_ql_input_object_type: GraphQLInputObjectType, schema: ViaductGraphQLSchema) {
    let input_ctor = input_clazz.declared_constructors.todo!("translate CallExpression at Kotlin line 94");
    check.is_not_null(input_ctor, "INPUT_CONSTRUCTOR_EXISTS".to_owned());
    input_ctor.unwrap_or_else(|| return);
    let to_builder_func = input_clazz.declared_methods.todo!("translate CallExpression at Kotlin line 98");
    check.is_not_null(to_builder_func, "INPUT_TOBUILDER_EXISTS".to_owned());
    to_builder_func.unwrap_or_else(|| return);
    let builder_ctor = builder_clazz.constructors.todo!("translate CallExpression at Kotlin line 102");
    check.is_not_null(builder_ctor, "INPUT_BUILDER_CONSTRUCTOR_EXISTS".to_owned());
    builder_ctor.unwrap_or_else(|| return);
    let build_func = builder_clazz.declared_methods.todo!("translate CallExpression at Kotlin line 110");
    check.is_not_null(build_func, "INPUT_BUILDER_BUILD_EXISTS".to_owned());
    build_func.unwrap_or_else(|| return);
    let context = MockExecutionContext::create(schema, class_loader);
    let builder = builder_ctor.new_instance(context, graph_ql_input_object_type, java.util.LinkedHashMap::new());
    let exp_values = fields.todo!("translate CallExpression at Kotlin line 120").to_map();
    let actual_input = build_func.invoke(builder);
    compare_field_values(exp_values, actual_input, fields, input_clazz);
    let builder1 = to_builder_func.invoke(actual_input);
    let actual_input1 = build_func.invoke(builder1);
    check.is_equal_to(actual_input, actual_input1, "INPUT_TOBUILDER_ROUNDTRIP".to_owned());
}

// Kotlin line 142
fn compare_field_values(receiver: Exerciser, expected: HashMap<String, Option<KotlinAny>>, actual: Option<KotlinAny>, fields: Vec<HasDefaultValue>, input_clazz: Class<KotlinAny>) {
    fields.todo!("translate CallExpression at Kotlin line 148");
}

// Kotlin line 178
fn build_graphql_input_object_type(field: Field, schema: ViaductGraphQLSchema) -> GraphQLInputObjectType { InputTypeFactory::arguments_input_type(cfg.argument_type_name(field.containing_def.name, field.name), field.containing_def.name, field.name, schema) }
