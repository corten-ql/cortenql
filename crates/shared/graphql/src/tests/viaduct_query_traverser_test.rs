// Draft only. Source core/shared/graphql/src/test/kotlin/viaduct/graphql/utils/ViaductQueryTraverserTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 50
pub struct ViaductQueryTraverserTest {
    visitor: QueryVisitor,
}

impl ViaductQueryTraverserTest {
    pub fn new() -> Self {
        Self { visitor: todo!("derive property at Kotlin line 94") }
    }

    fn create_schema(&self, schema_string: String) -> GraphQLSchema { UnExecutableSchemaGenerator::make_un_executable_schema(SchemaParser::new()::parse(schema_string)) }

    fn create_query(&self, query: String) -> Document {
        let parser = Parser::new();
        return parser.parse_document(query);
    }

    fn create_query_traversal(&self, document: Document, schema: GraphQLSchema, variables: HashMap<String, KotlinAny>) -> ViaductQueryTraverser { ViaductQueryTraverser::new_query_traverser()::schema(schema)::document(document)::variables(variables)::build() }

    fn mock_query_visitor(&self) -> QueryVisitor {
        let mock = mockk(true);
        todo!("translate BinaryExpression at Kotlin line 76");
        todo!("translate BinaryExpression at Kotlin line 83");
        todo!("translate BinaryExpression at Kotlin line 87");
        return mock;
    }

    pub fn set_up(&self) {
        self.visitor = mock_query_visitor();
    }

    pub fn test_pre_order_for_visit_field(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 104"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 116"));
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 124");
    }

    pub fn test_post_order_for_visit_field(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 158"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 170"));
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_post_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 178");
    }

    pub fn test_for_visit_args_and_visit_args_value(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 212"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 233"));
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 246");
        clear_mocks(mock_query_visitor());
        query_traversal.visit_post_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 312");
    }

    pub fn test_pre_order_order_for_inline_fragments(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 332"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 343"));
        let fragment_f1 = query.definitions[1];
        assert(todo!("translate IsExpression at Kotlin line 361"));
        let fragment_f2 = query.definitions[2];
        assert(todo!("translate IsExpression at Kotlin line 363"));
        let fragment_f3 = query.definitions[3];
        assert(todo!("translate IsExpression at Kotlin line 365"));
        let fragment_spread_root = query.definitions[0].children[0].children[0];
        assert(todo!("translate IsExpression at Kotlin line 368"));
        let fragment_spread_left = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 369")).selection_set.children[0];
        assert(todo!("translate IsExpression at Kotlin line 370"));
        let fragment_spread_right = fragment_f1.selection_set.children[1];
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_post_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 376");
    }

    pub fn test_post_order_order_for_inline_fragments(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 401"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 412"));
        let fragment_f1 = query.definitions[1];
        assert(todo!("translate IsExpression at Kotlin line 430"));
        let fragment_f2 = query.definitions[2];
        assert(todo!("translate IsExpression at Kotlin line 432"));
        let fragment_f3 = query.definitions[3];
        assert(todo!("translate IsExpression at Kotlin line 434"));
        let fragment_spread_root = query.definitions[0].children[0].children[0];
        assert(todo!("translate IsExpression at Kotlin line 437"));
        let fragment_spread_left = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 438")).selection_set.children[0];
        assert(todo!("translate IsExpression at Kotlin line 439"));
        let fragment_spread_right = fragment_f1.selection_set.children[1];
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_post_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 445");
    }

    pub fn test_pre_order_order_for_fragment_spreads(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 470"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 481"));
        let fragment_f1 = query.definitions[1];
        assert(todo!("translate IsExpression at Kotlin line 499"));
        let fragment_f2 = query.definitions[2];
        assert(todo!("translate IsExpression at Kotlin line 501"));
        let fragment_f3 = query.definitions[3];
        assert(todo!("translate IsExpression at Kotlin line 503"));
        let fragment_spread_root = query.definitions[0].children[0].children[0];
        assert(todo!("translate IsExpression at Kotlin line 506"));
        let fragment_spread_left = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 507")).selection_set.children[0];
        assert(todo!("translate IsExpression at Kotlin line 508"));
        let fragment_spread_right = fragment_f1.selection_set.children[1];
        assert(todo!("translate IsExpression at Kotlin line 510"));
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 515");
    }

    pub fn test_post_order_order_for_fragment_spreads(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 540"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 551"));
        let fragment_f1 = query.definitions[1];
        assert(todo!("translate IsExpression at Kotlin line 569"));
        let fragment_f2 = query.definitions[2];
        assert(todo!("translate IsExpression at Kotlin line 571"));
        let fragment_f3 = query.definitions[3];
        assert(todo!("translate IsExpression at Kotlin line 573"));
        let fragment_spread_root = query.definitions[0].children[0].children[0];
        assert(todo!("translate IsExpression at Kotlin line 576"));
        let fragment_spread_left = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 577")).selection_set.children[0];
        assert(todo!("translate IsExpression at Kotlin line 578"));
        let fragment_spread_right = fragment_f1.selection_set.children[1];
        assert(todo!("translate IsExpression at Kotlin line 580"));
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_post_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 585");
    }

    pub fn test_pre_order_and_post_order_order_for_fragment_definitions_and_raw_variables(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 610"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 621"));
        let fragments = NodeUtil::get_fragments_by_name(query);
        let fragment_f1 = fragments["F1".to_owned()];
        todo!("translate CallExpression at Kotlin line 636");
        let query_traversal = ViaductQueryTraverser::new_query_traverser()::schema(schema)::root(fragment_f1)::root_parent_type(schema.query_type)::fragments_by_name(fragments)::variables(HashMap::new())::build();
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 649");
        query_traversal.visit_post_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 659");
    }

    pub fn test_pre_order_and_post_order_order_for_fragment_definitions_and_coerced_variables(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 671"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 682"));
        let fragments = NodeUtil::get_fragments_by_name(query);
        let fragment_f1 = fragments["F1".to_owned()];
        todo!("translate CallExpression at Kotlin line 697");
        let query_traversal = ViaductQueryTraverser::new_query_traverser()::schema(schema)::root(fragment_f1)::root_parent_type(schema.query_type)::fragments_by_name(fragments)::coerced_variables(CoercedVariables::empty_variables())::build();
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 710");
        query_traversal.visit_post_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 720");
    }

    pub fn works_for_mutations(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 733"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 748"));
        let query_traversal = create_query_traversal(query, schema);
        todo!("translate WhenExpression at Kotlin line 754");
        todo!("translate CallExpression at Kotlin line 759");
    }

    pub fn works_for_subscriptions(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 790"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 805"));
        let query_traversal = create_query_traversal(query, schema);
        todo!("translate WhenExpression at Kotlin line 811");
        todo!("translate CallExpression at Kotlin line 816");
    }

    pub fn field_with_arguments(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 847"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 854"));
        let variables = map_of(todo!("translate BinaryExpression at Kotlin line 858"));
        let query_traversal = create_query_traversal(query, schema, variables);
        todo!("translate WhenExpression at Kotlin line 861");
        todo!("translate CallExpression at Kotlin line 866");
    }

    pub fn traverse_a_query_when_a_default_variable_is_a_list(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 880"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 887"));
        let variables = map_of(todo!("translate BinaryExpression at Kotlin line 891"));
        let query_traversal = create_query_traversal(query, schema, variables);
        todo!("translate WhenExpression at Kotlin line 894");
        todo!("translate CallExpression at Kotlin line 899");
    }

    pub fn traverse_a_query_when_a_default_variable_is_a_list_and_query_does_not_specify_variables(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 913"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 920"));
        let variables = HashMap::new();
        let query_traversal = create_query_traversal(query, schema, variables);
        todo!("translate WhenExpression at Kotlin line 927");
        todo!("translate CallExpression at Kotlin line 932");
    }

    pub fn simple_query(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 946"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 957"));
        let query_traversal = create_query_traversal(query, schema);
        todo!("translate WhenExpression at Kotlin line 963");
        todo!("translate CallExpression at Kotlin line 968");
    }

    pub fn query_with_non_null_and_lists(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1001"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1014"));
        let query_traversal = create_query_traversal(query, schema);
        todo!("translate WhenExpression at Kotlin line 1020");
        todo!("translate CallExpression at Kotlin line 1025");
    }

    pub fn query_with_inline_fragment(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1071"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1082"));
        let query_traversal = create_query_traversal(query, schema);
        let inline_fragment = query.children[0].children[0].children[1];
        assert(todo!("translate IsExpression at Kotlin line 1096"));
        todo!("translate WhenExpression at Kotlin line 1098");
        todo!("translate CallExpression at Kotlin line 1103");
    }

    pub fn query_with_inline_fragment_without_condition(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1137"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1148"));
        let query_traversal = create_query_traversal(query, schema);
        todo!("translate WhenExpression at Kotlin line 1161");
        todo!("translate CallExpression at Kotlin line 1166");
    }

    pub fn query_with_fragment(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1199"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1210"));
        let query_traversal = create_query_traversal(query, schema);
        let fragment_definition = query.children[1];
        assert(todo!("translate IsExpression at Kotlin line 1227"));
        todo!("translate WhenExpression at Kotlin line 1229");
        todo!("translate CallExpression at Kotlin line 1234");
    }

    pub fn query_with_skipped_fields(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1268"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1279"));
        let query_traversal = create_query_traversal(query, schema);
        todo!("translate WhenExpression at Kotlin line 1294");
        todo!("translate CallExpression at Kotlin line 1301");
    }

    pub fn query_with_skipped_fields_and_variables(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1334"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1345"));
        let variables = map_of(todo!("translate BinaryExpression at Kotlin line 1358"));
        let query_traversal = create_query_traversal(query, schema, variables);
        todo!("translate WhenExpression at Kotlin line 1361");
        todo!("translate CallExpression at Kotlin line 1368");
    }

    pub fn nested_fragments(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1401"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1416"));
        let variables = map_of(todo!("translate BinaryExpression at Kotlin line 1439"));
        let query_traversal = create_query_traversal(query, schema, variables);
        todo!("translate WhenExpression at Kotlin line 1442");
        todo!("translate CallExpression at Kotlin line 1447");
    }

    pub fn skipped_fragment(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1506"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1521"));
        let variables = map_of(todo!("translate BinaryExpression at Kotlin line 1531"));
        let query_traversal = create_query_traversal(query, schema, variables);
        todo!("translate WhenExpression at Kotlin line 1534");
        todo!("translate CallExpression at Kotlin line 1540");
    }

    pub fn skipped_inline_fragment(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1564"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1579"));
        let variables = map_of(todo!("translate BinaryExpression at Kotlin line 1588"));
        let query_traversal = create_query_traversal(query, schema, variables);
        todo!("translate WhenExpression at Kotlin line 1591");
        todo!("translate CallExpression at Kotlin line 1597");
    }

    pub fn skipped_field(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1621"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1637"));
        let variables = map_of(todo!("translate BinaryExpression at Kotlin line 1644"));
        let query_traversal = create_query_traversal(query, schema, variables);
        todo!("translate WhenExpression at Kotlin line 1647");
        todo!("translate CallExpression at Kotlin line 1653");
    }

    pub fn reduce_pre_order(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1676"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1687"));
        let query_traversal = create_query_traversal(query, schema);
        let reducer = mockk(true);
        todo!("translate BinaryExpression at Kotlin line 1695");
        todo!("translate BinaryExpression at Kotlin line 1699");
        todo!("translate BinaryExpression at Kotlin line 1703");
        let result = query_traversal.reduce_pre_order(reducer, 1);
        assert(result == 4);
        todo!("translate CallExpression at Kotlin line 1711");
    }

    pub fn reduce_post_order(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1721"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1732"));
        let query_traversal = create_query_traversal(query, schema);
        let reducer = mockk(true);
        todo!("translate BinaryExpression at Kotlin line 1740");
        todo!("translate BinaryExpression at Kotlin line 1744");
        todo!("translate BinaryExpression at Kotlin line 1748");
        let result = query_traversal.reduce_post_order(reducer, 1);
        assert(result == 4);
        todo!("translate CallExpression at Kotlin line 1756");
    }

    pub fn works_for_interfaces(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1767"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1785"));
        let query_traversal = create_query_traversal(query, schema);
        todo!("translate WhenExpression at Kotlin line 1791");
        todo!("translate CallExpression at Kotlin line 1796");
    }

    pub fn works_for_unions(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1827"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1845"));
        let query_traversal = create_query_traversal(query, schema);
        todo!("translate WhenExpression at Kotlin line 1851");
        todo!("translate CallExpression at Kotlin line 1856");
    }

    pub fn works_for_modified_types_non_null_list_elements(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1889"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1913"));
        let query_traversal = create_query_traversal(query, schema);
        todo!("translate WhenExpression at Kotlin line 1919");
        todo!("translate CallExpression at Kotlin line 1924");
    }

    pub fn works_with_introspection_fields(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 1967"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 1977"));
        let query_traversal = create_query_traversal(query, schema);
        todo!("translate WhenExpression at Kotlin line 1986");
        todo!("translate CallExpression at Kotlin line 1991");
    }

    pub fn v_763_handles_union_types_and_introspection_fields(&self, visit_fn: String) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2041"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2061"));
        let query_traversal = create_query_traversal(query, schema);
        todo!("translate WhenExpression at Kotlin line 2079");
        todo!("translate CallExpression at Kotlin line 2084");
    }

    pub fn can_select_an_arbitrary_root_node_with_coerced_variables_as_plain_map(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2131"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2144"));
        let sub_foo_field = query.children[0].children[0].children[0].children[0].children[0];
        todo!("translate CallExpression at Kotlin line 2155");
        let root_parent_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 2157");
        let query_traversal = ViaductQueryTraverser::new_query_traverser()::schema(schema)::root(sub_foo_field)::root_parent_type(root_parent_type)::variables(HashMap::new())::fragments_by_name(HashMap::new())::build();
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 2169");
    }

    pub fn can_select_an_arbitrary_root_node_with_coerced_variables(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2192"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2205"));
        let sub_foo_field = query.children[0].children[0].children[0].children[0].children[0];
        todo!("translate CallExpression at Kotlin line 2216");
        let root_parent_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 2218");
        let query_traversal = ViaductQueryTraverser::new_query_traverser()::schema(schema)::root(sub_foo_field)::root_parent_type(root_parent_type)::coerced_variables(CoercedVariables::empty_variables())::fragments_by_name(HashMap::new())::build();
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 2230");
    }

    pub fn builder_doesn_t_allow_null_arguments(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2253"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2263"));
        todo!("translate CallExpression at Kotlin line 2269");
        todo!("translate CallExpression at Kotlin line 2277");
        todo!("translate CallExpression at Kotlin line 2285");
    }

    pub fn builder_doesn_t_allow_ambiguous_arguments(&self) {
        todo!("translate CallExpression at Kotlin line 2296");
    }

    pub fn typename_special_field_doesn_t_have_a_fields_container_and_throws_exception(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2311"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2318"));
        let query_traversal = create_query_traversal(query, schema);
        let mut captured_env: Option<QueryVisitorFieldEnvironmentImpl> = None;
        todo!("translate BinaryExpression at Kotlin line 2325");
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 2333");
    }

    pub fn traverser_context_is_passed_along(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2341"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2352"));
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 2360");
    }

    pub fn traverser_context_parent_nodes_for_fragment_definitions(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2370"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2377"));
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 2385");
    }

    pub fn test_depth_first(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2393"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2404"));
        let visited_fields = vec![];
        let depth_visitor = todo!("translate ObjectLiteralExpression at Kotlin line 2411");
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_depth_first(depth_visitor);
        assert_eq!(6, visited_fields.len());
        assert_eq!("foo-ENTER".to_owned(), visited_fields[0]);
        assert_eq!("subFoo-ENTER".to_owned(), visited_fields[1]);
        assert_eq!("subFoo-LEAVE".to_owned(), visited_fields[2]);
        assert_eq!("foo-LEAVE".to_owned(), visited_fields[3]);
        assert_eq!("bar-ENTER".to_owned(), visited_fields[4]);
        assert_eq!("bar-LEAVE".to_owned(), visited_fields[5]);
    }

    pub fn test_accumulate_is_returned(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2436"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2443"));
        let query_traversal = create_query_traversal(query, schema);
        let visitor = todo!("translate ObjectLiteralExpression at Kotlin line 2448");
        let result = query_traversal.visit_depth_first(visitor);
        assert_eq!("RESULT".to_owned(), result);
    }

    pub fn can_select_an_interface_field_as_root_node(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2462"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2472"));
        let root_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 2477");
        let hello = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 2478");
        assert_eq!("hello".to_owned(), hello.name);
        let root_parent_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 2481");
        let query_traversal = ViaductQueryTraverser::new_query_traverser()::schema(schema)::root(hello)::root_parent_type(root_parent_type)::variables(HashMap::new())::fragments_by_name(HashMap::new())::build();
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 2493");
    }

    pub fn can_select___typename_field_as_root_node(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2501"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2515"));
        let root_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 2520");
        let type_name_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 2521");
        let root_parent_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 2522");
        let query_traversal = ViaductQueryTraverser::new_query_traverser()::schema(schema)::root(type_name_field)::root_parent_type(root_parent_type)::variables(HashMap::new())::fragments_by_name(HashMap::new())::build();
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 2535");
    }

    pub fn respects_visitor_with_control_result(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2543"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2553"));
        let query_traversal = ViaductQueryTraverser::new_query_traverser()::schema(schema)::document(query)::variables(HashMap::new())::build();
        todo!("translate BinaryExpression at Kotlin line 2565");
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 2571");
    }

    pub fn can_cope_with_scalar_object_field_visits(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2578"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2588"));
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 2599");
    }

    pub fn directive_arguments_are_not_visited(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2611"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2626"));
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_pre_order(self.visitor);
        todo!("translate CallExpression at Kotlin line 2634");
    }

    pub fn viaduct_query_traverser_always_visits_nodes_regardless_of_directives(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2642"));
        let visited_fields = vec![];
        let visitor = todo!("translate ObjectLiteralExpression at Kotlin line 2654");
        let query = create_query("query test { bar @include(if: false) }".to_owned());
        let query_traversal = create_query_traversal(query, schema);
        query_traversal.visit_pre_order(visitor);
        assert!(visited_fields.contains("bar".to_owned()), "ViaductQueryTraverser should visit 'bar' even with @include(if:false)".to_owned());
    }

    pub fn coerces_field_arguments_if_coerce_field_arguments_is_true(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2675"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2688"));
        let mut field_arg_map: HashMap<String, KotlinAny> = HashMap::new();
        let query_visitor_stub = todo!("translate ObjectLiteralExpression at Kotlin line 2696");
        let options = QueryTraversalOptions::default_options()::coerce_field_arguments(true);
        ViaductQueryTraverser::new_query_traverser()::schema(schema)::document(query)::coerced_variables(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 2708"))))::options(options)::build()::visit_pre_order(query_visitor_stub);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 2713")), field_arg_map);
    }

    pub fn does_not_coerce_field_arguments_if_coerce_field_arguments_is_false(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 2719"));
        let query = create_query(todo!("translate StringTemplateExpression at Kotlin line 2732"));
        let mut field_arg_map: HashMap<String, KotlinAny> = HashMap::new();
        let query_visitor_stub = todo!("translate ObjectLiteralExpression at Kotlin line 2740");
        let options = QueryTraversalOptions::default_options()::coerce_field_arguments(false);
        ViaductQueryTraverser::new_query_traverser()::schema(schema)::document(query)::coerced_variables(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 2752"))))::options(options)::build()::visit_pre_order(query_visitor_stub);
        assert_eq!(HashMap::new(), field_arg_map);
    }
}
