// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/ct/SharedUtils.kt
use std::collections::{HashMap, HashSet};
use crate::common_utils::Km;
use crate::common_utils::name;

// Kotlin line 17
pub struct Ct {
    pub boolean: Inferred,
    pub byte: Inferred,
    pub char: Inferred,
    pub double: Inferred,
    pub float: Inferred,
    pub int: Inferred,
    pub long: Inferred,
    pub object: Inferred,
    pub short: Inferred,
    pub void: Inferred,
    pub default_marker: Inferred,
    pub static_public_final: i32,
}

impl Ct {
    pub fn new() -> Self {
        Self { boolean: CtName::new("boolean".to_owned()), byte: CtName::new("byte".to_owned()), char: CtName::new("char".to_owned()), double: CtName::new("double".to_owned()), float: CtName::new("float".to_owned()), int: CtName::new("int".to_owned()), long: CtName::new("long".to_owned()), object: CtName::new("java.lang.Object".to_owned()), short: CtName::new("short".to_owned()), void: CtName::new("void".to_owned()), default_marker: CtName::new("kotlin.jvm.internal.DefaultConstructorMarker".to_owned()), static_public_final: todo!("translate BinaryExpression at Kotlin line 32") }
    }
}

// Kotlin line 37
pub fn km_unit_type() -> Inferred { Km::unit::as_type() }

// Kotlin line 41
pub fn simple_name() -> Inferred { todo!("property initialization at Kotlin line 41") }

// Kotlin line 49
pub fn jvm_return_type() -> KmType { todo!("property initialization at Kotlin line 49") }

// Kotlin line 58
pub fn java_type_name() -> CtName { todo!("property initialization at Kotlin line 58") }

// Kotlin line 62
pub fn java_type_name() -> CtName { todo!("property initialization at Kotlin line 62") }

// Kotlin line 64
pub fn field_jvm_desc() -> String { todo!("property initialization at Kotlin line 64") }

// Kotlin line 68
pub fn jvm_desc() -> String { todo!("property initialization at Kotlin line 68") }

// Kotlin line 72
pub fn java_type_name() -> CtName { todo!("property initialization at Kotlin line 72") }

// Kotlin line 75
pub fn is_java_primitive() -> bool { todo!("property initialization at Kotlin line 75") }

// Kotlin line 81
pub fn java_boxed_type_name() -> CtName { todo!("property initialization at Kotlin line 81") }

// Kotlin line 90
pub fn jvm_desc() -> String { todo!("property initialization at Kotlin line 90") }

// Kotlin line 93
pub fn jvm_return_desc() -> String { todo!("property initialization at Kotlin line 93") }

// Kotlin line 100
pub fn jvm_boxed_desc() -> String { todo!("property initialization at Kotlin line 100") }

// Kotlin line 107
pub fn jvm_method_desc(value_params: Vec<KmValueParameter>, return_type: KmType) -> String {
    let result = StringBuffer::new("(".to_owned());
    value_params.todo!("translate CallExpression at Kotlin line 112");
    result.append(")".to_owned());
    result.append(return_type.jvm_return_desc);
    return result.to_string();
}
