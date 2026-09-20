use std::sync::Arc;

use vd_shared_bootstrap::execution_registry::{FieldEntryConfig, NodeEntryConfig};
use vd_shared_errors::throwable::Throwable;

use crate::engine_schema::EngineSchema;
use crate::field_resolver_executor::FieldResolverExecutor;
use crate::node_resolver_executor::NodeResolverExecutor;

/// Implemented by a tenant API to create its executors from the entries of the registry config.
pub trait ExecutorFactory: Send + Sync {
    fn create_field_resolver_executor(
        &self,
        config_data: &FieldEntryConfig,
        schema: &EngineSchema,
    ) -> Result<Arc<dyn FieldResolverExecutor>, Throwable>;
    fn create_node_resolver_executor(
        &self,
        config_data: &NodeEntryConfig,
        schema: &EngineSchema,
    ) -> Result<Arc<dyn NodeResolverExecutor>, Throwable>;
}
