// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/ct/KmToCtForEnum.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 14
pub fn enum_value_access_flags() -> Inferred { todo!("translate BinaryExpression at Kotlin line 15") }

// Kotlin line 17
pub fn enum_synthetic_values_access_flags() -> Inferred { todo!("translate BinaryExpression at Kotlin line 18") }

// Kotlin line 20
pub const ENUM_CONSTRUCTOR_DESCRIPTOR: &'static str = "(Ljava/lang/String;I)V";

// Kotlin line 22
pub fn km_to_ct_enum(receiver: CtGenContext, km_class_wrapper: KmClassWrapper, outer: Option<KmClassWrapper>) -> CtClass {
    if outer != None {
        todo!("map exception to Result at Kotlin line 65");
    };
    let km_name = km_class_wrapper.km_class.km_name;
    let jvm_name = km_name.as_jvm_name;
    let java_binary_name = km_name.as_java_binary_name;
    let java_name = km_name.as_java_name.to_string();
    let result = get_class(java_binary_name);
    result.apply_supers(self, km_class_wrapper);
    let enum_array_ct_class = get_class(CtName::new(format!("{}[]", java_binary_name)));
    let entry_descriptor = Descriptor::of(jvm_name);
    let values_array_descriptor = Descriptor::of(enum_array_ct_class);
    let values_descriptor = format!("(){}", values_array_descriptor);
    result.class_file.todo!("translate CallExpression at Kotlin line 79");
    todo!("translate CallExpression at Kotlin line 105");
    todo!("translate CallExpression at Kotlin line 127");
    todo!("translate CallExpression at Kotlin line 137");
    todo!("translate CallExpression at Kotlin line 152");
    todo!("translate CallExpression at Kotlin line 162");
    return result;
}
