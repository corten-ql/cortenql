// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ClassResolverTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::reflection_loader::MissingReflection;
use vd_tenant_api::type_::Type;
use vd_tenant_api::grt::GRT;
use vd_shared_codegen::names::JavaName;

// Kotlin line 12
pub struct Data {

}

impl Data {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct Data_Value {

}

impl Data_Value {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct Data_Value_Builder {

}

impl Data_Value_Builder {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 18
pub struct DataV2 {

}

impl DataV2 {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct DataV2_Builder {

}

impl DataV2_Builder {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 22
pub struct Type_Field_Arguments {

}

impl Type_Field_Arguments {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 24
pub struct User {

}

impl User {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct User_Reflection {
    pub name: String,
    pub kcls: KClass<User>,
}

impl User_Reflection {
    pub fn new() -> Self {
        Self { name: "Valid".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 27") }
    }
}

// Kotlin line 31
pub struct ClassResolverTest {

}

impl ClassResolverTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn assert_missings(&self, resolver: ClassResolver) {
        todo!("translate CallExpression at Kotlin line 33");
        todo!("translate CallExpression at Kotlin line 34");
        todo!("translate CallExpression at Kotlin line 35");
        todo!("translate CallExpression at Kotlin line 36");
        todo!("translate CallExpression at Kotlin line 37");
        todo!("translate CallExpression at Kotlin line 38");
    }

    pub fn from_maps(&self) {
        todo!("translate Class at Kotlin line 43");
        todo!("translate Class at Kotlin line 45");
        todo!("translate Class at Kotlin line 47");
        todo!("translate Class at Kotlin line 49");
        let resolver = ClassResolver::from_maps(map_of(todo!("translate BinaryExpression at Kotlin line 54")), map_of(todo!("translate BinaryExpression at Kotlin line 55")), map_of(todo!("translate BinaryExpression at Kotlin line 57"), todo!("translate BinaryExpression at Kotlin line 58")), map_of(todo!("translate BinaryExpression at Kotlin line 60")), map_of(todo!("translate BinaryExpression at Kotlin line 61")));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 64").java, resolver.value_class_for("Value".to_owned()));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 65").java, resolver.arguments_class_for("Type".to_owned(), "field".to_owned()));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 66").java, resolver.builder_class_for("Builder".to_owned()));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 67").java, resolver.main_class_for("Data".to_owned()));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 68").java, resolver.v2_builder_class_for("V2Builder".to_owned()));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 69").java, resolver.reflection_for("User".to_owned()).kcls.java);
        assert_missings(resolver);
    }

    pub fn from_class_loader(&self) {
        let resolver = ClassResolver::from_class_loader(JavaName::new("viaduct.tenant.codegen.bytecode.exercise".to_owned()), ClassLoader::get_system_class_loader());
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 81").java, resolver.main_class_for("Data".to_owned()));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 82").java, resolver.value_class_for("Data".to_owned()));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 83").java, resolver.builder_class_for("Data".to_owned()));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 84").java, resolver.arguments_class_for("Type".to_owned(), "field".to_owned()));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 85").java, resolver.v2_builder_class_for("DataV2".to_owned()));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 86").java, resolver.reflection_for("User".to_owned()).kcls.java);
        assert_missings(resolver);
    }
}
