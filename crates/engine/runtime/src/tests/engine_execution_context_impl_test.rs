// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/EngineExecutionContextImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine::Engine;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::field_selectivity_provider::FieldSelectivityProvider;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use crate::tests::context_mocks::ContextMocks;
use crate::tests::mocks::create_dispatcher_registry;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 37
pub struct EngineExecutionContextImplTest {
    provider_selective_coordinate: Inferred,
    registry_selective_coordinate: Inferred,
    non_selective_coordinate: Inferred,
    full_schema: Inferred,
}

impl EngineExecutionContextImplTest {
    pub fn new() -> Self {
        Self { provider_selective_coordinate: Coordinate::new("Query".to_owned(), "empty".to_owned()), registry_selective_coordinate: Coordinate::new("Query".to_owned(), "registrySelective".to_owned()), non_selective_coordinate: Coordinate::new("Query".to_owned(), "nonSelective".to_owned()), full_schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 43").trim_indent()) }
    }

    pub fn copy_keeps_dataloaders_request_scoped(&self) {
        let eec = ContextMocks::new()::engine_execution_context_impl;
        let eec_copy = eec.copy();
        let resolver = todo!("translate CallExpression at Kotlin line 56");
        let batch_node_loader = eec.node_data_loader(resolver);
        let copy_batch_node_loader = eec_copy.node_data_loader(resolver);
        assert_same(batch_node_loader, copy_batch_node_loader);
        assert_same(eec.engine, eec_copy.engine);
        assert!(eec_copy.field_rss_origin_filtering_kill_switch_enabled);
    }

    pub fn shadow_fork_isolates_loaders_and_execution_state_from_its_parent(&self) {
        let handle = mockk();
        let environment = mockk();
        let parent = ContextMocks::new()::engine_execution_context_impl::copy(handle, environment);
        let node_resolver = todo!("translate CallExpression at Kotlin line 72");
        let field_resolver = todo!("translate CallExpression at Kotlin line 73");
        let parent_node_loader = parent.node_data_loader(node_resolver);
        let parent_field_loader = parent.field_data_loader(field_resolver);
        let shadow = parent.fork_for_shadow_execution();
        assert_not_same(parent_node_loader, shadow.node_data_loader(node_resolver));
        assert_not_same(parent_field_loader, shadow.field_data_loader(field_resolver));
        assert_same(parent_node_loader, parent.node_data_loader(node_resolver));
        assert_same(parent_field_loader, parent.field_data_loader(field_resolver));
        assert_same(handle, parent.execution_handle);
        assert_same(environment, parent.data_fetching_environment);
        assert_null(shadow.execution_handle);
        assert_null(shadow.data_fetching_environment);
        assert_same(parent.full_schema, shadow.full_schema);
        assert_same(parent.scoped_schema, shadow.scoped_schema);
        assert_same(parent.active_schema, shadow.active_schema);
    }

    pub fn mat_eligibility_combines_field_selectivity_provider_and_registry_metadata(&self) {
        let dispatcher_registry = create_dispatcher_registry(map_of(todo!("translate BinaryExpression at Kotlin line 98"), todo!("translate BinaryExpression at Kotlin line 103")));
        let context = engine_execution_context(MockFlagManager::disabled, dispatcher_registry);
        assert!(context.is_field_mat_eligible(self.provider_selective_coordinate));
        assert!(context.is_field_mat_eligible(self.registry_selective_coordinate));
        assert_false(context.is_field_mat_eligible(self.non_selective_coordinate));
    }

    pub fn field_mat_killswitch_overrides_either_selectivity_source_without_disabling_other_fields(&self, from_registry: bool) {
        let dispatcher_registry = create_dispatcher_registry(map_of(todo!("translate BinaryExpression at Kotlin line 126")));
        let coordinates = vec![self.provider_selective_coordinate, self.registry_selective_coordinate];
        let disabled = if from_registry { self.registry_selective_coordinate } else { self.provider_selective_coordinate };
        let context = engine_execution_context(todo!("translate ObjectLiteralExpression at Kotlin line 136"), dispatcher_registry);
        coordinates.todo!("translate CallExpression at Kotlin line 145");
        assert_false(context.is_field_mat_eligible(self.non_selective_coordinate));
    }

    pub fn field_mat_killswitch_observes_flag_changes_without_rebuilding_the_context(&self) {
        let mut disabled = false;
        let context = engine_execution_context(todo!("translate ObjectLiteralExpression at Kotlin line 159"));
        assert!(context.is_field_mat_eligible(self.provider_selective_coordinate));
        disabled = true;
        assert_false(context.is_field_mat_eligible(self.provider_selective_coordinate));
        assert_false(context.copy().is_field_mat_eligible(self.provider_selective_coordinate));
        assert_false(context.fork_for_shadow_execution().is_field_mat_eligible(self.provider_selective_coordinate));
        disabled = false;
        assert!(context.is_field_mat_eligible(self.provider_selective_coordinate));
    }

    pub fn mat_resolution_flag_is_latched_per_request(&self) {
        let mut enabled = true;
// REVIEW excluded engine selector:         let flag_manager = todo!("translate ObjectLiteralExpression at Kotlin line 179");
// REVIEW excluded engine selector:         let enabled_context = engine_execution_context(flag_manager);
        enabled = false;
        assert!(enabled_context.mat_resolution_enabled);
        assert!(enabled_context.copy().mat_resolution_enabled);
// REVIEW excluded engine selector:         assert_false(engine_execution_context(flag_manager).mat_resolution_enabled);
    }

    pub fn incremental_execution_requires_engine_capability_and_request_permission(&self, supports_incremental_execution: bool, incremental_execution: bool) {
        let engine = mockk();
        todo!("translate BinaryExpression at Kotlin line 198");
        let context = engine_execution_context(MockFlagManager::enabled, engine, incremental_execution);
        assert_eq!(supports_incremental_execution && incremental_execution, context.incremental_execution_enabled);
    }

    pub fn incremental_execution_choice_is_preserved_in_copies_and_shadow_executions(&self, incremental_execution: bool) {
        let context = engine_execution_context(MockFlagManager::disabled, incremental_execution);
        assert_eq!(incremental_execution, context.incremental_execution_enabled);
        assert_eq!(incremental_execution, context.copy().incremental_execution_enabled);
        assert_eq!(incremental_execution, context.fork_for_shadow_execution().incremental_execution_enabled);
    }

    pub fn custom_materialized_reader_is_preserved_in_copies_and_shadow_executions(&self) {
        let reader = todo!("translate CallExpression at Kotlin line 220");
        let context = engine_execution_context(MockFlagManager::disabled, reader);
        assert_same(reader, context.materialized_field_value_reader);
        assert_same(reader, context.copy().materialized_field_value_reader);
        assert_same(reader, context.fork_for_shadow_execution().materialized_field_value_reader);
    }

// REVIEW excluded engine selector:     fn engine_execution_context(&self, flag_manager: FlagManager, full_schema: EngineSchema, global_id_codec: GlobalIDCodec, dispatcher_registry: DispatcherRegistry, field_value_reader: MaterializedFieldValueReader, engine: Engine, incremental_execution: bool) -> EngineExecutionContextImpl {
// REVIEW excluded engine selector:         let factory = EngineExecutionContextFactory::new(FullSchema::new(full_schema), dispatcher_registry, SimplePerformantInstrumentation::new(), flag_manager, engine, global_id_codec, None, field_value_reader, todo!("translate CallExpression at Kotlin line 249"));
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 254");
    }
}
