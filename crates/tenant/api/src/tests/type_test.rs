// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/reflect/TypeTest.kt
use std::collections::{HashMap, HashSet};
use crate::composite_output::CompositeOutput;

// Kotlin line 7
pub struct TypeTest {

}

impl TypeTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_class(&self) {
        todo!("translate Class at Kotlin line 10");
        let type_ = Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 11"));
        assert_eq!("Foo".to_owned(), type_.name);
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 13"), type_.kcls);
        assert_eq!(Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 14"))::hash_code(), Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 14"))::hash_code());
    }
}
