// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/NodeEngineObjectDataImpl.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::caller::Caller;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::node_engine_object_data::NodeEngineObjectData;
use vd_engine_api::node_reference::NodeReference;

// Kotlin line 17
pub struct NodeEngineObjectDataImpl {
    pub id: String,
    pub type_: GraphQLObjectType,
    dispatcher_registry: DispatcherRegistry,
    caller: Option<Caller>,
    resolution_started: Inferred,
    state: Inferred,
    initial_state_ready: Inferred,
}

impl NodeEngineObjectDataImpl {
    pub fn new(id: String, type_: GraphQLObjectType, dispatcher_registry: DispatcherRegistry, caller: Option<Caller>) -> Self {
        Self { id, type_, dispatcher_registry, caller, resolution_started: AtomicBoolean::new(false), state: AtomicReference::new(State::pending), initial_state_ready: CompletableDeferred::new() }
    }

    pub async fn fetch(&self, selection: String) -> Option<KotlinAny> {
        if selection == "id".to_owned() { return self.id };
        let data = materialized_data();
        let source = data.todo!("translate CallExpression at Kotlin line 30");
        return (source.unwrap_or_else(|| data.first())).fetch(selection);
    }

    pub async fn fetch_or_null(&self, selection: String) -> Option<KotlinAny> {
        if selection == "id".to_owned() { return self.id };
        let source = materialized_data().todo!("translate CallExpression at Kotlin line 36");
        return todo!("translate SafeQualifiedExpression at Kotlin line 37");
    }

    pub async fn fetch_selections(&self) -> Vec<String> { todo!("translate CallExpression at Kotlin line 41") }

    pub async fn resolve_data(&self, selections: EngineSelectionSet, context: EngineExecutionContext) -> EngineObjectData {
        let is_first_resolution = self.resolution_started.compare_and_set(false, true);
        todo!("translate TryExpression at Kotlin line 50");
    }

    async fn resolve_lazy_data(&self, data: EngineObjectData, selections: EngineSelectionSet, context: EngineExecutionContext) -> EngineObjectData {
        let seen = Collections::new_set_from_map(IdentityHashMap::new());
        seen += self;
        let mut current = data;
        todo!("translate WhileExpression at Kotlin line 93");
        return current;
    }

    async fn materialized_data(&self) -> Vec<EngineObjectData> {
        todo!("translate WhileExpression at Kotlin line 105");
    }

    fn record_materialization(&self, data: EngineObjectData) {
        self.state.todo!("translate CallExpression at Kotlin line 115");
        self.initial_state_ready.complete(Unit);
    }

    fn record_initial_failure(&self, error: KotlinError) {
        if self.state.compare_and_set(State::pending, State::Failed::new(error)) {
            self.initial_state_ready.complete(Unit);
        };
    }
}

pub trait NodeEngineObjectDataImpl_State {

}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeEngineObjectDataImpl_State_Pending {

}

impl NodeEngineObjectDataImpl_State_Pending {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeEngineObjectDataImpl_State_Failed {
    pub error: KotlinError,
}

impl NodeEngineObjectDataImpl_State_Failed {
    pub fn new(error: KotlinError) -> Self {
        Self { error }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeEngineObjectDataImpl_State_Available {
    pub data: Vec<EngineObjectData>,
}

impl NodeEngineObjectDataImpl_State_Available {
    pub fn new(data: Vec<EngineObjectData>) -> Self {
        Self { data }
    }
}
