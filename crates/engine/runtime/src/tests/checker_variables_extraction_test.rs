// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/CheckerVariablesExtractionTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::variables_resolver::FromArgument;
use vd_engine_api::variables_resolver::FromFieldVariablesResolver;
use vd_engine_api::tests::mocks::MockCheckerExecutor;
use vd_engine_api::tests::mocks::MockVariablesResolver;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::mocks::create_rss;
use vd_engine_api::tests::mocks::create_schema_with_wiring;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::variable_definitions::VariableFromFunctionDefinitions;
use crate::tests::context_mocks::ContextMocks;

// Kotlin line 24
pub struct CheckerVariablesExtractionTest {

}

impl CheckerVariablesExtractionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn retains_callback_identity_and_validates_its_complete_output_before_projection(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 28") }

    pub fn retained_callback_must_return_even_its_pruned_output_keys(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 50") }

    pub fn an_opaque_provider_remains_indivisible_when_any_declared_variable_survives(&self) {
        let provider = todo!("translate ObjectLiteralExpression at Kotlin line 72");
        assert_same(provider, provider.retain_checker_variables(set_of("prefix".to_owned())));
        assert_null(provider.retain_checker_variables(set_of("unrelated".to_owned())));
    }

    async fn invoke_provider(&self, provider: VariableFromFunctionDefinitions) -> HashMap<String, Option<KotlinAny>> {
        let schema = create_schema_with_wiring("extend type Query { value: String }".to_owned());
        return provider.provide_variables(create_engine_object_data(schema.schema.query_type, HashMap::new()), HashMap::new(), ContextMocks::new(schema)::engine_execution_context);
    }

    pub fn extracts_variables_referenced_only_inside_named_fragments(&self) {
        let required = create_rss("Item".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 101").trim_indent(), vec![FromArgument::new("argument".to_owned(), vec!["arg".to_owned()])], true);
        let extracted = extract_checker_variable_definitions(map_of(todo!("translate BinaryExpression at Kotlin line 109")));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 111")), extracted.get_value("input".to_owned()).from_arguments.variables);
    }

    pub fn follows_transitive_spreads_without_extracting_variables_from_unused_fragments(&self) {
        let required = create_rss("Item".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 120").trim_indent(), vec![FromArgument::new("argument".to_owned(), vec!["arg".to_owned()]), FromArgument::new("unused".to_owned(), vec!["unusedArg".to_owned()])], true);
        let extracted = extract_checker_variable_definitions(map_of(todo!("translate BinaryExpression at Kotlin line 134")));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 136")), extracted.get_value("input".to_owned()).from_arguments.variables);
    }

    pub fn extracts_the_variable_forms_supported_by_runtime2(&self) {
        let object_dependency = create_rss("Item".to_owned(), "owner".to_owned(), true);
        let query_dependency = create_rss("Query".to_owned(), "viewer".to_owned(), true);
        let provider = todo!("translate CallExpression at Kotlin line 144");
        let required = create_rss("Item".to_owned(), format!("policy(argument: \{}, owner: \{}, root: \{}, provided: \{})", argument, owner, root, provided), vec![FromArgument::new("argument".to_owned(), vec!["arg".to_owned()]), FromFieldVariablesResolver::new("owner".to_owned(), vec!["owner".to_owned()], object_dependency), FromFieldVariablesResolver::new("root".to_owned(), vec!["viewer".to_owned()], query_dependency), provider], true);
        let extracted = extract_checker_variable_definitions(map_of(todo!("translate BinaryExpression at Kotlin line 164"), todo!("translate BinaryExpression at Kotlin line 164")), "Item".to_owned(), "Query".to_owned(), CheckerExecutor::checker_type::field);
        let definitions = extracted.get_value("input".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 171")), definitions.from_arguments.variables);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 172")), definitions.from_object_fields.variables);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 173")), definitions.from_query_fields.variables);
        assert_eq!(set_of("provided".to_owned()), todo!("translate SafeQualifiedExpression at Kotlin line 174"));
        assert_same(ResolverVariableDefinitions::empty, extracted.get_value("empty".to_owned()));
    }

    pub fn dispatcher_defers_unsupported_extraction_until_definitions_are_read(&self) {
        let provider = todo!("translate CallExpression at Kotlin line 181");
        let required = create_rss("Item".to_owned(), format!("policy(value: \{})", provided), vec![provider], true);
        let dispatcher = CheckerDispatcherImpl::new(MockCheckerExecutor::new(map_of(todo!("translate BinaryExpression at Kotlin line 194"))), "Item".to_owned(), "Query".to_owned(), CheckerExecutor::checker_type::field);
        let failure = todo!("translate CallExpression at Kotlin line 200");
        assert!(failure.message.or_empty().contains("opaque variables resolver with its own required selection set".to_owned()));
    }

    pub fn type_checker_argument_variable_is_outside_the_supported_extraction_forms(&self) {
        let required = create_rss("Item".to_owned(), format!("policy(value: \{})", argument), vec![FromArgument::new("argument".to_owned(), vec!["arg".to_owned()])], true);
        let failure = todo!("translate CallExpression at Kotlin line 215");
        assert!(failure.message.or_empty().contains("Type checker input input".to_owned()));
    }
}
