// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/InvariantsTest.kt
use std::collections::{HashMap, HashSet};
use crate::interface_type_builder::InterfaceTypeBuilder;
use crate::object_type_builder::ObjectTypeBuilder;
use crate::output_field_builder::OutputFieldBuilder;
use crate::scalar_type_builder::ScalarTypeBuilder;
use crate::builder_support::TypeExprBuilder;
use crate::union_type_builder::UnionTypeBuilder;
use crate::viaduct_schema_builder::ViaductSchemaBuilder;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 15
pub struct InvariantsTest {
    schema: ViaductSchema,
}

impl InvariantsTest {
    pub fn new() -> Self {
        Self { schema: TypeExprBuilder::new("String".to_owned())::todo!("translate CallExpression at Kotlin line 22") }
    }

    fn failing_contexts(&self, types: HashMap<String, TypeDef>, label: String) -> Vec<String> {
        let check = FailureCollector::new();
        check_viaduct_schema_invariants(RetypedSchema::new(self.schema, types), check);
        return check.todo!("translate CallExpression at Kotlin line 41").todo!("translate CallExpression at Kotlin line 41");
    }

    pub fn consistent_memberships_satisfy_the_invariants(&self) {
        let check = FailureCollector::new();
        check_viaduct_schema_invariants(self.schema, check);
        assert!(check.is_empty, check.to_list_of_errors().join_to_string("\n".to_owned()));
    }

    pub fn object_unions_must_list_every_union_entry_that_contains_the_object(&self) {
        let types = self.schema.types + (todo!("translate BinaryExpression at Kotlin line 53"));
        assert_eq!(vec!["A".to_owned()], failing_contexts(types, "OBJECT_UNIONS".to_owned()));
    }

    pub fn object_unions_must_not_list_a_union_entry_that_omits_the_object(&self) {
        let second = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 60");
        let emptied = todo!("translate ObjectLiteralExpression at Kotlin line 62");
        assert_eq!(vec!["A".to_owned()], failing_contexts(self.schema.types + (todo!("translate BinaryExpression at Kotlin line 66")), "OBJECT_UNIONS".to_owned()));
    }

    pub fn interface_possible_object_types_must_list_every_implementing_object_entry(&self) {
        let types = self.schema.types + (todo!("translate BinaryExpression at Kotlin line 71"));
        assert_eq!(vec!["Node".to_owned()], failing_contexts(types, "POSSIBLE_OBJECT_TYPES_EXHAUSTIVE".to_owned()));
    }

    pub fn interface_possible_object_types_must_not_list_an_object_entry_that_does_not_implement_it(&self) {
        let b = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 78");
        let detached = todo!("translate ObjectLiteralExpression at Kotlin line 80");
        assert_eq!(vec!["Node".to_owned()], failing_contexts(self.schema.types + (todo!("translate BinaryExpression at Kotlin line 84")), "POSSIBLE_OBJECT_TYPES_EXHAUSTIVE".to_owned()));
    }

    pub fn membership_checks_ignore_the_order_of_the_schema_types(&self) {
        let types = vec!["String".to_owned(), "Second".to_owned(), "First".to_owned(), "B".to_owned(), "A".to_owned(), "Node".to_owned()].todo!("translate CallExpression at Kotlin line 89");
        assert_eq!(vec![], failing_contexts(types, "OBJECT_UNIONS".to_owned()));
        assert_eq!(vec![], failing_contexts(types, "POSSIBLE_OBJECT_TYPES_EXHAUSTIVE".to_owned()));
    }
}

pub struct InvariantsTest_RetypedSchema {
    pub delegate: ViaductSchema,
    pub types: HashMap<String, TypeDef>,
}

impl InvariantsTest_RetypedSchema {
    pub fn new(delegate: ViaductSchema, types: HashMap<String, TypeDef>) -> Self {
        Self { delegate, types }
    }
}
