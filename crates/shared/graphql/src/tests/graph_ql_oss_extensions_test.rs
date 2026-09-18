// Draft only. Source core/shared/graphql/src/test/kotlin/viaduct/graphql/utils/GraphQLOssExtensionsTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 28
pub struct GraphQLOssExtensionsTest {
    as_document: Document,
}

impl GraphQLOssExtensionsTest {
    pub fn new() -> Self {
        Self { as_document: todo!("derive property at Kotlin line 29") }
    }

    pub fn node_all_children(&self) {
        let children = "{x}".to_owned().as_document.all_children;
        assert_eq!(3, children.len());
        children[0].should_be_instance_of();
        children[1].should_be_instance_of();
        children[2].should_be_instance_of();
    }

    pub fn node_all_children_of_type(&self) {
        let doc = "{ x { y } }".to_owned().as_document;
        assert_eq!(1, doc.all_children_of_type().len());
        assert_eq!(2, doc.all_children_of_type().len());
        assert_eq!(2, doc.all_children_of_type().len());
    }

    pub fn as_named_element_returns_named_element_for_named_types(&self) {
        let named_type = Scalars::graph_ql_string;
        let result = named_type.as_named_element();
        assert_not_null(result);
        result.should_be_instance_of();
        assert_eq!("String".to_owned(), result.name);
    }

    pub fn as_named_element_returns_named_element_for_object_types(&self) {
        let object_type = GraphQLObjectType::new_object()::name("TestObject".to_owned())::todo!("translate CallExpression at Kotlin line 62")::build();
        let result = object_type.as_named_element();
        assert_not_null(result);
        assert_eq!("TestObject".to_owned(), result.name);
    }

    pub fn as_named_element_unwraps_wrapped_types(&self) {
        let wrapped_type = GraphQLNonNull::new(GraphQLList::new(Scalars::graph_ql_string));
        let result = wrapped_type.as_named_element();
        assert_not_null(result);
        assert_eq!("String".to_owned(), result.name);
    }

    pub fn as_named_element_unwraps_multiple_levels_of_wrapping(&self) {
        let deeply_wrapped_type = GraphQLNonNull::new(GraphQLList::new(GraphQLNonNull::new(GraphQLList::new(Scalars::graph_ql_string))));
        let result = deeply_wrapped_type.as_named_element();
        assert_not_null(result);
        assert_eq!("String".to_owned(), result.name);
    }

    pub fn as_named_element_throws_runtime_exception_for_type_that_cannot_be_converted_to_named_element(&self) {
        let problematic_type = todo!("translate ObjectLiteralExpression at Kotlin line 87");
        let exception = todo!("translate CallExpression at Kotlin line 98");
        todo!("translate CallExpression at Kotlin line 102");
    }

    pub fn as_maybe_named_element_returns_named_element_for_named_types(&self) {
        let named_type = Scalars::graph_ql_string;
        let result = named_type.as_maybe_named_element();
        assert_not_null(result);
        assert_eq!("String".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 112"));
    }

    pub fn as_maybe_named_element_returns_named_element_for_object_types(&self) {
        let object_type = GraphQLObjectType::new_object()::name("TestObject".to_owned())::todo!("translate CallExpression at Kotlin line 120")::build();
        let result = object_type.as_maybe_named_element();
        assert_not_null(result);
        assert_eq!("TestObject".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 124"));
    }

    pub fn as_maybe_named_element_unwraps_wrapped_types(&self) {
        let wrapped_type = GraphQLNonNull::new(GraphQLList::new(Scalars::graph_ql_string));
        let result = wrapped_type.as_maybe_named_element();
        assert_not_null(result);
        assert_eq!("String".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 132"));
    }

    pub fn as_maybe_named_element_unwraps_multiple_levels_of_wrapping(&self) {
        let deeply_wrapped_type = GraphQLNonNull::new(GraphQLList::new(GraphQLNonNull::new(GraphQLList::new(Scalars::graph_ql_string))));
        let result = deeply_wrapped_type.as_maybe_named_element();
        assert_not_null(result);
        assert_eq!("String".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 140"));
    }

    pub fn all_children_handles_nested_structures_correctly(&self) {
        let doc = "{ level1 { level2 { level3 } } }".to_owned().as_document;
        let children = doc.all_children;
        assert_eq!(7, children.len());
        let fields = children.filter_is_instance();
        assert_eq!(3, fields.len());
        assert_eq!("level1".to_owned(), fields[0].name);
        assert_eq!("level2".to_owned(), fields[1].name);
        assert_eq!("level3".to_owned(), fields[2].name);
    }

    pub fn all_children_handles_simple_selections(&self) {
        let doc = "{ simpleField }".to_owned().as_document;
        let children = doc.all_children;
        assert_eq!(3, children.len());
        children[0].should_be_instance_of();
        children[1].should_be_instance_of();
        children[2].should_be_instance_of();
    }

    pub fn is_parent_field_returns_true_only_for_parent_fields(&self) {
        let registry = SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 169").trim_indent());
        DefaultSchemaFactory::add_defaults(registry);
        let bar = UnExecutableSchemaGenerator::make_un_executable_schema(registry)::get_object_type("Bar".to_owned());
        assert!(bar.get_field_definition("parent".to_owned()).is_parent_field());
        assert_false(bar.get_field_definition("x".to_owned()).is_parent_field());
    }
}
