// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/Utils.kt
use std::collections::{HashMap, HashSet};
use crate::class_diff::ClassDiff;
use crate::names::JavaBinaryName;
use crate::common_utils::Km;
use crate::names::KmName;

// Kotlin line 17
pub fn as_java_binary_name() -> JavaBinaryName { todo!("property initialization at Kotlin line 17") }

// Kotlin line 20
pub fn as_km_name() -> KmName { todo!("property initialization at Kotlin line 20") }

// Kotlin line 22
pub fn km_name() -> KmName { todo!("property initialization at Kotlin line 22") }

// Kotlin line 28
pub fn km_type() -> KmType { todo!("property initialization at Kotlin line 28") }

// Kotlin line 31
pub fn array_km_type_of(element_type: KmType, nullable: bool) -> KmType { Km::array::as_type()::todo!("translate CallExpression at Kotlin line 35") }

// Kotlin line 40
pub fn map_km_type_of(key_type: KmType, value_type: KmType, nullable: bool) -> KmType { KmName::new("kotlin/collections/Map".to_owned())::todo!("translate CallExpression at Kotlin line 46")::todo!("translate CallExpression at Kotlin line 48") }

// Kotlin line 53
pub fn load_class(receiver: KmClassFilesBuilder, java_fqn: JavaBinaryName) -> Class<KotlinAny> { build_class_loader().load_class(java_fqn.to_string()) }

// Kotlin line 59
pub fn assert_no_diff(receiver: KmClassFilesBuilder, expected: KClass<KotlinAny>, actual_name: String, expected_pkg: String, actuals_pkg: String) {
    let actual = self.build_class_loader().load_class(actual_name);
    let class_diff = ClassDiff::new(expected_pkg, actuals_pkg, self.class_pool);
    class_diff.compare(expected.java, actual);
    if !class_diff.diffs.is_empty {
        let result = StringBuilder::new("Violations found:\n".to_owned());
        class_diff.diffs.to_multiline_string(result);
        result.append(todo!("translate StringTemplateExpression at Kotlin line 72"));
        todo!("map exception to Result at Kotlin line 73");
    };
}

// Kotlin line 77
pub fn add_empty_ctor(receiver: CustomClassBuilder) {
    self.add_constructor(KmConstructor::new()::todo!("translate CallExpression at Kotlin line 79"), "{}".to_owned());
}
