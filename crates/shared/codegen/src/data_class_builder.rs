// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/km/DataClassBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::km_wrappers::KmClassTree;
use crate::km_wrappers::KmPropertyWrapper;
use crate::names::JavaIdName;
use crate::common_utils::Km;
use crate::names::KmName;

// Kotlin line 22
pub struct DataClassBuilder {
    km_fqn: KmName,
    pub tier: i32,
    builder: Inferred,
    constructor_properties: Inferred,
}

impl DataClassBuilder {
    pub fn new(km_fqn: KmName, tier: i32) -> Self {
        Self { km_fqn, tier, builder: CustomClassBuilder::new(ClassKind::class, km_fqn, true, tier), constructor_properties: vec![] }
    }

    pub fn add_supertype(&self, km_type: KmType) -> DataClassBuilder {
        self.builder.add_supertype(km_type);
        return self;
    }

    pub fn add_property(&self, property_builder: KmPropertyBuilder) -> DataClassBuilder {
        self.builder.add_property_internal(property_builder).todo!("translate CallExpression at Kotlin line 42");
        return self;
    }

    pub fn build(&self) -> KmClassTree {
        mk_constructor();
        mk_component_n();
        mk_equals();
        mk_hash_code();
        mk_to_string();
        mk_copy();
        return self.builder.build();
    }

    fn mk_constructor(&self) {
        let km_constructor = KmConstructor::new()::todo!("translate CallExpression at Kotlin line 60");
        let default_param_values = self.constructor_properties.todo!("translate CallExpression at Kotlin line 76").todo!("translate CallExpression at Kotlin line 76");
        let body = todo!("translate CallExpression at Kotlin line 81");
        self.builder.add_constructor(km_constructor, None, body, default_param_values);
    }

    fn mk_component_n(&self) {
        self.constructor_properties.todo!("translate CallExpression at Kotlin line 101");
    }

    fn mk_equals(&self) {
        self.builder.add_equals_fun(self.constructor_properties);
    }

    fn mk_hash_code(&self) {
        self.builder.add_hashcode_fun(self.constructor_properties);
    }

    fn mk_to_string(&self) {
        let to_string_fn = KmFunction::new("toString".to_owned())::todo!("translate CallExpression at Kotlin line 132");
        let body = todo!("translate CallExpression at Kotlin line 140");
        self.builder.add_function(to_string_fn, body);
    }

    fn mk_copy(&self) {
        self.builder.add_copy_fun(self.constructor_properties.todo!("translate CallExpression at Kotlin line 164"));
    }
}
