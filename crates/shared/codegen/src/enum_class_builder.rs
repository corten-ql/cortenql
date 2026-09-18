// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/km/EnumClassBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::km_wrappers::KmClassTree;
use crate::names::JavaIdName;
use crate::common_utils::Km;
use crate::names::KmName;

// Kotlin line 19
pub struct EnumClassBuilder {
    pub km_name: KmName,
    pub values: Vec<String>,
    pub tier: i32,
    builder: Inferred,
}

impl EnumClassBuilder {
    pub fn new(km_name: KmName, values: Vec<String>, tier: i32) -> Self {
        Self { km_name, values, tier, builder: CustomClassBuilder::new(ClassKind::enum_class, km_name, tier) }
    }

    pub fn add_supertype(&self, km_type: KmType) -> EnumClassBuilder { self.todo!("translate CallExpression at Kotlin line 52") }

    pub fn nested_class_builder(&self, simple_name: JavaIdName, annotations: HashSet<(KmAnnotation, bool)>, kind: ClassKind) -> CustomClassBuilder { self.builder.nested_class_builder(simple_name, annotations, kind) }

    pub fn build(&self) -> KmClassTree { self.builder.build() }
}
