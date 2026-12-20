//! The executor of a field resolver: the engine's view of a resolver function written by a tenant.
//!
//! The tenant runtime implements [`FieldResolverExecutor`]. The engine plans its required selections,
//! collects calls into batches and passes each one as a [`FieldSelector`].
use std::hash::{Hash, Hasher};
use std::sync::{Arc, LazyLock};

use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolver_instrumentation::ResolverInstrumentationContext;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::variable_definitions::{
    VariableFromArgumentDefinitions, VariableFromFieldDefinitions, VariableFromFunctionDefinitions,
};
use crate::api::JsonMap;

/// Gives an object once all its fields are resolved.
pub type SyncValueGetter =
    Arc<dyn Fn() -> BoxFuture<'static, Result<Arc<dyn SyncEngineObjectData>, Throwable>> + Send + Sync>;

/// One input of a field resolver. Kotlin: `FieldResolverExecutor.Selector`.
pub struct FieldSelector {
    /// The coerced arguments of the field.
    pub arguments: JsonMap,
    /// What is selected on the field, or `None` if its type cannot have selections.
    pub selections: Option<Arc<dyn EngineSelectionSet>>,
    /// Gives the data for the object selections of the resolver.
    pub sync_object_value_getter: SyncValueGetter,
    /// Gives the data for the query selections of the resolver.
    pub sync_query_value_getter: SyncValueGetter,
}
impl FieldSelector {
    /// Tells apart the items of a batch, since each item has its own getter. Without this, a data
    /// loader would give items with the same arguments the same result.
    fn item(&self) -> *const () {
        Arc::as_ptr(&self.sync_object_value_getter).cast()
    }
}
impl PartialEq for FieldSelector {
    fn eq(&self, other: &Self) -> bool {
        self.item() == other.item()
            && self.arguments == other.arguments
            && self.selections.as_deref() == other.selections.as_deref()
    }
}
impl Eq for FieldSelector {}
/// Leaves out the selections, because hashing them would go through a whole tree.
impl Hash for FieldSelector {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.item().hash(state);
        self.arguments.hash(state);
    }
}

/// The result of a batch: one entry for every selector.
pub type FieldResults = IndexMap<Arc<FieldSelector>, Result<EngineValue, Throwable>>;

/// Runs a resolver function written by a tenant.
pub trait FieldResolverExecutor: Send + Sync {
    /// The selections that the resolver requires on its parent object.
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>>;
    /// The selections that the resolver requires on the query type.
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>>;
    /// The variables of the required selections that come from arguments of the field. The engine provides
    /// them itself, in place of any resolver that the required selections have for the same variable.
    fn argument_variables(&self) -> &VariableFromArgumentDefinitions {
        static EMPTY: LazyLock<VariableFromArgumentDefinitions> = LazyLock::new(Default::default);
        &EMPTY
    }
    /// The variables of the required selections that come from fields of the parent object.
    fn object_field_variables(&self) -> &VariableFromFieldDefinitions {
        static EMPTY: LazyLock<VariableFromFieldDefinitions> = LazyLock::new(Default::default);
        &EMPTY
    }
    /// The variables of the required selections that come from fields of the query type.
    fn query_field_variables(&self) -> &VariableFromFieldDefinitions {
        static EMPTY: LazyLock<VariableFromFieldDefinitions> = LazyLock::new(Default::default);
        &EMPTY
    }
    /// The function of the tenant that computes variables, if the resolver has one.
    fn variables_from_function_provider(&self) -> Option<&Arc<dyn VariableFromFunctionDefinitions>> {
        None
    }
    /// Whether the result depends on what is selected on the field.
    fn is_selective(&self) -> bool;
    /// Unique for each resolver function. The same as the coordinate of the field.
    fn resolver_id(&self) -> &str;
    /// Describes the resolver to instrumentation and error reporting.
    fn metadata(&self) -> &ResolverMetadata;
    /// Whether [`batch_resolve`](Self::batch_resolve) accepts more than one selector.
    fn is_batching(&self) -> bool;
    /// Whether the resolver requires selections on its parent object or on the query type.
    fn has_required_selection_sets(&self) -> bool {
        self.object_selection_set().is_some() || self.query_selection_set().is_some()
    }
    /// Resolves the selectors, each to its own result.
    ///
    /// The future completes after all work that it started, and dropping it cancels that work.
    /// Selectors can come from different places in the request, so use
    /// [`invocation_context_for`](crate::api::batch_execution_context::invocation_context_for) to get the
    /// context of each one.
    fn batch_resolve<'a>(
        &'a self,
        selectors: &'a [Arc<FieldSelector>],
        context: &'a Arc<dyn EngineExecutionContext>,
        instrumentation_context: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<FieldResults, Throwable>>;
}
