// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/VariablesResolverTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::mocks::MockSchema;
use crate::tests::mocks::MockVariablesResolver;
use crate::tests::mocks::create_engine_object_data;
use crate::selections_parser::SelectionsParser;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 22
pub struct VariablesResolverTest {
    engine_ctx: Inferred,
    schema: Inferred,
    object_data: Inferred,
    a: Inferred,
    b: Inferred,
    c: Inferred,
}

impl VariablesResolverTest {
    pub fn new() -> Self {
        Self { engine_ctx: mockk(), schema: MockSchema::mk("extend type Query { a:Int, b:Int }".to_owned()), object_data: create_engine_object_data(self.schema.schema.query_type, map_of(todo!("translate BinaryExpression at Kotlin line 28"), todo!("translate BinaryExpression at Kotlin line 28"))), a: VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 56"))), b: VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 57"))), c: VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 58"))) }
    }

    fn assert_match(&self, expected: VariablesResolver, actual: VariablesResolver, arguments: HashMap<String, Option<KotlinAny>>) -> Inferred { todo!("translate CallExpression at Kotlin line 35") }

    fn assert_match(&self, expected: Vec<VariablesResolver>, actual: Vec<VariablesResolver>, arguments: HashMap<String, Option<KotlinAny>>) -> Inferred { todo!("translate CallExpression at Kotlin line 47") }

    fn mk_resolver_ctx(&self, obj_data: Sync, arguments: HashMap<String, Option<KotlinAny>>) -> ResolveCtx { VariablesResolver::ResolveCtx::new(obj_data, arguments) }

    pub fn const_empty(&self) {
        assert_same(VariablesResolver::empty, VariablesResolver::const_(HashMap::new()));
        assert_not_same(VariablesResolver::empty, self.a);
    }

    pub fn validated_empty(&self) { todo!("translate CallExpression at Kotlin line 73") }

    pub fn validated_resolve(&self) { todo!("translate CallExpression at Kotlin line 79") }

    pub fn validated_null_value(&self) { todo!("translate CallExpression at Kotlin line 95") }

    pub fn validated_equality(&self) {
        assert_eq!(self.a.validated(), self.a.validated());
    }

    pub fn from_selection_set_variable_empty(&self) {
        assert_eq!(vec![], VariablesResolver::from_selection_set_variables(ParsedSelections::empty("Query".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![], false));
    }

    pub fn from_selection_set_variable_simple_argument(&self) {
        assert_match(vec![VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 124")))], VariablesResolver::from_selection_set_variables(ParsedSelections::empty("Query".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromArgumentVariable::new("a".to_owned(), "x.y".to_owned())], false), map_of(todo!("translate BinaryExpression at Kotlin line 133")));
    }

    pub fn from_selection_set_variable_multiple_arguments(&self) {
        assert_match(vec![VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 141"))), VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 142")))], VariablesResolver::from_selection_set_variables(ParsedSelections::empty("Query".to_owned()), ParsedSelections::empty("Query".to_owned()), vec![FromArgumentVariable::new("a".to_owned(), "x.y".to_owned()), FromArgumentVariable::new("b".to_owned(), "z".to_owned())], false), map_of(todo!("translate BinaryExpression at Kotlin line 154"), todo!("translate BinaryExpression at Kotlin line 155")));
    }

    pub fn from_selection_set_variables_field(&self) {
        let resolver_selections = SelectionsParser::parse("Query".to_owned(), "a b".to_owned());
        assert_match(vec![VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 165"))), VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 166")))], VariablesResolver::from_selection_set_variables(resolver_selections, ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("a".to_owned(), "a".to_owned()), FromObjectFieldVariable::new("b".to_owned(), "b".to_owned())], false));
    }

    pub fn from_selection_set_variables_path_of_from_selection_variable_is_empty(&self) {
        todo!("translate CallExpression at Kotlin line 182");
    }

    pub fn from_selection_set_variables_path_of_from_selection_variable_is_not_in_selection_set(&self) {
        todo!("translate CallExpression at Kotlin line 196");
    }

    pub fn from_selection_set_variables_from_query_field_variable(&self) {
        let query_selections = SelectionsParser::parse("Query".to_owned(), "a b".to_owned());
        assert_match(vec![VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 213"))), VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 214")))], VariablesResolver::from_selection_set_variables(ParsedSelections::empty("Query".to_owned()), query_selections, vec![FromQueryFieldVariable::new("a".to_owned(), "a".to_owned()), FromQueryFieldVariable::new("b".to_owned(), "b".to_owned())], false));
    }

    pub fn from_selection_set_variables_from_query_field_variable_with_empty_path(&self) {
        todo!("translate CallExpression at Kotlin line 230");
    }

    pub fn from_selection_set_variables_from_query_field_variable_without_query_selections(&self) {
        todo!("translate CallExpression at Kotlin line 244");
    }

    pub fn from_selection_set_variables_mixed_from_object_field_variable_and_from_query_field_variable(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), "a".to_owned());
        let query_selections = SelectionsParser::parse("Query".to_owned(), "b".to_owned());
        assert_match(vec![VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 262"))), VariablesResolver::const_(map_of(todo!("translate BinaryExpression at Kotlin line 263")))], VariablesResolver::from_selection_set_variables(object_selections, query_selections, vec![FromObjectFieldVariable::new("objVar".to_owned(), "a".to_owned()), FromQueryFieldVariable::new("queryVar".to_owned(), "b".to_owned())], false));
    }

    pub fn from_selection_set_variables_passes_for_checker_on_to_the_rss(&self) {
        let resolver_selections = SelectionsParser::parse("Query".to_owned(), "a".to_owned());
        let resolvers_for_checker = VariablesResolver::from_selection_set_variables(resolver_selections, ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("a".to_owned(), "a".to_owned())], true);
        assert_eq!(1, resolvers_for_checker.len());
        let rss_for_checker = resolvers_for_checker[0].required_selection_set;
        assert!(todo!("translate PostfixExpression at Kotlin line 290").for_checker);
        let resolvers_not_for_checker = VariablesResolver::from_selection_set_variables(resolver_selections, ParsedSelections::empty("Query".to_owned()), vec![FromObjectFieldVariable::new("a".to_owned(), "a".to_owned())], false);
        assert_eq!(1, resolvers_not_for_checker.len());
        let rss_not_for_checker = resolvers_not_for_checker[0].required_selection_set;
        assert_false(todo!("translate PostfixExpression at Kotlin line 302").for_checker);
    }

    pub fn variables_resolver_variable_names(&self) { todo!("translate CallExpression at Kotlin line 307") }

    pub fn variables_resolver_resolve(&self) { todo!("translate CallExpression at Kotlin line 320") }

    pub fn variables_resolver_check_disjoint(&self) {
        todo!("translate CallExpression at Kotlin line 343");
        todo!("translate CallExpression at Kotlin line 348");
        todo!("translate CallExpression at Kotlin line 353");
        todo!("translate CallExpression at Kotlin line 358");
    }
}

// Kotlin line 364
fn to_map(receiver: Vec<VariablesResolver>) -> HashMap<String, VariablesResolver> { todo!("translate CallExpression at Kotlin line 365").to_map() }
