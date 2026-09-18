// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/ViaductDescriptorTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::root_field_reference::RootFieldReference;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_service_api::execution_input::ExecutionInput;

// Kotlin line 29
pub struct ViaductDescriptorTest {
    dump_call_config: Inferred,
}

impl ViaductDescriptorTest {
    pub fn new() -> Self {
        Self { dump_call_config: Config::default + (todo!("translate BinaryExpression at Kotlin line 337")) + (todo!("translate BinaryExpression at Kotlin line 338")) + (todo!("translate BinaryExpression at Kotlin line 339")) + (todo!("translate BinaryExpression at Kotlin line 340")) + (todo!("translate BinaryExpression at Kotlin line 341")) + (todo!("translate BinaryExpression at Kotlin line 342")) + (todo!("translate BinaryExpression at Kotlin line 343")) + (todo!("translate BinaryExpression at Kotlin line 344")) + (todo!("translate BinaryExpression at Kotlin line 345")) }
    }

    pub fn required_selection_set_descriptor_includes_variables_resolver_required_selection_set(&self) {
        let nested_rss = RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "b".to_owned()), vec![], false);
        let variables_resolver = todo!("translate ObjectLiteralExpression at Kotlin line 37");
        let rss = RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), format!("a(id: \{})", id)), vec![variables_resolver], false);
        let dump = rss.describe();
        assert_eq!("Query".to_owned(), dump.type_name);
        assert_eq!(vec!["id".to_owned()], dump.variables_resolvers.single().variable_names.sorted());
        assert_eq!("Query".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 56"));
        let rendered = dump.to_string();
        assert!(rendered.contains("type: Query".to_owned()));
        assert!(rendered.contains("variablesResolvers:".to_owned()));
        assert!(rendered.contains("- variables: [id]".to_owned()));
        assert!(rendered.contains("requiredSelectionSet:".to_owned()));
    }

    pub fn variables_resolver_descriptor_includes_nested_required_selection_set(&self) {
        let nested_rss = RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "b".to_owned()), vec![], false);
        let variables_resolver = todo!("translate ObjectLiteralExpression at Kotlin line 71");
        let dump = variables_resolver.describe();
        assert_eq!(set_of("value".to_owned()), dump.variable_names);
        assert_eq!("Query".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 84"));
        let rendered = dump.to_string();
        assert!(rendered.contains("- variables: [value]".to_owned()));
        assert!(rendered.contains("class:".to_owned()));
        assert!(rendered.contains("requiredSelectionSet:".to_owned()));
    }

    pub fn descriptor_includes_root_field_reference_parameters_without_resolving_it(&self) { todo!("translate CallExpression at Kotlin line 93") }

    pub fn required_selection_set_descriptor_includes_variables_resolver_calls_when_resolver_is_instrumented(&self) { todo!("translate CallExpression at Kotlin line 143") }

    pub fn required_selection_set_descriptor_stops_at_cycles(&self) {
        let mut rss: RequiredSelectionSet;
        let variables_resolver = todo!("translate ObjectLiteralExpression at Kotlin line 190");
        rss = RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), format!("a(id: \{})", id)), vec![variables_resolver], false);
        let rendered = rss.describe().to_string();
        assert!(rendered.contains("selections: <already described>".to_owned()));
    }

    pub fn generated_viaduct_descriptor_includes_schema_and_resolver_configuration(&self) { todo!("translate CallExpression at Kotlin line 213") }

    pub fn generated_viaduct_descriptor_includes_field_resolver_calls_when_factory_is_instrumented(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 246") }

    pub fn generated_viaduct_descriptor_includes_field_resolver_failures_when_factory_is_instrumented(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 283") }

    pub fn generated_viaduct_descriptor_includes_checker_calls_when_factory_is_instrumented(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 303") }

    fn sync_object_data(&self, object_type: GraphQLObjectType, data: HashMap<String, Option<KotlinAny>>) -> Sync { todo!("translate ObjectLiteralExpression at Kotlin line 363") }

    fn fake_engine_execution_context(&self) -> EngineExecutionContext { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 385") }
}

pub struct ViaductDescriptorTest_TestRootFieldReference {
    pub root_field_path: Vec<String>,
    pub type_: GraphQLObjectType,
    pub args: HashMap<String, Option<KotlinAny>>,
}

impl ViaductDescriptorTest_TestRootFieldReference {
    pub fn new(root_field_path: Vec<String>, type_: GraphQLObjectType, args: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { root_field_path, type_, args }
    }

    pub async fn fetch(&self, selection: String) -> Option<KotlinAny> { error("Reference must not be resolved".to_owned()) }

    pub async fn fetch_or_null(&self, selection: String) -> Option<KotlinAny> { error("Reference must not be resolved".to_owned()) }

    pub async fn fetch_selections(&self) -> Vec<String> { error("Reference must not be resolved".to_owned()) }
}
