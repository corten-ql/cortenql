// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/InterdependentCompilationTest.kt
use std::collections::{HashMap, HashSet};
use crate::names::JavaIdName;
use crate::common_utils::Km;
use crate::names::KmName;

// Kotlin line 18
pub struct InterdependentCompilationTest {

}

impl InterdependentCompilationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn interdependent_class_functions(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("pkg/Foo".to_owned())).todo!("translate CallExpression at Kotlin line 27");
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("pkg/Bar".to_owned())).todo!("translate CallExpression at Kotlin line 39");
        let loader = km_ctx.build_class_loader();
        let foo_cls = loader.load_class("pkg.Foo".to_owned());
        let bar_cls = loader.load_class("pkg.Bar".to_owned());
        let foo = foo_cls.declared_constructors.todo!("translate CallExpression at Kotlin line 54").new_instance();
        let get_bar = foo_cls.get_declared_method("bar".to_owned());
        let bar = get_bar.invoke(foo);
        assert!(bar_cls.is_instance(bar));
        let foo2 = bar_cls.get_declared_method("foo".to_owned()).invoke(bar);
        assert!(foo_cls.is_instance(foo2));
    }

    pub fn interdependent_properties(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("Foo".to_owned())).todo!("translate CallExpression at Kotlin line 71");
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("Bar".to_owned())).todo!("translate CallExpression at Kotlin line 88");
        let loader = km_ctx.build_class_loader();
        let foo_cls = loader.load_class("Foo".to_owned());
        let bar_cls = loader.load_class("Bar".to_owned());
        let foo = foo_cls.declared_constructors.todo!("translate CallExpression at Kotlin line 108").new_instance();
        let get_bar = foo_cls.get_declared_method("getBar".to_owned());
        let bar = get_bar.invoke(foo);
        assert!(bar_cls.is_instance(bar));
        let foo2 = bar_cls.get_declared_method("getFoo".to_owned()).invoke(bar);
        assert!(foo_cls.is_instance(foo2));
    }

    pub fn interdependent_constructors(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("Foo".to_owned())).todo!("translate CallExpression at Kotlin line 125");
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("Bar".to_owned())).todo!("translate CallExpression at Kotlin line 136");
        let loader = km_ctx.build_class_loader();
        let foo_cls = loader.load_class("Foo".to_owned());
        let foo = foo_cls.declared_constructors.todo!("translate CallExpression at Kotlin line 152").new_instance();
        assert!(foo_cls.is_instance(foo));
    }
}
