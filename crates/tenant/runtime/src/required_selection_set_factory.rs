// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/bootstrap/RequiredSelectionSetFactory.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver_base::ResolverBase;
use vd_tenant_api::variables::Variables;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::selection_set_variable::SelectionSetVariable;
use vd_engine_api::required_selection_set_support::RequiredSelectionSetSupport;
use vd_shared_graphql::parsed_selections::ParsedSelections;
use vd_service_api::code_injector::CodeInjector;
use crate::resolver_execution_context_factory::VariablesProviderContextFactory;
use crate::variables_provider_executor::VariablesProviderExecutor;
use crate::variables_provider_info::VariablesProviderInfo;

// Kotlin line 21
pub struct RequiredSelectionSetFactory {

}

impl RequiredSelectionSetFactory {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_required_selection_sets(&self, variables_provider: Option<VariablesProviderInfo>, object_selections: Option<ParsedSelections>, query_selections: Option<ParsedSelections>, variables_provider_context_factory: VariablesProviderContextFactory, variables: Vec<SelectionSetVariable>, attribution: Option<ExecutionAttribution>) -> (Option<RequiredSelectionSet>, Option<RequiredSelectionSet>) {
        if object_selections == None && query_selections == None {
            return Pair::new(None, None);
        };
        let selection_sets = RequiredSelectionSetSupport::build_required_selection_sets(RequiredSelectionSetSupport::AssemblyInput::new(object_selections, query_selections, variables, list_of_not_null(todo!("translate SafeQualifiedExpression at Kotlin line 46")), attribution));
        return Pair::new(selection_sets.object_selections, selection_sets.query_selections);
    }
}

// Kotlin line 55
pub fn variables_provider(receiver: KClass<ResolverBase<KotlinAny>>, injector: CodeInjector) -> Option<VariablesProviderInfo> { todo!("translate SafeQualifiedExpression at Kotlin line 61") }

// Kotlin line 73
pub fn as_type_map(receiver: Variables) -> HashMap<String, String> { RequiredSelectionSetSupport::parse_variable_type_entries(types.to_list()) }
