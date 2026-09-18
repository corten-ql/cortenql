// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/ClassLoaderTests.kt
use std::collections::{HashMap, HashSet};
use crate::names::JavaBinaryName;
use crate::common_utils::Km;
use crate::names::KmName;

// Kotlin line 23
pub trait ClBasicInterface {
    fn fn_(&self, a: String) -> String;
}

// Kotlin line 27
pub struct ClassLoaderTests {

}

impl ClassLoaderTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn basic_good_interface_test(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("ActualBasicInterface".to_owned())).todo!("translate CallExpression at Kotlin line 31");
        let c = km_ctx.load_class(JavaBinaryName::new("ActualBasicInterface".to_owned()));
        let i = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 45");
        assert_eq!(i.fn_("foo".to_owned()), "foo".to_owned());
    }

    pub fn basic_good_class_test(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("ActualBasicClass".to_owned())).todo!("translate CallExpression at Kotlin line 56");
        let c = km_ctx.load_class(JavaBinaryName::new("ActualBasicClass".to_owned()));
        let i = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 70");
        assert_eq!(i.fn_("foo".to_owned()), "foo".to_owned());
    }

    pub fn missing_method(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("MissingMethod".to_owned())).todo!("translate CallExpression at Kotlin line 77");
        let c = km_ctx.load_class(JavaBinaryName::new("MissingMethod".to_owned()));
        let i = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 81");
        todo!("translate CallExpression at Kotlin line 82");
    }

    pub fn wrong_return_type(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("WrongReturnType".to_owned())).todo!("translate CallExpression at Kotlin line 90");
        let c = km_ctx.load_class(JavaBinaryName::new("WrongReturnType".to_owned()));
        let err = todo!("translate CallExpression at Kotlin line 105");
        assert!(todo!("translate PostfixExpression at Kotlin line 109").starts_with("Bad return type".to_owned()));
    }

    pub fn wrong_argument_type(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("WrongArgumentType".to_owned())).todo!("translate CallExpression at Kotlin line 115");
        let c = km_ctx.load_class(JavaBinaryName::new("WrongArgumentType".to_owned()));
        todo!("translate CallExpression at Kotlin line 129");
    }

    pub fn suspend_fun_test(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        let ret_type = km_list_of_type(Km::string::as_type());
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("SuspendFunTest".to_owned())).todo!("translate CallExpression at Kotlin line 143");
        let c = km_ctx.load_class(JavaBinaryName::new("SuspendFunTest".to_owned()));
        let i = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 161");
        todo!("translate BinaryExpression at Kotlin line 162");
    }

    pub fn default_impls_test(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::interface, KmName::new("InterfaceWithDefaultMethods".to_owned())).todo!("translate CallExpression at Kotlin line 174");
        let c = km_ctx.load_class(JavaBinaryName::new("InterfaceWithDefaultMethods".to_owned()));
        todo!("translate BinaryExpression at Kotlin line 183");
        let default_impls = c.declared_classes[0];
        todo!("translate BinaryExpression at Kotlin line 185");
        let declared_methods = default_impls.declared_methods.todo!("translate CallExpression at Kotlin line 186");
        let expected_methods = if todo!("translate ClassLiteralExpression at Kotlin line 187").java.declared_classes.todo!("translate CallExpression at Kotlin line 187") {
            vec!["hello".to_owned(), "world".to_owned()];
        } else {
            vec!["world".to_owned()];
        };
        todo!("translate BinaryExpression at Kotlin line 192");
    }
}

pub struct ClassLoaderTests_BasicClass {

}

impl ClassLoaderTests_BasicClass {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn fn_(&self, a: String) -> String { todo!("missing body at Kotlin line 50") }
}

pub trait ClassLoaderTests_InterfaceWithSuspendFun {
    async fn fn_(&self, a: Vec<String>) -> Vec<String>;
}

pub trait ClassLoaderTests_ClInterfaceWithDefaultImpls {
    fn hello(&self, a: String) -> String { "hello".to_owned() }
}
