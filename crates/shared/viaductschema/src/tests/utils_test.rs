// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/test/UtilsTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 10
pub struct UtilsTest {
    sdl: String,
}

impl UtilsTest {
    pub fn new() -> Self {
        Self { sdl: todo!("translate StringTemplateExpression at Kotlin line 11").trim_indent() }
    }

    pub fn test_mk_schema(&self) {
        let viaduct_extended_schema = create_schema(self.sdl);
        assert_eq!(ViaductSchema::type_def_kind::object, todo!("translate SafeQualifiedExpression at Kotlin line 20"));
    }

    pub fn test_mk_graphql_schema(&self) {
        let graphql_schema = create_graph_ql_schema(self.sdl);
        let named_element = graphql_schema.get_types(vec!["Foo".to_owned()]);
        assert!(named_element.is_not_empty());
    }

    pub fn loads_only_explicitly_supplied_schema_resources(&self) {
        let schema = load_graph_ql_schema(vec!["graphql/first.graphqls".to_owned(), "graphql/second.graphqls".to_owned()]);
        assert!(schema.types.keys.contains_all(vec!["Query".to_owned(), "First".to_owned(), "Second".to_owned()]));
        assert_eq!(set_of("first".to_owned(), "second".to_owned()), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 35")).fields.todo!("translate CallExpression at Kotlin line 35").to_set());
        assert!(todo!("translate BinaryExpression at Kotlin line 36"));
    }

    pub fn rejects_empty_schema_inputs(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 41");
        assert_eq!("schemaResourcePaths must not be empty".to_owned(), exception.message);
    }

    pub fn rejects_a_missing_resource_even_when_other_inputs_exist(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 49");
        assert!(todo!("translate PostfixExpression at Kotlin line 52").contains("graphql/missing.graphqls".to_owned()));
    }
}
