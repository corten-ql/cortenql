//! Selection sets as tenant APIs and resolvers see them, and the factory that creates them.
//!
//! `runtime::select` has the implementation. The syntax behind a selection set is a
//! `ParsedSelections`, or a `Fragment` when it is turned back into text.
use std::any::Any;
use std::sync::Arc;

use apollo_compiler::ast::{Argument, Selection};
use apollo_compiler::collections::IndexSet;
use apollo_compiler::Node;
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::parsed_selections::ParsedSelections;

use crate::api::data_fetching_environment::CortenQLDataFetchingEnvironment;
use crate::api::engine_schema::EngineSchema;
use crate::api::fragment::Fragment;
use crate::api::JsonMap;

/// One selected field.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EngineSelection {
    /// The type that the field is selected on, which can be narrower than the type of the selection set.
    pub type_condition: String,
    /// The name of the field in the schema.
    pub field_name: String,
    /// The alias, or the field name if there is none.
    pub selection_name: String,
}

/// Selections on a type, with the operations that the engine and tenant APIs need.
///
/// Unlike a plain list of selections, this applies `@skip` and `@include` where it can, and a view
/// for a narrower type keeps the fields selected on the wider one.
///
/// Many methods take a `type_name` together with a field or selection. The selections are first
/// narrowed or widened to that type. It can be any type that a fragment here could be spread on, see
/// <https://spec.graphql.org/draft/#sec-Fragment-Spread-Is-Possible>, and other types are an error.
pub trait EngineSelectionSet: Any + Send + Sync {
    /// The type that the selections are on.
    fn type_name(&self) -> &str;
    /// The schema that the selections are for.
    fn schema(&self) -> &EngineSchema;
    /// The text of [`to_fragment`](Self::to_fragment).
    fn document(&self) -> Result<String, Throwable> {
        Ok(self.to_fragment()?.document())
    }
    /// The values of the variables that the selections use.
    fn variables(&self) -> Result<JsonMap, Throwable> {
        Ok(self.to_fragment()?.variables().clone())
    }
    /// All selected fields. This includes fields that the current type does not have but that a
    /// related type does, such as `Bar.y` in `... on FooOrBar { ... on Bar { y } }` on type `Foo`.
    fn selections(&self) -> Vec<EngineSelection>;
    /// The selections that are missing because of `@skip` or `@include`. Reading one of them should
    /// give null, while reading a field that was never selected is a mistake.
    fn conditionally_excluded_result_keys(&self) -> IndexSet<String> {
        IndexSet::default()
    }
    /// The selections that have selections of their own.
    fn traversable_selections(&self) -> Vec<EngineSelection>;
    /// These selections as syntax, with `@skip` and `@include` applied where their variables are
    /// known. Fragment spreads become inline fragments. Variable references are kept.
    ///
    /// A field is missing if everything below it is left out.
    fn to_selection_set(&self) -> Result<Vec<Selection>, Throwable>;
    /// Like [`to_selection_set`](Self::to_selection_set), for selections that will be executed. If everything below
    /// a field is left out, the field stays and has `__typename`, so that it is still resolved: whoever reads the
    /// result waits for it. For the same reason it is never empty.
    fn to_executable_selection_set(&self) -> Result<Vec<Selection>, Throwable>;
    /// Fails if a variable is already defined.
    fn add_variables(&self, variables: &JsonMap) -> Result<Arc<dyn EngineSelectionSet>, Throwable>;
    /// These selections as a fragment on [`type_name`](Self::type_name), with their variables.
    fn to_fragment(&self) -> Result<Fragment, Throwable>;
    /// Wraps these selections in the field `node_field_name` of the query type. Fails if the type
    /// is neither `Node` nor an implementation of it.
    fn to_nodelike_selection_set(
        &self,
        node_field_name: &str,
        arguments: &[Node<Argument>],
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable>;
    /// These selections as one inline fragment, such as `... on Foo { id @skip(if:$var) }`, for use
    /// in the text of a larger selection set. That one must provide the variables.
    fn print_as_field_set(&self) -> Result<String, Throwable>;
    /// Whether the field is selected, under any alias.
    fn contains_field(&self, type_name: &str, field: &str) -> Result<bool, Throwable>;
    /// Whether there is a selection with this alias, or with this field name and no alias.
    fn contains_selection(&self, type_name: &str, selection_name: &str) -> Result<bool, Throwable>;
    /// Fails if there is no such selection.
    fn resolve_selection(&self, type_name: &str, selection_name: &str) -> Result<EngineSelection, Throwable>;
    /// Whether a field is selected on this type or a narrower one, or there is a fragment on one,
    /// even an empty fragment. Tells whether a client supports a member of a union or interface.
    fn requests_type(&self, type_name: &str) -> Result<bool, Throwable>;
    /// The selections below a field, merged over all its aliases. Fails if the field does not exist
    /// or cannot have selections.
    fn selection_set_for_field(&self, type_name: &str, field: &str) -> Result<Arc<dyn EngineSelectionSet>, Throwable>;
    /// Like [`selection_set_for_field`](Self::selection_set_for_field) for one selection name.
    fn selection_set_for_selection(
        &self,
        type_name: &str,
        selection_name: &str,
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable>;
    /// These selections as seen from `type_name`, which keeps what applies to that type.
    fn selection_set_for_type(&self, type_name: &str) -> Result<Arc<dyn EngineSelectionSet>, Throwable>;
    /// Whether no field is selected for any possible type, so executing this resolves nothing.
    /// Fields whose own selections are empty do count.
    fn is_empty(&self) -> bool;
    /// Whether executing this certainly returns no data, though it may resolve fields.
    fn is_transitively_empty(&self) -> Result<bool, Throwable>;
    /// The coerced arguments of a selection, or `None` if it does not exist.
    fn arguments_of_selection(&self, type_name: &str, selection_name: &str) -> Result<Option<JsonMap>, Throwable>;
    /// The directives on a selection, or `None` if it does not exist.
    fn field_directives_of_selection(
        &self,
        _type_name: &str,
        _selection_name: &str,
    ) -> Result<Option<Arc<dyn FieldDirectives>>, Throwable> {
        Ok(None)
    }
    /// Kotlin: `equals`. Data loaders use it to find requests for the same thing.
    fn is_equal(&self, other: &dyn EngineSelectionSet) -> bool;
}

impl PartialEq for dyn EngineSelectionSet {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::addr_eq(self, other) || self.is_equal(other)
    }
}
impl Eq for dyn EngineSelectionSet {}

/// Kotlin: `EngineSelectionSet.Factory`.
pub trait EngineSelectionSetFactory: Send + Sync {
    /// `selections` is either a list of fields or a document of fragments.
    fn from_text(
        &self,
        type_name: &str,
        selections: &str,
        variables: JsonMap,
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable>;
    /// A selection set from selections that are already parsed.
    fn from_parsed(
        &self,
        selections: ParsedSelections,
        variables: JsonMap,
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable>;
    /// The selections on the value of the field that is being fetched, or `None` if the type of the
    /// field cannot have selections.
    fn from_environment(
        &self,
        environment: &dyn CortenQLDataFetchingEnvironment,
    ) -> Result<Option<Arc<dyn EngineSelectionSet>>, Throwable>;
}

/// The directives on a selected field.
pub trait FieldDirectives: Send + Sync {
    /// Whether the field has this directive. With `args`, it must also accept the coerced arguments.
    fn has_directive(&self, name: &str, args: Option<&dyn Fn(&JsonMap) -> bool>) -> Result<bool, Throwable>;
}
