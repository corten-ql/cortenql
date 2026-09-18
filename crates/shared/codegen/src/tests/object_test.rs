// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/ObjectTest.kt
use std::collections::{HashMap, HashSet};
use crate::names::JavaIdName;
use crate::names::KmName;
use crate::common_utils::name;

// Kotlin line 31
pub const ACTUAL_PKG: &'static str = "actual";

// Kotlin line 32
pub const DEFAULT_CLASS_NAME: &'static str = "Subject";

// Kotlin line 34
pub struct ObjectTest {

}

impl ObjectTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn throws_on_constructor(&self) {
        todo!("translate CallExpression at Kotlin line 58");
    }

    pub fn empty_objects(&self) {
        todo!("translate CallExpression at Kotlin line 70");
    }

    pub fn object_with_properties(&self) {
        todo!("translate CallExpression at Kotlin line 83");
    }

    pub fn object_with_interface(&self) {
        todo!("translate CallExpression at Kotlin line 115");
    }

    pub fn object_with_base_class(&self) {
        todo!("translate CallExpression at Kotlin line 130");
    }

    pub fn object_with_nested_objects(&self) {
        todo!("translate CallExpression at Kotlin line 146");
    }

    pub fn object_with_nested_classes(&self) {
        todo!("translate CallExpression at Kotlin line 162");
    }

    pub fn object_with_methods(&self) {
        todo!("translate CallExpression at Kotlin line 178");
    }

    pub fn class_with_companion_object(&self) {
        todo!("translate CallExpression at Kotlin line 204");
    }

    pub fn class_initializer_initializes_shared_object_properties(&self) {
        todo!("translate CallExpression at Kotlin line 230");
    }

    pub fn top_level_companion_object_is_invalid(&self) {
        todo!("translate CallExpression at Kotlin line 254");
    }

    pub fn object_with_annotations(&self) {
        let msg = "MESSAGE".to_owned();
        todo!("translate CallExpression at Kotlin line 267");
    }
}

pub struct ObjectTest_Fixture {
    pub fn_: Inferred,
    pub builders: Inferred,
}

impl ObjectTest_Fixture {
    pub fn new(fn_: Inferred) -> Self {
        Self { fn_, builders: KmClassFilesBuilder::new() }
    }

    pub fn mk_km_name(&self, simple_name: String) -> KmName { KmName::new(format!("{}/{}", actual_pkg, simple_name)) }

    pub fn add_builder(&self, km_kind: ClassKind, km_name: KmName, annotations: HashSet<(KmAnnotation, bool)>, tier: i32) -> CustomClassBuilder { self.builders.custom_class_builder(km_kind, km_name, annotations, tier) }

    pub fn load_k_class(&self, km_name: KmName) -> KClass<KotlinAny> { self.builders.build_class_loader().load_class(km_name.as_java_binary_name.to_string()).kotlin }
}
