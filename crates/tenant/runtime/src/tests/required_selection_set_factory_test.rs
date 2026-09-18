// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/bootstrap/RequiredSelectionSetFactoryTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver_base::ResolverBase;
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::default_grt_conv_factory::DefaultGRTConvFactory;
use vd_tenant_api::resolver_for::ResolverFor;
use vd_tenant_api::tests::mocks::mock_reflection_loader;
use vd_tenant_api::variables::Variables;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::selection_set_variable::FromArgumentVariable;
use vd_engine_api::selection_set_variable::FromObjectFieldVariable;
use vd_engine_api::selection_set_variable::FromQueryFieldVariable;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_engine_api::variables_resolver::variable_names;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::variables_provider_context_impl::VariablesProviderContextImpl;
use crate::resolver_execution_context_factory::VariablesProviderContextFactory;
use crate::internal_context_impl::InternalContextImpl;
use crate::variables_provider_info::VariablesProviderInfo;

// Kotlin line 34
pub struct RequiredSelectionSetFactoryTest {
    variables_provider_context_factory: Inferred,
    injector: Inferred,
}

impl RequiredSelectionSetFactoryTest {
    pub fn new() -> Self {
        Self { variables_provider_context_factory: todo!("translate ObjectLiteralExpression at Kotlin line 60"), injector: GuiceCodeInjector::new(Guice::create_injector()) }
    }

    fn mk_factory(&self) -> RequiredSelectionSetFactory { RequiredSelectionSetFactory }

    pub fn variables_provider_discovers_nested_variables_class_implementing_variables_provider(&self) {
        let info = todo!("translate ClassLiteralExpression at Kotlin line 105").variables_provider(self.injector);
        assert_eq!(set_of("y".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 106"));
    }

    pub fn variables_provider_returns_null_when_no_nested_variables_class_is_present(&self) {
        assert_null(todo!("translate ClassLiteralExpression at Kotlin line 111").variables_provider(self.injector));
    }

    pub fn variables_provider_throws_when_nested_variables_class_does_not_implement_variables_provider(&self) {
        todo!("translate CallExpression at Kotlin line 116");
    }

    pub fn create_required_selection_sets_conflicting_variable_names_should_throw_at_bootstrap_time(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("foo(x:\{})", x));
        let exception = todo!("translate CallExpression at Kotlin line 129");
        assert_not_null(exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 141").starts_with("Multiple VariablesResolver's provide a value for variable `x`".to_owned()));
    }

    pub fn create_required_selection_sets_variables_provider_variable_with_unbound_field_argument_should_be_allowed(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("bar(x:\{}, y:\{}, z:\{}) baz", bound_x, y, z));
        let rss = mk_factory().create_required_selection_sets(todo!("translate CallExpression at Kotlin line 149"), object_selections, None, self.variables_provider_context_factory, vec![FromArgumentVariable::new("boundX".to_owned(), "x".to_owned()), FromObjectFieldVariable::new("z".to_owned(), "baz".to_owned())]).first;
        assert_eq!(set_of("boundX".to_owned(), "y".to_owned(), "z".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 161"));
    }

    pub fn create_required_selection_sets_no_selections_returns_empty_despite_declarations(&self) {
        let result = mk_factory().create_required_selection_sets(todo!("translate CallExpression at Kotlin line 171"), None, None, self.variables_provider_context_factory, vec![FromArgumentVariable::new("alsoUnused".to_owned(), "arg".to_owned())]);
        assert_null(result.first);
        assert_null(result.second);
    }

    pub fn create_required_selection_sets_named_fragment_variables_use_both_producer_sources_and_retain_attribution(&self) {
        let selections = SelectionsParser::parse("Query".to_owned(), format!("fragment Main on Query { ...Part } fragment Part on Query { foo(x: \{}, y: \{}) }", provided, declared));
        let attribution = ExecutionAttribution::from_resolver("KotlinResolver".to_owned());
        let result = mk_factory().create_required_selection_sets(todo!("translate CallExpression at Kotlin line 191"), selections, None, self.variables_provider_context_factory, vec![FromArgumentVariable::new("declared".to_owned(), "arg".to_owned())], attribution);
        assert_eq!(set_of("provided".to_owned(), "declared".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 199"));
        assert_eq!(attribution, todo!("translate SafeQualifiedExpression at Kotlin line 200"));
    }

    pub fn create_required_selection_sets_no_variables(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), "__typename".to_owned());
        let rss = mk_factory().create_required_selection_sets(None, object_selections, None, self.variables_provider_context_factory, vec![]);
        assert_eq!(object_selections, todo!("translate SafeQualifiedExpression at Kotlin line 213"));
        assert_eq!(vec![], todo!("translate SafeQualifiedExpression at Kotlin line 214"));
        assert_null(rss.second);
    }

    pub fn create_required_selection_sets_from_argument(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("x(arg:\{})", x));
        let rss = mk_factory().create_required_selection_sets(None, object_selections, None, self.variables_provider_context_factory, vec![FromArgumentVariable::new("x".to_owned(), "x".to_owned())]);
        assert_eq!(object_selections, todo!("translate SafeQualifiedExpression at Kotlin line 230"));
        assert_eq!(set_of("x".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 231"));
        assert_null(rss.second);
    }

    pub fn create_required_selection_sets_variables_from_selections(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("x(arg:\{}), baz", y));
        let rss = mk_factory().create_required_selection_sets(None, object_selections, None, self.variables_provider_context_factory, vec![FromObjectFieldVariable::new("y".to_owned(), "baz".to_owned())]);
        assert_eq!(object_selections, todo!("translate SafeQualifiedExpression at Kotlin line 247"));
        assert_eq!(set_of("y".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 248"));
        assert_null(rss.second);
    }

    pub fn create_required_selection_sets_variables_from_variables_provider(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("foo(x: \{})", y));
        let rss = mk_factory().create_required_selection_sets(todo!("translate CallExpression at Kotlin line 256"), object_selections, None, self.variables_provider_context_factory, vec![]);
        assert_eq!(object_selections, todo!("translate SafeQualifiedExpression at Kotlin line 262"));
        assert_eq!(set_of("y".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 263"));
        assert_null(rss.second);
    }

    pub fn create_required_selection_sets_duplicate_variable_bindings(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("field(arg: \{})", x));
        todo!("translate CallExpression at Kotlin line 272");
        todo!("translate CallExpression at Kotlin line 286");
        todo!("translate CallExpression at Kotlin line 300");
    }

    pub fn create_required_selection_sets_variables_provider_declares_unused_variable_should_throw_at_bootstrap_time(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 318");
        assert_not_null(exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 334").starts_with("Cannot build required selection sets: found declarations for unused variables:".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 335").contains("undeclaredVar".to_owned()));
    }

    pub fn create_required_selection_sets_variables_provider_declares_variable_used_in_selection_set_should_be_allowed(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("foo(x: \{})", x));
        let rss = mk_factory().create_required_selection_sets(VariablesProviderInfo::new(set_of("x".to_owned()), todo!("translate LambdaExpression at Kotlin line 345")), object_selections, None, self.variables_provider_context_factory, vec![]);
        assert_eq!(set_of("x".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 353"));
        assert_null(rss.second);
    }

    pub fn create_required_selection_sets_declared_variables_and_variables_provider_variables_both_validated_for_usage(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 360");
        assert_not_null(exception.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 379").starts_with("Cannot build required selection sets: found declarations for unused variables:".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 380").contains("unusedProviderVar".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 381").contains("unusedAnnotationVar".to_owned()));
    }

    pub fn create_required_selection_sets_variables_provider_with_declared_variable_should_be_allowed(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("foo(y:\{}, z:\{})", y, z));
        let rss = mk_factory().create_required_selection_sets(VariablesProviderInfo::new(set_of("z".to_owned()), todo!("translate LambdaExpression at Kotlin line 392")), object_selections, None, self.variables_provider_context_factory, vec![FromArgumentVariable::new("y".to_owned(), "y".to_owned())]);
        assert_eq!(set_of("y".to_owned(), "z".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 401"));
        assert_null(rss.second);
    }

    pub fn variables_as_type_map(&self) {
        todo!("translate NamedFunction at Kotlin line 411");
        todo!("translate NamedFunction at Kotlin line 416");
        assert_type_map(HashMap::new());
        assert_type_map("".to_owned(), HashMap::new());
        assert_type_map("  ".to_owned(), HashMap::new());
        assert_type_map("\t".to_owned(), HashMap::new());
        assert_type_map("a:A".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 425")));
        assert_type_map("  a:A".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 426")));
        assert_type_map("a:A  ".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 427")));
        assert_type_map("a  :  A".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 428")));
        assert_type_map("a:A".to_owned(), "b:B".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 431"), todo!("translate BinaryExpression at Kotlin line 431")));
        assert_type_map("   a:A".to_owned(), "b:B".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 432"), todo!("translate BinaryExpression at Kotlin line 432")));
        assert_type_map("a:A".to_owned(), "b:B  ".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 433"), todo!("translate BinaryExpression at Kotlin line 433")));
        assert_throws("a:".to_owned());
        assert_throws(":a".to_owned());
        assert_throws("a:b:c".to_owned());
        assert_throws(":".to_owned());
    }

    pub fn create_required_selection_sets_query_value_fragment_only_no_object_value_fragment(&self) {
        let query_selections = SelectionsParser::parse("Query".to_owned(), format!("bar(y: \{}) baz", y));
        let rss = mk_factory().create_required_selection_sets(None, None, query_selections, self.variables_provider_context_factory, vec![FromQueryFieldVariable::new("y".to_owned(), "baz".to_owned())]);
        assert_null(rss.first);
        assert_eq!(set_of("y".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 458"));
    }

    pub fn create_required_selection_sets_dual_selection_sets_with_query_selections(&self) {
        let object_selections = SelectionsParser::parse("Foo".to_owned(), format!("foo(x: \{})", obj_var));
        let query_selections = SelectionsParser::parse("Query".to_owned(), format!("bar(y: \{}) baz", query_var));
        let selections = mk_factory().create_required_selection_sets(None, object_selections, query_selections, self.variables_provider_context_factory, vec![FromArgumentVariable::new("objVar".to_owned(), "x".to_owned()), FromQueryFieldVariable::new("queryVar".to_owned(), "baz".to_owned())]);
        assert_eq!(set_of("objVar".to_owned(), "queryVar".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 478"));
        assert_eq!(set_of("objVar".to_owned(), "queryVar".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 479"));
    }

    pub fn create_required_selection_sets_shared_variables_across_both_selection_sets(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("foo(x: \{})", shared));
        let query_selections = SelectionsParser::parse("Query".to_owned(), format!("bar(y: \{})", shared));
        let selections = mk_factory().create_required_selection_sets(None, object_selections, query_selections, self.variables_provider_context_factory, vec![FromArgumentVariable::new("shared".to_owned(), "x".to_owned())]);
        assert_eq!(set_of("shared".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 497"));
        assert_eq!(set_of("shared".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 498"));
    }

    pub fn create_required_selection_sets_query_selections_with_variables_provider(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("foo(x: \{})", obj_var));
        let query_selections = SelectionsParser::parse("Query".to_owned(), format!("bar(y: \{})", query_var));
        let selections = mk_factory().create_required_selection_sets(todo!("translate CallExpression at Kotlin line 506"), object_selections, query_selections, self.variables_provider_context_factory, vec![]);
        assert_eq!(set_of("objVar".to_owned(), "queryVar".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 522"));
        assert_eq!(set_of("objVar".to_owned(), "queryVar".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 523"));
    }

    pub fn create_required_selection_sets_from_query_field_variables(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("obj(x: \{})", obj_var));
        let query_selections = SelectionsParser::parse("Query".to_owned(), format!("query(y: \{}), queryData", query_var));
        let selections = mk_factory().create_required_selection_sets(None, object_selections, query_selections, self.variables_provider_context_factory, vec![FromArgumentVariable::new("objVar".to_owned(), "x".to_owned()), FromQueryFieldVariable::new("queryVar".to_owned(), "queryData".to_owned())]);
        assert_eq!(set_of("objVar".to_owned(), "queryVar".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 542"));
        assert_eq!(set_of("objVar".to_owned(), "queryVar".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 543"));
    }

    pub fn create_required_selection_sets_mixed_variable_sources_integration_test(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("obj(x: \{}, z: \{}), objData", obj_var, arg_var));
        let query_selections = SelectionsParser::parse("Query".to_owned(), format!("query(y: \{}, z: \{}), queryData", query_var, arg_var));
        let selections = mk_factory().create_required_selection_sets(None, object_selections, query_selections, self.variables_provider_context_factory, vec![FromObjectFieldVariable::new("objVar".to_owned(), "objData".to_owned()), FromQueryFieldVariable::new("queryVar".to_owned(), "queryData".to_owned()), FromArgumentVariable::new("argVar".to_owned(), "someArg".to_owned())]);
        assert_eq!(set_of("objVar".to_owned(), "queryVar".to_owned(), "argVar".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 565"));
        assert_eq!(set_of("objVar".to_owned(), "queryVar".to_owned(), "argVar".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 566"));
    }

    pub fn create_required_selection_sets_from_query_field_and_from_argument_combination_validation(&self) {
        let object_selections = SelectionsParser::parse("Query".to_owned(), format!("obj(x: \{})", arg_var));
        let query_selections = SelectionsParser::parse("Query".to_owned(), format!("query(y: \{}), baz", query_var));
        todo!("translate CallExpression at Kotlin line 579");
    }

    pub fn create_required_selection_sets_validation_error_for_empty_from_query_field_path(&self) {
        let mut query_selections = SelectionsParser::parse("Query".to_owned(), format!("foo(var: \{})", empty_var));
        let exception = todo!("translate CallExpression at Kotlin line 596");
        assert_eq!("Path for variable `emptyVar` is empty".to_owned(), exception.message);
    }

    pub fn create_required_selection_sets_from_query_field_without_query_value_fragment_should_fail(&self) {
        todo!("translate CallExpression at Kotlin line 611");
    }

    pub fn create_required_selection_sets_from_query_field_path_not_in_query_value_fragment_should_fail(&self) {
        todo!("translate CallExpression at Kotlin line 627");
    }
}

pub struct RequiredSelectionSetFactoryTest_MockArguments {

}

impl RequiredSelectionSetFactoryTest_MockArguments {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct RequiredSelectionSetFactoryTest_MockVariablesProvider {
    pub vars: HashMap<String, Option<KotlinAny>>,
}

impl RequiredSelectionSetFactoryTest_MockVariablesProvider {
    pub fn new(vars: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { vars }
    }

    pub async fn provide(&self, context: VariablesProviderContext<MockArguments>) -> HashMap<String, Option<KotlinAny>> { self.vars }
}

pub struct RequiredSelectionSetFactoryTest_TestResolverBase {

}

impl RequiredSelectionSetFactoryTest_TestResolverBase {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct RequiredSelectionSetFactoryTest_MyResolverBase {

}

impl RequiredSelectionSetFactoryTest_MyResolverBase {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct RequiredSelectionSetFactoryTest_MyResolverBase_MyVariablesProvider {

}

impl RequiredSelectionSetFactoryTest_MyResolverBase_MyVariablesProvider {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<MockArguments>) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 90")) }
}

pub struct RequiredSelectionSetFactoryTest_NoVariablesProviderResolver {

}

impl RequiredSelectionSetFactoryTest_NoVariablesProviderResolver {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct RequiredSelectionSetFactoryTest_InvalidVariablesClassResolver {

}

impl RequiredSelectionSetFactoryTest_InvalidVariablesClassResolver {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct RequiredSelectionSetFactoryTest_InvalidVariablesClassResolver_NotAVariablesProvider {

}

impl RequiredSelectionSetFactoryTest_InvalidVariablesClassResolver_NotAVariablesProvider {
    pub fn new() -> Self {
        Self {  }
    }
}
