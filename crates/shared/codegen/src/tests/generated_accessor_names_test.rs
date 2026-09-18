// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/GeneratedAccessorNamesTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct GeneratedAccessorNamesTest {
    suffixes: Inferred,
}

impl GeneratedAccessorNamesTest {
    pub fn new() -> Self {
        Self { suffixes: vec!["OrThrow".to_owned(), "".to_owned()] }
    }

    pub fn strict_suffix_collision_is_rejected(&self) {
        let error = todo!("translate CallExpression at Kotlin line 16");
        assert!(todo!("translate PostfixExpression at Kotlin line 23").contains("type `Example`".to_owned()), error.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 24").contains("fields `foo` and `fooOrThrow` both generate `getFooOrThrow`".to_owned()), error.message);
    }

    pub fn a_field_whose_name_ends_in_or_null_is_accepted(&self) {
        todo!("translate CallExpression at Kotlin line 30");
    }

    pub fn is_prefixed_collision_is_rejected(&self) {
        let error = todo!("translate CallExpression at Kotlin line 45");
        assert!(todo!("translate PostfixExpression at Kotlin line 52").contains("both generate `isReadyOrThrow`".to_owned()), error.message);
    }

    pub fn case_only_collision_is_rejected_once(&self) {
        let error = todo!("translate CallExpression at Kotlin line 58");
        assert!(todo!("translate PostfixExpression at Kotlin line 65").contains("fields `foo` and `Foo` both generate".to_owned()), error.message);
        assert_eq!(1, Regex::new("both generate".to_owned())::find_all(todo!("translate PostfixExpression at Kotlin line 66"))::count(), error.message);
    }

    pub fn duplicate_suffixes_are_rejected(&self) {
        let error = todo!("translate CallExpression at Kotlin line 75");
        assert!(todo!("translate PostfixExpression at Kotlin line 82").contains("Duplicate accessor suffixes".to_owned()), error.message);
    }

    pub fn all_collisions_are_reported(&self) {
        let error = todo!("translate CallExpression at Kotlin line 87");
        assert!(todo!("translate PostfixExpression at Kotlin line 99").contains("both generate `getFooOrThrow`".to_owned()), error.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 100").contains("both generate `isReadyOrThrow`".to_owned()), error.message);
    }

    pub fn suffix_named_field_without_a_sibling_is_accepted(&self) {
        todo!("translate CallExpression at Kotlin line 106");
    }

    pub fn ordinary_fields_are_accepted(&self) {
        todo!("translate CallExpression at Kotlin line 117");
    }
}
