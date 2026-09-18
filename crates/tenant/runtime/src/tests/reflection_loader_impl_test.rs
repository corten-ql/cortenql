// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/internal/ReflectionLoaderImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::reflection_loader::MissingReflection;
use vd_tenant_api::reflection_loader::ReflectionLoader;
use vd_tenant_api::type_::Type;
use vd_tenant_api::grt::GRT;
use crate::tests::schema_utils::package_name;

// Kotlin line 15
pub struct ReflectionLoaderImplTest {
    mirror: ReflectionLoader,
}

impl ReflectionLoaderImplTest {
    pub fn new() -> Self {
        Self { mirror: todo!("translate CallExpression at Kotlin line 16") }
    }

    pub fn reflection_for_simple(&self) {
        Assertions::assert_same(Valid::reflection, self.mirror.reflection_for("Valid".to_owned()));
    }

    pub fn reflection_for_errors(&self) {
        todo!("translate CallExpression at Kotlin line 26");
        todo!("translate CallExpression at Kotlin line 31");
        todo!("translate CallExpression at Kotlin line 36");
        todo!("translate CallExpression at Kotlin line 41");
    }
}

// Kotlin line 47
pub struct Valid {

}

impl Valid {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct Valid_Reflection {
    pub name: String,
    pub kcls: KClass<Valid>,
}

impl Valid_Reflection {
    pub fn new() -> Self {
        Self { name: "Valid".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 50") }
    }
}

// Kotlin line 54
pub struct Invalid1 {

}

impl Invalid1 {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 56
pub struct Invalid2 {

}

impl Invalid2 {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct Invalid2_Reflection {
    pub name: String,
    pub kcls: KClass<Invalid2>,
}

impl Invalid2_Reflection {
    pub fn new() -> Self {
        Self { name: "Invalid2".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 59") }
    }
}

// Kotlin line 63
pub struct Invalid3 {

}

impl Invalid3 {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct Invalid3_Reflection {
    pub name: String,
    pub kcls: KClass<Invalid3>,
}

impl Invalid3_Reflection {
    pub fn new() -> Self {
        Self { name: "Invalid2".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 67") }
    }
}
