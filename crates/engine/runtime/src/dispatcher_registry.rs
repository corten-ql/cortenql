// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/DispatcherRegistry.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::required_selection_set::RequiredSelectionSet;

// Kotlin line 7
pub trait DispatcherRegistry {
    fn get_field_resolver_dispatcher(&self, type_name: String, field_name: String) -> Option<FieldResolverDispatcher>;
    fn get_field_checker_dispatcher(&self, type_name: String, field_name: String) -> Option<CheckerDispatcher>;
    fn get_node_resolver_dispatcher(&self, type_name: String) -> Option<NodeResolverDispatcher>;
    fn get_type_checker_dispatcher(&self, type_name: String) -> Option<CheckerDispatcher>;
}

pub struct DispatcherRegistry_Companion {
    pub empty: DispatcherRegistry,
}

impl DispatcherRegistry_Companion {
    pub fn new() -> Self {
        Self { empty: Impl::new(HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new()) }
    }
}

pub struct DispatcherRegistry_Impl {
    pub field_resolver_dispatchers: HashMap<Coordinate, FieldResolverDispatcher>,
    pub node_resolver_dispatchers: HashMap<String, NodeResolverDispatcher>,
    pub field_checker_dispatchers: HashMap<Coordinate, CheckerDispatcher>,
    pub type_checker_dispatchers: HashMap<String, CheckerDispatcher>,
}

impl DispatcherRegistry_Impl {
    pub fn new(field_resolver_dispatchers: HashMap<Coordinate, FieldResolverDispatcher>, node_resolver_dispatchers: HashMap<String, NodeResolverDispatcher>, field_checker_dispatchers: HashMap<Coordinate, CheckerDispatcher>, type_checker_dispatchers: HashMap<String, CheckerDispatcher>) -> Self {
        Self { field_resolver_dispatchers, node_resolver_dispatchers, field_checker_dispatchers, type_checker_dispatchers }
    }

    pub fn get_field_resolver_dispatcher(&self, type_name: String, field_name: String) -> Inferred { self.field_resolver_dispatchers[Pair::new(type_name, field_name)] }

    pub fn get_field_checker_dispatcher(&self, type_name: String, field_name: String) -> Inferred { self.field_checker_dispatchers[Pair::new(type_name, field_name)] }

    pub fn get_node_resolver_dispatcher(&self, type_name: String) -> Option<NodeResolverDispatcher> { self.node_resolver_dispatchers[type_name] }

    pub fn get_type_checker_dispatcher(&self, type_name: String) -> Option<CheckerDispatcher> { self.type_checker_dispatchers[type_name] }

    pub fn get_field_checker_required_selection_sets(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet> {
        let checker_rss = todo!("translate SafeQualifiedExpression at Kotlin line 71");
        if checker_rss.is_null_or_empty() { return vec![] };
        return checker_rss;
    }

    pub fn get_field_resolver_required_selection_sets(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet> {
        let executor = get_field_resolver_dispatcher(type_name, field_name).unwrap_or_else(|| return vec![]);
        if executor.object_selection_set == None && executor.query_selection_set == None {
            return vec![];
        };
        return todo!("translate CallExpression at Kotlin line 85");
    }

    pub fn get_type_checker_required_selection_sets(&self, type_name: String) -> Vec<RequiredSelectionSet> { todo!("translate CallExpression at Kotlin line 92") }

    pub fn is_empty(&self) -> Inferred { self.field_resolver_dispatchers.is_empty() && self.node_resolver_dispatchers.is_empty() && self.field_checker_dispatchers.is_empty() && self.type_checker_dispatchers.is_empty() }
}
