// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/ViaductExecutionInputs.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_graphql::scoped_schema_builder::SchemaView;
use vd_shared_graphql::scoped_schema_builder::ScopedSchemaBuilder;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_runtime::viaduct_schema_extensions::schema_scoping_mode;

// Kotlin line 15
pub fn viaduct_execution_input(receiver: Companion, schema: EngineSchema, cfg: Config) -> Arb<ExecutionInput> { Arb::graph_ql_execution_input(schema.base_view, cfg)::todo!("translate CallExpression at Kotlin line 27") }

// Kotlin line 35
pub fn base_views() -> Inferred { Collections::synchronized_map(WeakHashMap::new()) }

// Kotlin line 44
pub fn base_view() -> EngineSchema { todo!("property initialization at Kotlin line 44") }
