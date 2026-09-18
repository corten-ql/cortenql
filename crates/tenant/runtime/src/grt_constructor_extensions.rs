// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/GRTConstructorExtensions.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::input_type_factory::InputTypeFactory;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::input::Input;
use vd_tenant_api::input_like::InputLike;
use vd_tenant_api::object::Object;
use vd_engine_api::engine_object::EngineObject;

// Kotlin line 18
pub fn get_grt_constructor<T>(receiver: KClass<T>) -> KFunction<T> { todo!("translate CallExpression at Kotlin line 30").require_valid_grt_constructor_for(self) }

// Kotlin line 34
fn get_grt_constructor<T>(receiver: KClass<T>, kind: KClass<KotlinAny>) -> KFunction<T> { todo!("translate CallExpression at Kotlin line 36").require_valid_grt_constructor_for(self, kind) }

// Kotlin line 40
pub fn to_object_grt<T>(receiver: EngineObject, internal_context: InternalContext, kcls: KClass<T>) -> T {
    todo!("translate CallExpression at Kotlin line 50");
    todo!("translate CallExpression at Kotlin line 53");
    return kcls.get_grt_constructor(todo!("translate ClassLiteralExpression at Kotlin line 56")).call(internal_context, self);
}

// Kotlin line 59
pub fn to_input_like_grt<T>(receiver: HashMap<String, Option<KotlinAny>>, internal_context: InternalContext, kcls: KClass<T>, type_name: Option<String>, field_name: Option<String>) -> T {
    if kcls == todo!("translate ClassLiteralExpression at Kotlin line 72") {
        todo!("translate AnnotatedExpression at Kotlin line 73");
    };
    let input_type = todo!("translate WhenExpression at Kotlin line 77");
    return kcls.get_grt_constructor(todo!("translate ClassLiteralExpression at Kotlin line 87")).call(internal_context, self, input_type);
}

// Kotlin line 90
pub fn require_valid_grt_constructor_for<T>(receiver: KFunction<T>, kcls: KClass<T>) -> KFunction<T> {
    let kind = todo!("translate WhenExpression at Kotlin line 96");
    return self.require_valid_grt_constructor_for(kcls, kind);
}

// Kotlin line 104
fn require_valid_grt_constructor_for<T>(receiver: KFunction<T>, kcls: KClass<T>, kind: KClass<KotlinAny>) -> KFunction<T> {
    if kcls.has_annotation() { return self };
    todo!("translate CallExpression at Kotlin line 111");
    let classifiers = self.value_parameters.todo!("translate CallExpression at Kotlin line 119");
    todo!("translate WhenExpression at Kotlin line 120");
    return self;
}
