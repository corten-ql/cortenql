// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ExerciserUtils.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::reflection_loader::ReflectionLoader;
use vd_shared_invariants::failure_collector::FailureCollector;
use crate::tests::value_base::ValueBase;

// Kotlin line 10
pub fn try_resolve_class(receiver: FailureCollector, msg: String, class_resolver: ClassResolver, fn_: Inferred) -> Option<Class<KotlinAny>> {
    let mut c: Option<Class<KotlinAny>> = None;
    self.todo!("translate CallExpression at Kotlin line 16");
    return c;
}

// Kotlin line 22
pub fn has_method(receiver: FailureCollector, msg: String, actual_class: Class<KotlinAny>, method_filter: Box<dyn Fn(Method) -> bool>) -> Option<Method> {
    return todo!("translate TryExpression at Kotlin line 27");
}

// Kotlin line 35
pub fn are_instances_of(receiver: FailureCollector, msg: String, expected_classes: Vec<Class<KotlinAny>>, actuals: Option<KotlinAny>) -> bool {
    if !is_equal_to(expected_classes.len(), actuals.len(), "{0}: expected ({1}) and actual ({2}) must match".to_owned(), vec![msg, expected_classes.len().to_string(), actuals.len().to_string()]) {
        return false;
    };
    let mut result = true;
    todo!("translate ForExpression at Kotlin line 50");
    return result;
}

// Kotlin line 58
pub fn with_nested_class(receiver: FailureCollector, outer: KClass<KotlinAny>, nested_simple_name: String, check_label: String, fn_: Box<dyn Fn(KClass<KotlinAny>) -> ()>) {
    let nested = outer.nested_classes.todo!("translate CallExpression at Kotlin line 68");
    if is_not_null(nested, check_label) {
        fn_(todo!("translate PostfixExpression at Kotlin line 70"));
    };
}

// Kotlin line 74
pub fn with_object_instance<T>(receiver: FailureCollector, cls: KClass<T>, check_label: String, fn_: Box<dyn Fn(T) -> ()>) {
    let obj = cls.object_instance;
    if is_not_null(obj, check_label) {
        fn_(todo!("translate PostfixExpression at Kotlin line 85"));
    };
}

// Kotlin line 89
pub fn with_property<T>(receiver: FailureCollector, instance: KotlinAny, prop_name: String, check_label: String, fn_: Box<dyn Fn(T) -> ()>) {
    let cls = todo!("translate ClassLiteralExpression at Kotlin line 99");
    let prop = cls.member_properties.todo!("translate CallExpression at Kotlin line 100");
    if is_not_null(prop, check_label) {
        let value = todo!("translate PostfixExpression at Kotlin line 102").getter.call(instance);
        if is_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 103"), value, check_label) {
            fn_(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 104"));
        };
    };
}

// Kotlin line 109
pub fn to_map(receiver: ValueBase) -> HashMap<String, Option<KotlinAny>> { all_field_names.associate_with(todo!("translate CallableReferenceExpression at Kotlin line 109")).to_map() }

// Kotlin line 111
pub fn reflection_loader_for_class_resolver(class_resolver: ClassResolver) -> ReflectionLoader { todo!("translate ObjectLiteralExpression at Kotlin line 112") }
