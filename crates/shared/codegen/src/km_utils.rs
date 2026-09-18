// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/km/KmUtils.kt
use std::collections::{HashMap, HashSet};
use crate::shared_utils::is_java_primitive;
use crate::ct_utils::km_to_jvm_boxed_name;
use crate::names::JavaName;
use crate::common_utils::Km;
use crate::names::KmName;
use crate::common_utils::name;
use vd_shared_utils::tools_string_extensions::capitalize;

// Kotlin line 21
pub fn check_not_null_parameter_expression(type_: KmType, position: i32, name: String) -> Option<String> {
    if type_.is_nullable || type_.is_java_primitive {
        return None;
    };
    return todo!("translate StringTemplateExpression at Kotlin line 35");
}

// Kotlin line 38
pub fn check_not_null_parameter_expressions(params: Vec<KmValueParameter>) -> Inferred { todo!("translate CallExpression at Kotlin line 39") }

// Kotlin line 45
pub fn check_not_null_expression(type_: KmType, to_check: String) -> Option<String> {
    if type_.is_nullable || type_.is_java_primitive {
        return None;
    };
    return format!("kotlin.jvm.internal.Intrinsics.checkNotNull((Object){}, ", to_check) + todo!("translate StringTemplateExpression at Kotlin line 58");
}

// Kotlin line 61
pub fn boxing_expression(type_: KmType, expression: String) -> String {
    if !type_.is_java_primitive {
        return expression;
    };
    return todo!("translate WhenExpression at Kotlin line 72");
}

// Kotlin line 85
pub fn cast_object_expression(type_: KmType, expression: String) -> String {
    if !type_.is_java_primitive {
        return todo!("translate StringTemplateExpression at Kotlin line 93");
    };
    return todo!("translate WhenExpression at Kotlin line 96");
}

// Kotlin line 109
pub fn km_alias_type(type_name: KmName, alias: KmType) -> Inferred { type_name.as_type().todo!("translate CallExpression at Kotlin line 112") }

// Kotlin line 114
pub fn km_list_of_type(km_type: KmType, nullable: bool) -> KmType { Km::list::as_type()::todo!("translate CallExpression at Kotlin line 118") }

// Kotlin line 123
pub fn is_input_type_for(receiver: KmType, return_type: KmType) -> Option<String> {
    if arguments.len() != return_type.arguments.len() {
        return todo!("translate StringTemplateExpression at Kotlin line 128");
    };
    let this_c = classifier;
    if todo!("translate IsExpression at Kotlin line 131") {
        return todo!("translate StringTemplateExpression at Kotlin line 132");
    };
    let return_c = return_type.classifier;
    if todo!("translate IsExpression at Kotlin line 135") {
        return todo!("translate StringTemplateExpression at Kotlin line 136");
    };
    if this_c.name != return_c.name {
        return todo!("translate StringTemplateExpression at Kotlin line 139");
    };
    arguments.zip(return_type.arguments).todo!("translate CallExpression at Kotlin line 142");
    return None;
}

// Kotlin line 156
pub fn boxed_java_name(receiver: KmType) -> JavaName { JavaName::new(km_to_jvm_boxed_name(self.name).replace('$', '.').replace('/', '.')) }

// Kotlin line 158
pub fn kotlin_type_string() -> String { todo!("property initialization at Kotlin line 158") }

// Kotlin line 189
pub fn getter_name(property_name: String) -> String { if starts_with_is(property_name) { property_name } else { todo!("translate StringTemplateExpression at Kotlin line 189") } }

// Kotlin line 191
pub fn setter_name(property_name: String) -> String {
    let set_name = if starts_with_is(property_name) { property_name.drop(2) } else { property_name.capitalize() };
    return format!("set{}", set_name);
}

// Kotlin line 196
fn starts_with_is(s: String) -> bool {
    if s.len() < 3 { return false };
    return s.starts_with("is".to_owned()) && !s[2].is_lower_case();
}
