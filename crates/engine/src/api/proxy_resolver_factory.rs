//! A hook that can replace resolver executors when the engine is built.
use std::sync::Arc;

use crate::api::field_resolver_executor::FieldResolverExecutor;
use crate::api::node_resolver_executor::NodeResolverExecutor;

/// Can replace executors at startup, for example to run resolvers remotely or to cache them.
///
/// The engine offers it every executor. For `None` the engine keeps the original. A replacement is
/// responsible for calling the original when needed.
pub trait ProxyResolverFactory: Send + Sync {
    /// A replacement for the executor of a field resolver, or `None` to keep it.
    fn proxy_field(&self, executor: &Arc<dyn FieldResolverExecutor>) -> Option<Arc<dyn FieldResolverExecutor>>;
    /// A replacement for the executor of a node resolver, or `None` to keep it.
    fn proxy_node(&self, executor: &Arc<dyn NodeResolverExecutor>) -> Option<Arc<dyn NodeResolverExecutor>>;
}

/// Keeps all executors.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoOpProxyResolverFactory;
impl ProxyResolverFactory for NoOpProxyResolverFactory {
    fn proxy_field(&self, _executor: &Arc<dyn FieldResolverExecutor>) -> Option<Arc<dyn FieldResolverExecutor>> {
        None
    }
    fn proxy_node(&self, _executor: &Arc<dyn NodeResolverExecutor>) -> Option<Arc<dyn NodeResolverExecutor>> {
        None
    }
}
