// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/NodeEngineObjectDataImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::tests::mocks::MockSchema;
use crate::tests::context_mocks::ContextMocks;
use vd_shared_errors::unset_field_exception::UnsetFieldException;

// Kotlin line 35
pub struct NodeEngineObjectDataImplTest {
    schema: Inferred,
    test_type: Inferred,
    context: EngineExecutionContext,
    selections: EngineSelectionSet,
    dispatcher_registry: DispatcherRegistry,
    node_resolver: NodeResolverDispatcher,
    node_reference: NodeEngineObjectDataImpl,
    engine_object_data: EngineObjectData,
}

impl NodeEngineObjectDataImplTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 38").trim_indent()), test_type: self.schema.schema.get_object_type("TestType".to_owned()), context: todo!("derive property at Kotlin line 44"), selections: todo!("derive property at Kotlin line 45"), dispatcher_registry: todo!("derive property at Kotlin line 46"), node_resolver: todo!("derive property at Kotlin line 47"), node_reference: todo!("derive property at Kotlin line 48"), engine_object_data: todo!("derive property at Kotlin line 49") }
    }

    pub fn set_up(&self) {
        self.selections = mockk();
        self.dispatcher_registry = mockk();
        self.context = ContextMocks::new(self.schema, self.dispatcher_registry, MockFlagManager::new())::engine_execution_context;
        self.node_resolver = mockk();
        todo!("translate BinaryExpression at Kotlin line 61");
        todo!("translate CallExpression at Kotlin line 62").returns(self.node_resolver);
        self.engine_object_data = mockk();
        self.node_reference = NodeEngineObjectDataImpl::new("testID".to_owned(), self.test_type, self.dispatcher_registry);
    }

    pub fn test_fetch_id(&self) { todo!("translate CallExpression at Kotlin line 69") }

    pub fn first_resolution_provides_data_used_by_fetch(&self) { todo!("translate CallExpression at Kotlin line 75") }

    pub fn lazy_object_cycle_fails_resolution(&self) { todo!("translate CallExpression at Kotlin line 89") }

    pub fn test_node_resolver_not_found(&self) { todo!("translate CallExpression at Kotlin line 106") }

    pub fn later_resolutions_add_fields_to_the_node_reference(&self) { todo!("translate CallExpression at Kotlin line 120") }

    pub fn concurrent_resolutions_retain_both_results(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 142") }

    pub fn concurrent_success_remains_readable_when_first_resolution_fails(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 177") }

    pub fn later_resolution_failure_preserves_earlier_fields(&self) { todo!("translate CallExpression at Kotlin line 215") }

    pub fn successful_resolution_after_initial_failure_becomes_readable(&self) { todo!("translate CallExpression at Kotlin line 235") }

    pub fn fetch_waits_for_first_materialization(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 256") }

    pub fn present_null_remains_distinguishable_from_an_unset_field(&self) { todo!("translate CallExpression at Kotlin line 272") }

    pub fn missing_fields_retain_engine_object_data_behavior(&self) { todo!("translate CallExpression at Kotlin line 288") }

    pub fn overlapping_materializations_use_the_first_value(&self) { todo!("translate CallExpression at Kotlin line 302") }

    fn selections(&self, fields: String) -> EngineSelectionSet { self.context.engine_selection_set_factory.engine_selection_set("TestType".to_owned(), fields, HashMap::new()) }

    fn data(&self, fields: (String, Option<KotlinAny>)) -> ResolvedEngineObjectData {
        let builder = ResolvedEngineObjectData::Builder::new(self.test_type);
        fields.todo!("translate CallExpression at Kotlin line 322");
        return builder.build();
    }
}
