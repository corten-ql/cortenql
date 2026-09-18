// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ExerciserForObjectV2.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::object_base::ObjectBase;
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_tenant_api::tests::execution_context_mocks::execution_context;
use vd_shared_codegen::km_utils::getter_name;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use crate::config::cfg;

// Kotlin line 20
pub async fn exercise_object_v2(receiver: Exerciser, expected: Object, schema: ViaductGraphQLSchema) {
    if todo!("translate BinaryExpression at Kotlin line 24") { return };
    let cls = check.todo!("translate CallExpression at Kotlin line 25");
    cls.unwrap_or_else(|| return);
    let builder_cls = check.todo!("translate CallExpression at Kotlin line 29");
    builder_cls.unwrap_or_else(|| return);
    exercise_builder_roundtrip(expected, schema);
    exercise_of_object(cls.kotlin);
    exercise_reflection_object(cls.kotlin, expected);
}

// Kotlin line 38
fn exercise_of_object(receiver: Exerciser, cls: KClass<KotlinAny>) {
    check.todo!("translate CallExpression at Kotlin line 39");
}

// Kotlin line 47
async fn exercise_builder_roundtrip(receiver: Exerciser, expected: Object, schema: ViaductGraphQLSchema) {
    let obj_clazz = class_resolver.main_class_for(expected.name);
    let obj_ctor = obj_clazz.constructors.todo!("translate CallExpression at Kotlin line 52");
    check.is_not_null(obj_ctor, "OBJECT_CONSTRUCTOR".to_owned());
    obj_ctor.unwrap_or_else(|| return);
    let builder_clazz = class_resolver.v2_builder_class_for(expected.name);
    let builder_ctor = builder_clazz.constructors.todo!("translate CallExpression at Kotlin line 61");
    check.is_not_null(builder_ctor, "OBJECT_BUILDER_CONSTRUCTOR".to_owned());
    builder_ctor.unwrap_or_else(|| return);
    let builder = builder_ctor.new_instance(MockInternalContext::new(schema, GlobalIDCodecDefault, reflection_loader_for_class_resolver(class_resolver))::execution_context);
    let exp_values = expected.fields.todo!("translate CallExpression at Kotlin line 75").to_map();
    let build_func = builder_clazz.declared_methods.todo!("translate CallExpression at Kotlin line 87");
    check.is_not_null(build_func, "OBJECT_BUILDER_BUILD".to_owned());
    build_func.unwrap_or_else(|| return);
    let obj_from_builder = build_func.invoke(builder);
    expected.fields.todo!("translate CallExpression at Kotlin line 92");
}

// Kotlin line 156
fn unwrap_list(result: Vec<Option<KotlinAny>>) -> Option<KotlinAny> {
    return result.todo!("translate CallExpression at Kotlin line 157");
}

// Kotlin line 168
fn list_depth(result: Vec<Option<KotlinAny>>) -> i32 {
    return result.todo!("translate CallExpression at Kotlin line 169").max();
}
