// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/CodegenExt.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::custom_class_builder::CustomClassBuilder;
use vd_shared_codegen::km_utils::check_not_null_parameter_expression;
use vd_shared_codegen::names::JavaIdName;
use vd_shared_codegen::common_utils::Km;
use vd_shared_codegen::names::KmName;

// Kotlin line 27
pub fn km_fqn(receiver: String, pkg: KmName) -> KmName { KmName::new(format!("{}/{}", pkg, this)) }

// Kotlin line 34
pub fn add_of_object(receiver: CustomClassBuilder, context_type: KmType) {
    let of_object = nested_class_builder(JavaIdName::new("of".to_owned()), ClassKind::object);
    let builder_km_type = self.km_name.append(".Builder".to_owned()).as_type();
    let block_type = Km::function1::as_type()::todo!("translate CallExpression at Kotlin line 48");
    let invoke_function = KmFunction::new("invoke".to_owned())::todo!("translate CallExpression at Kotlin line 54");
    let builder_java_name = self.km_name.append(".Builder".to_owned()).as_java_name;
    let outer_java_name = self.km_name.as_java_name;
    of_object.add_function(invoke_function, todo!("translate CallExpression at Kotlin line 72"));
}
