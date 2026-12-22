//! Implementations of the contracts that panic when a test uses more than it should.
use std::sync::Arc;

use apollo_compiler::ast::{Argument, Field, FieldDefinition, Selection};
use apollo_compiler::Node;
use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

use crate::api::data_fetching_environment::CortenQLDataFetchingEnvironment;
use crate::api::engine::Engine;
use crate::api::engine_execution_context::{EngineExecutionContext, ExecutionHandle, FieldExecutionScope};
use crate::api::engine_object_data::{GraphQLObjectType, NodeReference, RootFieldReference, SyncEngineObjectData};
use crate::api::engine_schema::{EngineSchema, FullSchema};
use crate::api::engine_selection_set::{EngineSelection, EngineSelectionSet, EngineSelectionSetFactory};
use crate::api::execution_input::RequestContext;
use crate::api::execution_result::ExecutionResult;
use crate::api::fragment::Fragment;
use crate::api::global_id_codec::GlobalIDCodec;
use crate::api::options::{CompleteSelectionSetOptions, ResolveSelectionSetOptions};
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;

type Batch = Box<dyn Fn(&str) -> Result<Arc<dyn EngineExecutionContext>, Throwable> + Send + Sync>;

#[derive(Default)]
pub struct StubContext {
    pub scope: FieldExecutionScope,
    /// Makes this the context of a batch of nodes. Finds the context for an ID.
    pub batch: Option<Batch>,
}
pub fn context() -> Arc<dyn EngineExecutionContext> {
    Arc::new(StubContext::default())
}

impl EngineExecutionContext for StubContext {
    fn full_schema(&self) -> &FullSchema {
        unimplemented!()
    }
    fn scoped_schema(&self) -> &EngineSchema {
        unimplemented!()
    }
    fn active_schema(&self) -> &EngineSchema {
        unimplemented!()
    }
    fn engine_selection_set_factory(&self) -> &Arc<dyn EngineSelectionSetFactory> {
        unimplemented!()
    }
    fn global_id_codec(&self) -> &Arc<dyn GlobalIDCodec> {
        unimplemented!()
    }
    fn request_context(&self) -> Option<&RequestContext> {
        unimplemented!()
    }
    fn engine(&self) -> &Arc<dyn Engine> {
        unimplemented!()
    }
    fn execution_handle(&self) -> Option<Arc<dyn ExecutionHandle>> {
        unimplemented!()
    }
    fn field_scope(&self) -> &FieldExecutionScope {
        &self.scope
    }
    fn resolve_selection_set<'a>(
        &'a self,
        _: &'a Arc<dyn EngineSelectionSet>,
        _: ResolveSelectionSetOptions,
    ) -> BoxFuture<'a, Result<Arc<dyn SyncEngineObjectData>, Throwable>> {
        unimplemented!()
    }
    fn complete_selection_set<'a>(
        &'a self,
        _: &'a Arc<RequiredSelectionSet>,
        _: &'a JsonMap,
        _: CompleteSelectionSetOptions,
    ) -> BoxFuture<'a, Result<ExecutionResult, Throwable>> {
        unimplemented!()
    }
    fn create_node_reference(&self, _: &str, _: &GraphQLObjectType) -> Arc<dyn NodeReference> {
        unimplemented!()
    }
    fn create_root_field_reference(
        &self,
        _: Vec<String>,
        _: &GraphQLObjectType,
        _: JsonMap,
    ) -> Arc<dyn RootFieldReference> {
        unimplemented!()
    }
    fn has_modern_node_resolver(&self, _: &str) -> bool {
        unimplemented!()
    }
    fn as_batch(&self) -> Option<&dyn crate::api::batch_execution_context::BatchExecutionContext> {
        self.batch.is_some().then_some(self)
    }
}
impl crate::api::batch_execution_context::BatchExecutionContext for StubContext {
    fn invocation_context_for(
        &self,
        selector: crate::api::batch_execution_context::BatchSelector<'_>,
    ) -> Result<Arc<dyn EngineExecutionContext>, Throwable> {
        match selector {
            crate::api::batch_execution_context::BatchSelector::Node(node) => self.batch.as_ref().unwrap()(&node.id),
            crate::api::batch_execution_context::BatchSelector::Field(_) => unimplemented!(),
        }
    }
}

/// Equal to other stubs with the same text.
pub struct StubSelections(pub &'static str);
pub fn selections(text: &'static str) -> Arc<dyn EngineSelectionSet> {
    Arc::new(StubSelections(text))
}

type SelectionSetResult = Result<Arc<dyn EngineSelectionSet>, Throwable>;
impl EngineSelectionSet for StubSelections {
    fn type_name(&self) -> &str {
        unimplemented!()
    }
    fn schema(&self) -> &EngineSchema {
        unimplemented!()
    }
    fn selections(&self) -> Vec<EngineSelection> {
        unimplemented!()
    }
    fn traversable_selections(&self) -> Vec<EngineSelection> {
        unimplemented!()
    }
    fn to_selection_set(&self) -> Result<Vec<Selection>, Throwable> {
        unimplemented!()
    }
    fn to_executable_selection_set(&self) -> Result<Vec<Selection>, Throwable> {
        unimplemented!()
    }
    fn add_variables(&self, _: &JsonMap) -> SelectionSetResult {
        unimplemented!()
    }
    fn to_fragment(&self) -> Result<Fragment, Throwable> {
        unimplemented!()
    }
    fn to_nodelike_selection_set(&self, _: &str, _: &[Node<Argument>]) -> SelectionSetResult {
        unimplemented!()
    }
    fn print_as_field_set(&self) -> Result<String, Throwable> {
        unimplemented!()
    }
    fn contains_field(&self, _: &str, _: &str) -> Result<bool, Throwable> {
        unimplemented!()
    }
    fn contains_selection(&self, _: &str, _: &str) -> Result<bool, Throwable> {
        unimplemented!()
    }
    fn resolve_selection(&self, _: &str, _: &str) -> Result<EngineSelection, Throwable> {
        unimplemented!()
    }
    fn requests_type(&self, _: &str) -> Result<bool, Throwable> {
        unimplemented!()
    }
    fn selection_set_for_field(&self, _: &str, _: &str) -> SelectionSetResult {
        unimplemented!()
    }
    fn selection_set_for_selection(&self, _: &str, _: &str) -> SelectionSetResult {
        unimplemented!()
    }
    fn selection_set_for_type(&self, _: &str) -> SelectionSetResult {
        unimplemented!()
    }
    fn is_empty(&self) -> bool {
        unimplemented!()
    }
    fn is_transitively_empty(&self) -> Result<bool, Throwable> {
        unimplemented!()
    }
    fn arguments_of_selection(&self, _: &str, _: &str) -> Result<Option<JsonMap>, Throwable> {
        unimplemented!()
    }
    fn is_equal(&self, other: &dyn EngineSelectionSet) -> bool {
        let other: &dyn std::any::Any = other;
        other.downcast_ref::<Self>().is_some_and(|other| self.0 == other.0)
    }
}

/// Has only a context and the field being fetched.
pub struct StubEnvironment {
    pub context: Arc<dyn EngineExecutionContext>,
    pub merged_field: Vec<Node<Field>>,
}
impl CortenQLDataFetchingEnvironment for StubEnvironment {
    fn engine_execution_context(&self) -> &Arc<dyn EngineExecutionContext> {
        &self.context
    }
    fn merged_field(&self) -> &[Node<Field>] {
        &self.merged_field
    }
    fn field_definition(&self) -> &Node<FieldDefinition> {
        unimplemented!()
    }
    fn parent_type(&self) -> &GraphQLObjectType {
        unimplemented!()
    }
    fn arguments(&self) -> &JsonMap {
        unimplemented!()
    }
    fn path(&self) -> &ResultPath {
        unimplemented!()
    }
}
