// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/FieldResolverDispatcherImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::selection_set_variable::FromArgumentVariable;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::variable_definitions::VariableFromArgumentDefinitions;

// Kotlin line 14
pub struct FieldResolverDispatcherImpl {
    resolver: FieldResolverExecutor,
    pub is_batching: bool,
    pub object_selection_set: Option<RequiredSelectionSet>,
    pub query_selection_set: Option<RequiredSelectionSet>,
    pub is_selective: bool,
    pub variable_definitions: Inferred,
    pub has_required_selection_sets: bool,
    pub resolver_metadata: ResolverMetadata,
}

impl FieldResolverDispatcherImpl {
    pub fn new(resolver: FieldResolverExecutor) -> Self {
        Self { resolver, is_batching: resolver.is_batching, object_selection_set: todo!("translate SafeQualifiedExpression at Kotlin line 29"), query_selection_set: todo!("translate SafeQualifiedExpression at Kotlin line 33"), is_selective: resolver.is_selective, variable_definitions: ResolverVariableDefinitions::new(resolver.argument_variables, resolver.object_field_variables, resolver.query_field_variables, resolver.variables_from_function_provider), has_required_selection_sets: resolver.has_required_selection_sets(), resolver_metadata: resolver.metadata }
    }

    pub async fn resolve(&self, arguments: HashMap<String, Option<KotlinAny>>, object_value_factory: EngineObjectDataFactory, query_value_factory: EngineObjectDataFactory, selections: Option<EngineSelectionSet>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> Option<KotlinAny> {
        let loader = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 59")).field_data_loader(self.resolver);
        let sync_object_value_getter: Box<dyn Fn() -> Sync> = todo!("translate LambdaExpression at Kotlin line 61");
        let sync_query_value_getter: Box<dyn Fn() -> Sync> = todo!("translate LambdaExpression at Kotlin line 64");
        let selector = FieldResolverExecutor::Selector::new(arguments, selections, sync_object_value_getter, sync_query_value_getter);
        return loader.load_by_key(selector, context, instrumentation_context).get_or_throw();
    }

    fn with_argument_variables(&self, argument_variables: VariableFromArgumentDefinitions) -> RequiredSelectionSet {
        if argument_variables.variables.is_empty() { return self };
        let argument_variable_names = argument_variables.variable_names;
        let legacy_variables_resolvers = variables_resolvers.todo!("translate CallExpression at Kotlin line 82");
        let argument_variables_resolvers = VariablesResolver::from_selection_set_variables(selections, selections, argument_variables.variables.todo!("translate CallExpression at Kotlin line 88"), false, attribution);
        return RequiredSelectionSet::new(selections, legacy_variables_resolvers + argument_variables_resolvers, for_checker, attribution, execution_condition);
    }
}
