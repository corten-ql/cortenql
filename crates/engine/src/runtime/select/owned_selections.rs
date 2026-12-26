//! Finds the selections that a resolver is responsible for. They end at fields and nodes that have
//! their own resolvers.
use std::any::Any;
use std::cell::Cell;
use std::sync::Arc;

use apollo_compiler::ast::{InlineFragment, Selection};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{IllegalStateException, Throwable};

use super::extensions::typename_syntax;
use super::projected_engine_selection_set::ProjectedEngineSelectionSet;
use super::selection_set::{EngineSelectionSetImpl, FieldSelection};
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::resolver_metadata::ResolverType;
use crate::runtime::execution::needed_fields::MAX_TOLD_FIELDS;
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;

/// The selections that the current resolver is responsible for.
///
/// Left out are introspection fields, fields with their own resolver, and what is below a field
/// whose objects all have a node resolver. For a node resolver the node at the top is its own,
/// but its `id` is left out. Fails for a selection set that is not one of this module's, and if there are more than
/// `MAX_TOLD_FIELDS`, since what is below an interface is written once for each type that implements it.
pub fn project_owned_selections(
    selection_set: &Arc<dyn EngineSelectionSet>,
    registry: &DispatcherRegistry,
    resolver_type: ResolverType,
) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
    let any: &dyn Any = &**selection_set;
    let selections = any.downcast_ref::<EngineSelectionSetImpl>();
    let selections = selections.or_else(|| any.downcast_ref::<ProjectedEngineSelectionSet>().map(|set| set.source()));
    let Some(selections) = selections else {
        return Err(IllegalStateException("Cannot project selections of another engine".into()).into());
    };
    let owner = Owner { schema: selections.schema(), registry, resolver_type, size: Cell::new(0) };
    Ok(Arc::new(owner.project(selections, true)?))
}

/// The resolver that the selections are for.
struct Owner<'a> {
    schema: &'a EngineSchema,
    /// Tells which fields and node types have a resolver of their own.
    registry: &'a DispatcherRegistry,
    /// Whether the resolver is for a field or for a node.
    resolver_type: ResolverType,
    /// How many selections there are so far.
    size: Cell<usize>,
}

impl Owner<'_> {
    fn is_object(&self, type_name: &str) -> bool {
        self.schema.schema().get_object(type_name).is_some()
    }
    /// Whether another resolver is responsible for objects of this type.
    fn is_node(&self, object_type: &str) -> bool {
        self.registry.node_resolver(object_type).is_some()
    }
    /// A node resolver is responsible for the node at the top.
    fn ends_at(&self, object_type: &str, top_level: bool) -> bool {
        self.is_node(object_type) && !(top_level && self.resolver_type == ResolverType::Node)
    }
    /// Whether the field is not the resolver's: an introspection field, the `id` of the node that a
    /// node resolver resolves, or a field with its own resolver.
    fn omits(&self, object_type: &str, field_name: &str, top_level: bool) -> bool {
        field_name.starts_with("__")
            || top_level && self.resolver_type == ResolverType::Node && field_name == "id"
            || self.registry.field_resolver(object_type, field_name).is_some()
    }

    /// The owned part of `set`. Empty if `set` is on an object type that another resolver resolves.
    fn project(&self, set: &EngineSelectionSetImpl, top_level: bool) -> Result<EngineSelectionSetImpl, Throwable> {
        self.size.set(self.size.get() + 1 + set.field_selections().len());
        if self.size.get() > MAX_TOLD_FIELDS {
            let message = format!("More than {MAX_TOLD_FIELDS} fields are needed below a selective resolver");
            return Err(IllegalStateException(message).into());
        }
        let type_name = set.type_condition();
        if !self.is_object(type_name) {
            return self.project_abstract(set, top_level);
        }
        if self.ends_at(type_name, top_level) {
            return Ok(set.with_selections(Vec::new()));
        }
        let mut projected = Vec::new();
        for selection in set.field_selections() {
            projected.extend(self.project_field(set, selection, type_name, top_level)?);
        }
        Ok(set.with_selections(projected))
    }

    /// The owned part of selections on an interface or union: one inline fragment for each object
    /// type that the resolver owns and that has selections.
    fn project_abstract(
        &self,
        set: &EngineSelectionSetImpl,
        top_level: bool,
    ) -> Result<EngineSelectionSetImpl, Throwable> {
        let mut branches = Vec::new();
        for object_type in self.schema.rels().possible_object_types(set.type_condition())?.iter() {
            if self.ends_at(object_type, top_level) {
                continue;
            }
            let concrete = set.narrow_to(object_type)?;
            if concrete.is_empty() && concrete.conditionally_excluded_result_keys().is_empty() {
                continue;
            }
            branches.push(Selection::InlineFragment(Node::new(InlineFragment {
                type_condition: Some(object_type.clone()),
                directives: Default::default(),
                selection_set: self.valid_selections(&self.project(&concrete, top_level)?)?,
            })));
        }
        let projected = set.with_selections(Vec::new());
        if branches.is_empty() {
            Ok(projected)
        } else {
            projected.plus(&branches)
        }
    }

    /// The field with the owned part of what is below it. `None` if the resolver does not own the
    /// field, if its type is an object type with a node resolver, or if nothing below a field of an
    /// abstract type is left.
    fn project_field(
        &self,
        set: &EngineSelectionSetImpl,
        selection: &FieldSelection,
        object_type: &Name,
        top_level: bool,
    ) -> Result<Option<FieldSelection>, Throwable> {
        let field = &selection.field;
        if self.omits(object_type, &field.name, top_level) {
            return Ok(None);
        }
        if field.selection_set.is_empty() {
            return Ok(Some(selection.clone()));
        }
        let output_type = set.ctx().subselection_type(object_type, &field.name)?;
        let is_object = self.is_object(output_type);
        if is_object && self.is_node(output_type) {
            return Ok(None);
        }
        let below = self.project(&set.below(output_type, &field.selection_set)?, false)?;
        if !is_object && below.is_empty() {
            return Ok(None);
        }
        let mut field = field.clone();
        field.make_mut().selection_set = self.valid_selections(&below)?;
        Ok(Some(FieldSelection { field, ..selection.clone() }))
    }

    /// The selections as text. Never empty, because that would not be valid.
    fn valid_selections(&self, set: &EngineSelectionSetImpl) -> Result<Vec<Selection>, Throwable> {
        let fields = set.field_selections();
        if fields.is_empty() {
            Ok(vec![Selection::Field(typename_syntax())])
        } else if self.is_object(set.type_condition()) {
            Ok(fields.iter().map(|selection| Selection::Field(selection.field.clone())).collect())
        } else {
            set.to_selection_set()
        }
    }
}
