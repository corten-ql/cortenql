// Draft only. Source core/engine/runtime/src/testFixtures/kotlin/viaduct/engine/runtime/mocks/Mocks.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use crate::checker_dispatcher_impl::CheckerDispatcherImpl;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::field_resolver_dispatcher_impl::FieldResolverDispatcherImpl;
use crate::node_resolver_dispatcher_impl::NodeResolverDispatcherImpl;

// Kotlin line 12
pub fn create_dispatcher_registry(field_resolver_executors: HashMap<Coordinate, FieldResolverExecutor>, node_resolver_executors: HashMap<String, NodeResolverExecutor>, field_checker_executors: HashMap<Coordinate, CheckerExecutor>, type_checker_executors: HashMap<String, CheckerExecutor>) -> DispatcherRegistry {
    return DispatcherRegistry::Impl::new(field_resolver_executors.todo!("translate CallExpression at Kotlin line 19").to_map(), node_resolver_executors.todo!("translate CallExpression at Kotlin line 20").to_map(), field_checker_executors.todo!("translate CallExpression at Kotlin line 21").to_map(), type_checker_executors.todo!("translate CallExpression at Kotlin line 22").to_map());
}
