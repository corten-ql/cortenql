// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/utils/CommonUtils.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 15
pub struct Km {
    pub any: Inferred,
    pub array: Inferred,
    pub boolean: Inferred,
    pub byte: Inferred,
    pub char: Inferred,
    pub double: Inferred,
    pub enum_: Inferred,
    pub float: Inferred,
    pub function1: Inferred,
    pub int: Inferred,
    pub kclass: Inferred,
    pub list: Inferred,
    pub long: Inferred,
    pub map: Inferred,
    pub mutable_map: Inferred,
    pub short: Inferred,
    pub string: Inferred,
    pub unit: Inferred,
    pub not_null: Inferred,
}

impl Km {
    pub fn new() -> Self {
        Self { any: KmName::new("kotlin/Any".to_owned()), array: KmName::new("kotlin/Array".to_owned()), boolean: KmName::new("kotlin/Boolean".to_owned()), byte: KmName::new("kotlin/Byte".to_owned()), char: KmName::new("kotlin/Char".to_owned()), double: KmName::new("kotlin/Double".to_owned()), enum_: KmName::new("kotlin/Enum".to_owned()), float: KmName::new("kotlin/Float".to_owned()), function1: KmName::new("kotlin/Function1".to_owned()), int: KmName::new("kotlin/Int".to_owned()), kclass: KmName::new("kotlin/reflect/KClass".to_owned()), list: KmName::new("kotlin/collections/List".to_owned()), long: KmName::new("kotlin/Long".to_owned()), map: KmName::new("kotlin/collections/Map".to_owned()), mutable_map: KmName::new("kotlin/collections/MutableMap".to_owned()), short: KmName::new("kotlin/Short".to_owned()), string: KmName::new("kotlin/String".to_owned()), unit: KmName::new("kotlin/Unit".to_owned()), not_null: KmName::new("org/jetbrains/annotations/NotNull".to_owned()) }
    }
}

// Kotlin line 41
pub fn name() -> KmName { todo!("property initialization at Kotlin line 41") }

// Kotlin line 47
pub fn default_impls() -> KmName { todo!("property initialization at Kotlin line 47") }

// Kotlin line 49
pub const VISIBLE: bool = true;

// Kotlin line 53
pub const INVISIBLE: bool = false;

// Kotlin line 55
pub const DEFAULT_IMPLS: &'static str = "DefaultImpls";

// Kotlin line 58
pub fn refs() -> HashSet<KmName> { todo!("property initialization at Kotlin line 58") }

// Kotlin line 59
pub fn refs() -> HashSet<KmName> { todo!("property initialization at Kotlin line 59") }

// Kotlin line 60
pub fn refs() -> HashSet<KmName> { todo!("property initialization at Kotlin line 60") }

// Kotlin line 61
pub fn refs() -> HashSet<KmName> { todo!("property initialization at Kotlin line 61") }

// Kotlin line 62
pub fn refs() -> HashSet<KmName> { todo!("property initialization at Kotlin line 62") }

// Kotlin line 63
pub fn refs() -> HashSet<KmName> { todo!("property initialization at Kotlin line 63") }

// Kotlin line 68
pub fn refs() -> HashSet<KmName> { todo!("property initialization at Kotlin line 68") }

// Kotlin line 77
pub fn refs() -> HashSet<KmName> { todo!("property initialization at Kotlin line 77") }

// Kotlin line 79
pub fn refs() -> HashSet<KmName> { todo!("property initialization at Kotlin line 79") }
