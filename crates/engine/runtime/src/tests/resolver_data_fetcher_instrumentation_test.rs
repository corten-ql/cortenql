// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/instrumentation/ResolverDataFetcherInstrumentationTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::resolution_policy::ResolutionPolicy;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::engine_result_local_context::EngineResultLocalContext;
use crate::mat_source::MatSource;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::composite_local_context::CompositeLocalContext;
use vd_engine_api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;

// Kotlin line 27
pub struct ResolverDataFetcherInstrumentationTest {
    mock_dispatcher_registry: DispatcherRegistry,
    mock_schema: GraphQLSchema,
    test_class: ResolverDataFetcherInstrumentation,
    type_name: String,
    field_name: String,
}

impl ResolverDataFetcherInstrumentationTest {
    pub fn new() -> Self {
        Self { mock_dispatcher_registry: mockk(), mock_schema: mockk(), test_class: todo!("derive property at Kotlin line 30"), type_name: "typeName".to_owned(), field_name: "fieldName".to_owned() }
    }

    pub fn setup_mocks(&self) {
        clear_mocks(self.mock_dispatcher_registry, self.mock_schema);
        self.test_class = ResolverDataFetcherInstrumentation::new(self.mock_dispatcher_registry);
    }

    pub fn test_getting_provided_data_fetcher_whenever_resolver_registry_is_null(&self) {
        todo!("translate BinaryExpression at Kotlin line 44");
        let mock_params: InstrumentationFieldFetchParameters = mockk();
        let mock_data_fetcher: DataFetcher<KotlinAny> = mockk();
        mock_df_env(mock_params);
        let received_fetcher = self.test_class.instrument_data_fetcher(mock_data_fetcher, mock_params, None);
        assert_eq!(mock_data_fetcher, received_fetcher);
    }

    pub fn test_getting_resolver_data_fetcher_via_intrumentation(&self) {
        let mock_params: InstrumentationFieldFetchParameters = mockk();
        let mock_data_fetcher: DataFetcher<KotlinAny> = mockk();
        mock_df_env(mock_params);
        todo!("translate BinaryExpression at Kotlin line 63");
        todo!("translate BinaryExpression at Kotlin line 64");
        let received_fetcher = self.test_class.instrument_data_fetcher(mock_data_fetcher, mock_params, None);
        assert_not_equals(mock_data_fetcher, received_fetcher);
    }

    pub fn parent_managed_policy_preserves_data_fetcher(&self) {
        let mock_params: InstrumentationFieldFetchParameters = mockk();
        let mock_data_fetcher: DataFetcher<KotlinAny> = mockk();
        mock_df_env(mock_params, EngineExecutionContextImpl::FieldExecutionScopeImpl::new(ResolutionPolicy::parent_managed));
        todo!("translate BinaryExpression at Kotlin line 84");
        let received_fetcher = self.test_class.instrument_data_fetcher(mock_data_fetcher, mock_params, None);
        assert_eq!(mock_data_fetcher, received_fetcher);
    }

    pub fn a_field_its_parent_s_value_supplies_preserves_data_fetcher(&self) {
        let mock_data_fetcher: DataFetcher<KotlinAny> = mockk();
        assert_eq!(mock_data_fetcher, instrument_under_supplied_parent(mock_data_fetcher, true));
    }

    pub fn a_field_its_parent_s_value_does_not_supply_uses_its_resolver(&self) {
        let mock_data_fetcher: DataFetcher<KotlinAny> = mockk();
        assert_not_equals(mock_data_fetcher, instrument_under_supplied_parent(mock_data_fetcher, false));
    }

    fn instrument_under_supplied_parent(&self, data_fetcher: DataFetcher<KotlinAny>, supplied: bool) -> DataFetcher<KotlinAny> {
        let parent_type = GraphQLObjectType::new_object()::name(self.type_name)::build();
        let parent = ObjectEngineResultImpl::new_for_type(parent_type, MatSource::Ledger::new(mockk(), todo!("translate LambdaExpression at Kotlin line 116")));
        let mock_params: InstrumentationFieldFetchParameters = mockk();
        mock_df_env(mock_params);
        let df_env = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 120");
        todo!("translate BinaryExpression at Kotlin line 121");
        todo!("translate BinaryExpression at Kotlin line 122");
        todo!("translate BinaryExpression at Kotlin line 132");
        return self.test_class.instrument_data_fetcher(data_fetcher, mock_params, None);
    }

    pub fn test_has_resolver(&self) {
        todo!("translate BinaryExpression at Kotlin line 139");
        assert!(self.test_class.has_resolver(self.type_name, self.field_name));
    }

    fn mock_df_env(&self, mock_params: InstrumentationFieldFetchParameters, field_scope: FieldExecutionScope) {
        let df_env: ViaductDataFetchingEnvironment = mockk();
        todo!("translate BinaryExpression at Kotlin line 149");
        let eec: EngineExecutionContext = mockk();
        todo!("translate BinaryExpression at Kotlin line 152");
        todo!("translate BinaryExpression at Kotlin line 153");
        let parent_type: GraphQLScalarType = mockk();
        todo!("translate BinaryExpression at Kotlin line 156");
        todo!("translate BinaryExpression at Kotlin line 157");
        let field_def: GraphQLFieldDefinition = mockk();
        todo!("translate BinaryExpression at Kotlin line 160");
        todo!("translate BinaryExpression at Kotlin line 161");
    }
}
