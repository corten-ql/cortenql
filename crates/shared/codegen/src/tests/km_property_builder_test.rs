// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/KmPropertyBuilderTest.kt
use std::collections::{HashMap, HashSet};
use crate::names::JavaIdName;
use crate::common_utils::Km;

// Kotlin line 12
pub struct KmPropertyBuilderTest {

}

impl KmPropertyBuilderTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn mk(&self, name: String, type_: KmType, input_type: KmType, is_variable: bool, constructor_property: bool) -> KmPropertyBuilder { KmPropertyBuilder::new(JavaIdName::new(name), type_, input_type, is_variable, constructor_property) }

    pub fn validates_getter_visibility(&self) {
        Visibility::values()::todo!("translate CallExpression at Kotlin line 23");
    }

    pub fn validates_setter_visibility(&self) {
        Visibility::values()::todo!("translate CallExpression at Kotlin line 39");
    }

    pub fn validates_modality(&self) {
        let property_wrapper = mk().property_modality(Modality::open).build();
        assert_eq!(Modality::open, property_wrapper.property.modality);
        assert_eq!(Modality::open, property_wrapper.getter.function.modality);
    }
}
