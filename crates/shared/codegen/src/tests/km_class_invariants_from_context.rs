// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/KmClassInvariantsFromContext.kt
use std::collections::{HashMap, HashSet};
use crate::names::KmName;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 9
pub struct KmClassInvariantsFromContext {

}

impl KmClassInvariantsFromContext {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_simple_good_class(&self) {
        let ctx = KmClassFilesBuilder::new();
        ctx.custom_class_builder(ClassKind::class, KmName::new("foo/bar/Baz".to_owned()));
        let check = FailureCollector::new()::todo!("translate CallExpression at Kotlin line 17");
        check.assert_empty_multiline("KmClassFilesBuilder with foo/bar/Baz class should be empty".to_owned());
    }

    pub fn test_simple_bad_class(&self) {
        let ctx = KmClassFilesBuilder::new();
        let check = FailureCollector::new()::todo!("translate CallExpression at Kotlin line 24");
        check.assert_empty_multiline("KmClassFilesBuilder with no class should be empty".to_owned());
    }

    pub fn test_good_supertype(&self) {
        let ctx = KmClassFilesBuilder::new();
        let foo = ctx.custom_class_builder(ClassKind::interface, KmName::new("Foo".to_owned()));
        ctx.custom_class_builder(ClassKind::class, KmName::new("Bar".to_owned())).todo!("translate CallExpression at Kotlin line 32");
        let check = FailureCollector::new()::todo!("translate CallExpression at Kotlin line 35");
        check.assert_empty_multiline("KmClassFilesBuilder with Foo interface should be empty".to_owned());
    }

    pub fn test_bad_supertype(&self) {
        let ctx = KmClassFilesBuilder::new();
        let foo = ctx.custom_class_builder(ClassKind::class, KmName::new("Foo".to_owned()));
        let bar = ctx.custom_class_builder(ClassKind::class, KmName::new("Bar".to_owned()));
        ctx.custom_class_builder(ClassKind::class, KmName::new("Baz".to_owned())).todo!("translate CallExpression at Kotlin line 44");
        let check = FailureCollector::new()::todo!("translate CallExpression at Kotlin line 48");
        todo!("translate BinaryExpression at Kotlin line 49");
    }
}
