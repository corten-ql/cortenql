// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/types/EnumTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct EnumTest {

}

impl EnumTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_enum_from(&self) {
        let a = Enum::enum_from(todo!("translate ClassLiteralExpression at Kotlin line 9"), "A".to_owned());
        assert(a == TestEnum::a);
        let b = Enum::enum_from(todo!("translate ClassLiteralExpression at Kotlin line 11"), "B".to_owned());
        assert(b == TestEnum::b);
        let c = Enum::enum_from(todo!("translate ClassLiteralExpression at Kotlin line 13"), "C".to_owned());
        assert(c == TestEnum::c);
        todo!("translate CallExpression at Kotlin line 15");
    }
}

// Kotlin line 21
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestEnum {
    A,
    B,
    C
}
