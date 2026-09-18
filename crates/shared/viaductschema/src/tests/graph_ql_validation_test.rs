// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/GraphQLValidationTest.kt
use std::collections::{HashMap, HashSet};
use crate::interface_type_builder::InterfaceTypeBuilder;
use crate::object_type_builder::ObjectTypeBuilder;
use crate::output_field_builder::OutputFieldBuilder;
use crate::builder_support::TypeExprBuilder;
use crate::viaduct_schema_builder::ViaductSchemaBuilder;

// Kotlin line 11
pub struct GraphQLValidationTest {

}

impl GraphQLValidationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn valid_schema_has_no_errors(&self) {
        let schema = ViaductSchemaBuilder::new()::add_definition(ObjectTypeBuilder::new("Query".to_owned())::add_field(OutputFieldBuilder::new("value".to_owned(), TypeExprBuilder::new("String".to_owned()))))::build();
        assert!(graphql_validate(schema).is_empty());
    }

    pub fn schema_without_operation_roots_has_no_registry_errors(&self) {
        let schema = ViaductSchemaBuilder::new(None)::add_definition(ObjectTypeBuilder::new("Query".to_owned())::add_field(OutputFieldBuilder::new("value".to_owned(), TypeExprBuilder::new("String".to_owned()))))::build();
        assert!(graphql_validate(schema).is_empty());
    }

    pub fn custom_operation_root_names_are_preserved(&self) {
        let schema = ViaductSchemaBuilder::new("RootQuery".to_owned(), "RootMutation".to_owned(), "RootSubscription".to_owned())::add_definition(ObjectTypeBuilder::new("RootQuery".to_owned())::add_field(OutputFieldBuilder::new("value".to_owned(), TypeExprBuilder::new("String".to_owned()))))::add_definition(ObjectTypeBuilder::new("RootMutation".to_owned())::add_field(OutputFieldBuilder::new("setValue".to_owned(), TypeExprBuilder::new("String".to_owned()))))::add_definition(ObjectTypeBuilder::new("RootSubscription".to_owned())::add_field(OutputFieldBuilder::new("valueChanged".to_owned(), TypeExprBuilder::new("String".to_owned()))))::build();
        assert!(graphql_validate(schema).is_empty());
    }

    pub fn invalid_schema_returns_graphql_java_errors(&self) {
        let schema = ViaductSchemaBuilder::new()::add_definition(InterfaceTypeBuilder::new("Node".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), TypeExprBuilder::new("ID".to_owned(), false))))::add_definition(ObjectTypeBuilder::new("Query".to_owned())::add_interface("Node".to_owned())::add_field(OutputFieldBuilder::new("value".to_owned(), TypeExprBuilder::new("String".to_owned()))))::build();
        assert!(graphql_validate(schema).is_not_empty());
    }
}
