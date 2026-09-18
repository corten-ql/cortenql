// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/WrapUtils.kt
use std::collections::{HashMap, HashSet};
use crate::type_::Type;
use crate::input::Input;
use crate::object::Object;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_object::EngineObject;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::ir::IR;

// Kotlin line 16
pub fn wrap_enum(ctx: InternalContext, type_: GraphQLEnumType, value: KotlinAny) -> Option<Enum<KotlinAny>> {
    let enum_class = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 25");
    if enum_class.is_instance(value) { return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 26") };
    let value_string = value.to_string();
    return todo!("translate TryExpression at Kotlin line 29");
}

// Kotlin line 40
pub fn wrap_input_object<T>(ctx: InternalContext, type_: Type<T>, graph_ql_type: GraphQLInputObjectType, value: HashMap<String, Option<KotlinAny>>) -> T {
    let cls = type_.kcls;
    let ctor = cls.java.declared_constructors.todo!("translate CallExpression at Kotlin line 50").todo!("translate CallExpression at Kotlin line 55");
    todo!("translate AnnotatedExpression at Kotlin line 59");
}

// Kotlin line 63
pub fn wrap_output_object<T>(ctx: InternalContext, type_: Type<T>, value: EngineObject) -> T {
    todo!("translate CallExpression at Kotlin line 70");
    let cls = type_.kcls;
    todo!("translate CallExpression at Kotlin line 75");
    return todo!("translate PostfixExpression at Kotlin line 79").call(ctx, value);
}

// Kotlin line 82
pub fn as_any_conv() -> Conv<Option<KotlinAny>, Value> { todo!("property initialization at Kotlin line 82") }
