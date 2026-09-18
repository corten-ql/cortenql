// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/ct/KmToCtForObjects.kt
use std::collections::{HashMap, HashSet};
use crate::common_utils::Km;

// Kotlin line 11
pub fn km_to_ct_object(receiver: CtGenContext, km_class_wrapper: KmClassWrapper) -> CtClass {
    km_class_wrapper.constructors.to_list().todo!("translate CallExpression at Kotlin line 33");
    let km_name = km_class_wrapper.km_class.km_name;
    let java_binary_name = km_name.as_java_binary_name;
    let result = get_class(java_binary_name);
    result.class_file.access_flags = km_class_wrapper.km_class.jvm_access_flags;
    result.apply_supers(self, km_class_wrapper);
    CtField::make(format!("public static final {} INSTANCE = new {}();", java_binary_name, java_binary_name), result)::todo!("translate CallExpression at Kotlin line 52")::todo!("translate CallExpression at Kotlin line 63");
    km_class_wrapper.constructors.todo!("translate CallExpression at Kotlin line 67");
    km_class_wrapper.properties.todo!("translate CallExpression at Kotlin line 70");
    km_class_wrapper.functions.todo!("translate CallExpression at Kotlin line 73");
    return result;
}

// Kotlin line 80
pub fn km_to_ct_companion_object(receiver: CtGenContext, km_class_wrapper: KmClassWrapper, outer: KmClassWrapper) -> CtClass {
    let km_name = km_class_wrapper.km_class.km_name;
    let java_binary_name = km_name.as_java_binary_name;
    let result = get_class(java_binary_name);
    result.class_file.access_flags = km_class_wrapper.km_class.jvm_access_flags;
    result.apply_supers(self, km_class_wrapper);
    km_class_wrapper.constructors.todo!("translate CallExpression at Kotlin line 90");
    result.declared_constructors.todo!("translate CallExpression at Kotlin line 93");
    km_class_wrapper.properties.todo!("translate CallExpression at Kotlin line 96");
    km_class_wrapper.functions.todo!("translate CallExpression at Kotlin line 99");
    let outer_class = get_class(outer.km_class.km_name.as_java_binary_name);
    let companion_name = check_not_null(outer.km_class.companion_object);
    CtField::make(format!("public static final {} {} = new {}();", java_binary_name, companion_name, java_binary_name), outer_class)::todo!("translate CallExpression at Kotlin line 110")::todo!("translate CallExpression at Kotlin line 120");
    return result;
}
