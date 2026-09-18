// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/PropertiesTest.kt
use std::collections::{HashMap, HashSet};
use crate::class_diff::ClassDiff;
use crate::names::JavaIdName;
use crate::common_utils::Km;
use crate::names::KmName;

// Kotlin line 14
pub struct PrivateVal {
    a: String,
}

impl PrivateVal {
    pub fn new() -> Self {
        Self { a: TODO::new() }
    }
}

// Kotlin line 18
pub struct ProtectedVal {
    pub a: String,
}

impl ProtectedVal {
    pub fn new() -> Self {
        Self { a: TODO::new() }
    }
}

// Kotlin line 22
pub struct PublicVal {
    pub a: String,
}

impl PublicVal {
    pub fn new() -> Self {
        Self { a: TODO::new() }
    }
}

// Kotlin line 26
pub struct PrivateVar {
    a: String,
}

impl PrivateVar {
    pub fn new() -> Self {
        Self { a: TODO::new() }
    }
}

// Kotlin line 30
pub struct ProtectedVar {
    pub a: String,
}

impl ProtectedVar {
    pub fn new() -> Self {
        Self { a: TODO::new() }
    }
}

// Kotlin line 34
pub struct PublicVar {
    pub a: String,
}

impl PublicVar {
    pub fn new() -> Self {
        Self { a: TODO::new() }
    }
}

// Kotlin line 38
pub struct PrivateSetterVar {
    pub a: String,
}

impl PrivateSetterVar {
    pub fn new() -> Self {
        Self { a: TODO::new() }
    }
}

// Kotlin line 43
pub struct AnnotatedGetterVal {
    pub a: String,
}

impl AnnotatedGetterVal {
    pub fn new() -> Self {
        Self { a: TODO::new() }
    }
}

// Kotlin line 48
pub const ACTUAL_PKG: &'static str = "actual";

// Kotlin line 50
pub struct PropertiesTest {

}

impl PropertiesTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn assert_equals(&self, exp: Class<KotlinAny>, build: Box<dyn Fn(CustomClassBuilder) -> ()>) {
        let builders = KmClassFilesBuilder::new();
        let builder = CustomClassBuilder::new(ClassKind::class, KmName::new(todo!("translate StringTemplateExpression at Kotlin line 57")));
        builder.add_empty_ctor();
        build(builder);
        builders.add_builder(builder);
        let loader = builders.build_class_loader();
        let cls = loader.load_class(builder.km_name.as_java_binary_name.to_string());
        ClassDiff::new(exp.canonical_name.substring_before_last('.'), actual_pkg, builders.class_pool)::todo!("translate CallExpression at Kotlin line 69");
    }

    fn add_simple_property(&self, variable: bool, getter_visibility: Visibility, setter_visibility: Option<Visibility>, name: String, type_: KmType, constructor_property: bool) -> CustomClassBuilder { self.add_property(KmPropertyBuilder::new(JavaIdName::new(name), type_, type_, variable, constructor_property)::todo!("translate CallExpression at Kotlin line 84")) }

    pub fn private_val(&self) {
        todo!("translate CallExpression at Kotlin line 94");
    }

    pub fn protected_val(&self) {
        todo!("translate CallExpression at Kotlin line 101");
    }

    pub fn public_val(&self) {
        todo!("translate CallExpression at Kotlin line 108");
    }

    pub fn private_var(&self) {
        todo!("translate CallExpression at Kotlin line 115");
    }

    pub fn protected_var(&self) {
        todo!("translate CallExpression at Kotlin line 126");
    }

    pub fn public_var(&self) {
        todo!("translate CallExpression at Kotlin line 137");
    }

    pub fn public_var_with_private_default_setter(&self) {
        todo!("translate CallExpression at Kotlin line 148");
    }

    pub fn annotated_default_getter(&self) {
        todo!("translate CallExpression at Kotlin line 155");
    }
}
