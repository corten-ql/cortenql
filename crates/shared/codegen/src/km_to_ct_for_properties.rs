// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/ct/KmToCtForProperties.kt
use std::collections::{HashMap, HashSet};
use crate::common_utils::INVISIBLE;
use crate::common_utils::VISIBLE;

// Kotlin line 17
pub fn backing_field_name() -> String { todo!("property initialization at Kotlin line 17") }

// Kotlin line 19
fn backing_field_name_for(name: String) -> Inferred { name }

// Kotlin line 21
pub fn add_property_from_km(receiver: CtClass, ctx: CtGenContext, prop_wrapper: KmPropertyWrapper) -> Inferred { ctx.todo!("translate CallExpression at Kotlin line 24") }

// Kotlin line 32
fn add_property_backing_field(receiver: CtClass, prop_wrapper: KmPropertyWrapper, type_ct_class: CtClass) {
    if !prop_wrapper.has_backing_field() { return };
    let property = prop_wrapper.property;
    let cp = self.class_file.const_pool;
    let mut field = CtField::new(type_ct_class, property.backing_field_name, self)::todo!("translate CallExpression at Kotlin line 42");
    todo!("translate SafeQualifiedExpression at Kotlin line 50");
    let needs_nullability_annotation = (property.return_type.return_nullability_annotation != None);
    let inviz = prop_wrapper.annotations_attribute(cp, INVISIBLE, needs_nullability_annotation);
    todo!("translate SafeQualifiedExpression at Kotlin line 53");
    todo!("translate SafeQualifiedExpression at Kotlin line 54");
    self.add_field(field);
}

// Kotlin line 58
fn add_property_getter(receiver: CtClass, ctx: CtGenContext, prop_wrapper: KmPropertyWrapper, type_ct_class: CtClass) {
    let property = prop_wrapper.property;
    let getter_wrapper = prop_wrapper.getter;
    if getter_wrapper.body != None {
        self.add_class_function_from_km(ctx, getter_wrapper);
        return;
    };
    if property.visibility == Visibility::private {
        return;
    };
    let cp = self.class_file.const_pool;
    getter_wrapper.function.todo!("translate CallExpression at Kotlin line 76");
}

// Kotlin line 99
fn add_property_setter(receiver: CtClass, ctx: CtGenContext, prop_wrapper: KmPropertyWrapper, type_ct_class: CtClass) {
    let property = prop_wrapper.property;
    let setter_wrapper = prop_wrapper.setter;
    if setter_wrapper == None { return };
    if setter_wrapper.body != None {
        self.add_class_function_from_km(ctx, setter_wrapper);
        return;
    };
    if property.visibility == Visibility::private {
        return;
    };
    let cp = self.class_file.const_pool;
    let setter = setter_wrapper.function;
    ctx.todo!("translate CallExpression at Kotlin line 121");
}
