//! [`SelectionSet`]: what a selective resolver can ask about the selections on its field or node.
use std::collections::BTreeSet;
use std::marker::PhantomData;
use std::sync::Arc;

use apollo_compiler::schema::ExtendedType;
use cortenql_engine::api::engine_selection_set::EngineSelectionSet;
use cortenql_errors::error::Error;

use crate::api::output_value::usage_error;
use crate::api::reflect::{CompositeField, CompositeOutput, Field, GraphQLType};

/// The most selections that a [`SelectionStructure`] can have. With fragments, a small query can have a tree of
/// selections that doubles at each level.
const MAX_STRUCTURE_SIZE: usize = 10_000;

/// The type and the name of a field.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FieldCoordinate {
    /// The name of the type that has the field.
    pub type_name: String,
    /// The name of the field.
    pub field_name: String,
}

/// What was selected on a value of type `T`. A resolver gets it from `ctx.selections()` if its field or type
/// has `@resolver(isSelective: true)`, and can then leave out what nobody selects.
///
/// For a batch this covers several selections, and then each question is whether it is true for any
/// of them. Without any selections, everything is false.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// #[resolver]
/// async fn film_node(ctx: NodeContext<Film>) -> NodeResult<Film> {
///     let mut film = Film::builder(&ctx).id(ctx.id().clone());
///     if ctx.selections().contains(film::Title)? {
///         film = film.title("A New Hope");
///     }
///     film.build()
/// }
/// # fn main() {}
/// ```
pub struct SelectionSet<T> {
    members: Vec<Arc<dyn EngineSelectionSet>>,
    marker: PhantomData<fn() -> T>,
}
impl<T> Clone for SelectionSet<T> {
    fn clone(&self) -> Self {
        Self::of(self.members.clone())
    }
}
impl<T> Default for SelectionSet<T> {
    fn default() -> Self {
        Self::of(vec![])
    }
}
impl<T> SelectionSet<T> {
    /// The selections of several values together.
    pub(crate) fn of(members: Vec<Arc<dyn EngineSelectionSet>>) -> Self {
        Self { members, marker: PhantomData }
    }
    /// Everything that any of these sets covers.
    pub(crate) fn any(sets: impl IntoIterator<Item = Self>) -> Self {
        Self::of(sets.into_iter().flat_map(|set| set.members).collect())
    }
    /// Fails for the selections of a batch.
    pub(crate) fn single(&self) -> Result<&dyn EngineSelectionSet, Error> {
        match &self.members[..] {
            [member] => Ok(&**member),
            members => Err(usage_error(format!("Expected one selection set, but got {}", members.len()))),
        }
    }
    /// Whether the predicate holds for the selections of any value. False if there are none.
    fn any_member(&self, predicate: impl Fn(&dyn EngineSelectionSet) -> Result<bool, Error>) -> Result<bool, Error> {
        for member in &self.members {
            if predicate(&**member)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
impl<T: CompositeOutput> SelectionSet<T> {
    /// The fields selected directly on the value, also those inside fragments.
    pub fn selected_field_coordinates(&self) -> BTreeSet<FieldCoordinate> {
        let selections = self.members.iter().flat_map(|member| member.selections());
        selections
            .map(|selection| FieldCoordinate { type_name: selection.type_condition, field_name: selection.field_name })
            .collect()
    }
    /// Whether the field is selected, as in `selections.contains(character::Films)`. The field can be
    /// that of `T` or of a type that a fragment on `T` can have.
    pub fn contains<F: Field>(&self, _field: F) -> Result<bool, Error> {
        self.any_member(|member| member.contains_field(F::Parent::NAME, F::NAME))
    }
    /// Whether something is selected that objects of type `U` have.
    pub fn requests_type<U: CompositeOutput>(&self) -> Result<bool, Error> {
        self.any_member(|member| member.requests_type(U::NAME))
    }
    /// What is selected within the field, merged over all its aliases, as in
    /// `selections.selection_set_for(film::Characters)`. The field must have an object, interface or union type.
    pub fn selection_set_for<F: CompositeField>(&self, _field: F) -> Result<SelectionSet<F::Type>, Error> {
        let members = self.members.iter().map(|member| member.selection_set_for_field(F::Parent::NAME, F::NAME));
        members.collect::<Result<_, _>>().map(SelectionSet::of)
    }
    /// Selections that resolve the same fields have an equal structure. It does not include aliases
    /// and arguments.
    ///
    /// Fails for selections that have more than 10,000 fields with selections of their own, counted at each place where
    /// a fragment is spread.
    pub fn structure(&self) -> Result<BTreeSet<SelectionStructure>, Error> {
        self.members.iter().map(|member| structure(&**member, &mut 0)).collect()
    }
}
impl<T> PartialEq for SelectionSet<T> {
    fn eq(&self, other: &Self) -> bool {
        self.members == other.members
    }
}

/// See [`SelectionSet::structure`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SelectionStructure {
    type_name: String,
    requested_types: BTreeSet<String>,
    fields: BTreeSet<FieldStructure>,
}
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct FieldStructure {
    coordinate: FieldCoordinate,
    /// What is selected below the field, if it can have selections.
    below: Option<SelectionStructure>,
}

/// The structure of one selection set: its type, the types it has selections for, and its fields with the
/// structure of their own selections. `size` counts the selections so far.
fn structure(selections: &dyn EngineSelectionSet, size: &mut usize) -> Result<SelectionStructure, Error> {
    *size += 1;
    if *size > MAX_STRUCTURE_SIZE {
        let message = format!("The structure of the selections has more than {MAX_STRUCTURE_SIZE} parts");
        return Err(usage_error(message));
    }
    let type_name = selections.type_name();
    let schema = selections.schema();
    let mut requested_types = BTreeSet::new();
    for (name, type_definition) in &schema.schema().types {
        let is_composite =
            matches!(type_definition, ExtendedType::Object(_) | ExtendedType::Interface(_) | ExtendedType::Union(_));
        if is_composite && schema.rels().is_spreadable(type_name, name)? && selections.requests_type(name)? {
            requested_types.insert(name.to_string());
        }
    }
    let traversable = selections.traversable_selections();
    // What is below a field is that of all its aliases, so each field is looked at once. Otherwise the work would be
    // multiplied by the number of aliases at each level.
    let selected = selections.selections();
    let selected: BTreeSet<_> = selected.into_iter().map(|it| (it.type_condition, it.field_name)).collect();
    let mut fields = BTreeSet::new();
    for (type_name, field_name) in selected {
        let is_traversable =
            traversable.iter().any(|it| (&it.type_condition, &it.field_name) == (&type_name, &field_name));
        let below = if is_traversable {
            Some(structure(&*selections.selection_set_for_field(&type_name, &field_name)?, size)?)
        } else {
            None
        };
        fields.insert(FieldStructure { coordinate: FieldCoordinate { type_name, field_name }, below });
    }
    Ok(SelectionStructure { type_name: type_name.to_owned(), requested_types, fields })
}
