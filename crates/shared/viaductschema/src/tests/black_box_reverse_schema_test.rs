// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/test/BlackBoxReverseSchemaTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_reverse_schema::ViaductReverseSchema;
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 13
pub struct BlackBoxReverseSchemaTest {

}

impl BlackBoxReverseSchemaTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn assert_invariants(&self, case: Case) {
        let schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(case.full_sdl));
        let rev = ViaductReverseSchema::from(schema);
        todo!("translate ForExpression at Kotlin line 26");
        todo!("translate ForExpression at Kotlin line 41");
        todo!("translate ForExpression at Kotlin line 55");
        todo!("translate NamedFunction at Kotlin line 67");
        todo!("translate ForExpression at Kotlin line 81");
        todo!("translate ForExpression at Kotlin line 97");
        todo!("translate ForExpression at Kotlin line 106");
        todo!("translate ForExpression at Kotlin line 118");
    }

    pub fn reverse_schema_invariants_for_directive_schemas(&self) {
        assert_all(TestSchemas::directive::todo!("translate CallExpression at Kotlin line 135"));
    }

    pub fn reverse_schema_invariants_for_enum_schemas(&self) {
        assert_all(TestSchemas::enum_::todo!("translate CallExpression at Kotlin line 141"));
    }

    pub fn reverse_schema_invariants_for_input_schemas(&self) {
        assert_all(TestSchemas::input::todo!("translate CallExpression at Kotlin line 147"));
    }

    pub fn reverse_schema_invariants_for_interface_schemas(&self) {
        assert_all(TestSchemas::interface::todo!("translate CallExpression at Kotlin line 153"));
    }

    pub fn reverse_schema_invariants_for_object_schemas(&self) {
        assert_all(TestSchemas::object::todo!("translate CallExpression at Kotlin line 159"));
    }

    pub fn reverse_schema_invariants_for_scalar_schemas(&self) {
        assert_all(TestSchemas::scalar::todo!("translate CallExpression at Kotlin line 165"));
    }

    pub fn reverse_schema_invariants_for_union_schemas(&self) {
        assert_all(TestSchemas::union::todo!("translate CallExpression at Kotlin line 171"));
    }

    pub fn reverse_schema_invariants_for_root_schemas(&self) {
        assert_all(TestSchemas::root::todo!("translate CallExpression at Kotlin line 177"));
    }

    pub fn reverse_schema_invariants_for_complex_schemas(&self) {
        assert_all(TestSchemas::complex::todo!("translate CallExpression at Kotlin line 183"));
    }
}

pub struct BlackBoxReverseSchemaTest_Companion {

}

impl BlackBoxReverseSchemaTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn to_top_level_def_name(&self, def: Def) -> String { todo!("translate WhenExpression at Kotlin line 188") }
}
