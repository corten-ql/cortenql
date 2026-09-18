// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/config/InputTypeFactoryConfigTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::names::KmName;

// Kotlin line 8
pub struct InputTypeFactoryConfigTest {

}

impl InputTypeFactoryConfigTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_factory_method_name_with_km_name_returns_arguments_input_type_for_arguments(&self) {
        let result = InputTypeFactoryConfig::get_factory_method_name(cfg.arguments_grt.as_km_name);
        assert_eq!("argumentsInputType".to_owned(), result);
    }

    pub fn get_factory_method_name_with_km_name_returns_input_object_input_type_for_input(&self) {
        let result = InputTypeFactoryConfig::get_factory_method_name(cfg.input_grt.as_km_name);
        assert_eq!("inputObjectInputType".to_owned(), result);
    }

    pub fn get_factory_method_name_with_km_name_throws_for_unknown_interface(&self) {
        let unknown_km_name = KmName::new("unknown/interface".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 24");
        assert_eq!(format!("Unknown input tagging interface: {}", unknown_km_name), exception.message);
    }

    pub fn get_factory_method_name_with_string_returns_arguments_input_type_for_arguments(&self) {
        let result = InputTypeFactoryConfig::get_factory_method_name("viaduct.api.types.Arguments".to_owned());
        assert_eq!("argumentsInputType".to_owned(), result);
    }

    pub fn get_factory_method_name_with_string_returns_input_object_input_type_for_input(&self) {
        let result = InputTypeFactoryConfig::get_factory_method_name("viaduct.api.types.Input".to_owned());
        assert_eq!("inputObjectInputType".to_owned(), result);
    }

    pub fn get_factory_method_name_with_string_throws_for_unknown_interface(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 44");
        assert_eq!("Unknown tagging interface: unknown.interface".to_owned(), exception.message);
    }
}
