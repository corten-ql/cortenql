//! The selection set that is made from text.
//!
//! `EngineSelectionSetImpl` holds the selections of one level as a flat list of fields. Fragments
//! are resolved when it is created, each field keeps the type condition it was selected under and
//! the `@skip` and `@include` conditions that apply to it, and fields that are certainly dropped
//! are only remembered by their result key. The selections below a field stay as syntax until
//! they are asked for. `Context` holds what all levels share: variables, fragments and the schema.
//! `ProjectedEngineSelectionSet` reuses the helpers of this file.
use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use apollo_compiler::ast::{
    Argument, DirectiveList, Field, FieldDefinition, FragmentDefinition, InlineFragment, Selection, Type,
};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};
use cortenql_graphql::type_relations::GraphQLTypeRelation;
use cortenql_graphql::values_resolver::argument_values;

use super::extensions::{to_document, typename_syntax};
use super::field_selection_directives::FieldSelectionDirectives;
use super::projected_engine_selection_set::ProjectedEngineSelectionSet;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelection, EngineSelectionSet, FieldDirectives};
use crate::api::fragment::Fragment;
use crate::api::JsonMap;
use crate::runtime::constraints::{Constraints, Ctx};

/// What all selections within one request or required selection set share.
pub(crate) struct Context {
    /// The values of the variables that are known. Conditions on other variables stay undecided.
    pub(crate) variables: Arc<JsonMap>,
    /// The fragments that the selections can spread. Empty for selections of a plan, which has its
    /// own.
    pub(crate) fragments: FragmentDefinitions,
    /// The schema that the selections are on.
    pub(crate) schema: EngineSchema,
    /// The arguments that were asked for, by the address of the field, which is kept, and the type that it is on.
    arguments: Mutex<HashMap<(usize, Name), (Node<Field>, Arc<JsonMap>)>>,
}
impl Context {
    fn new(variables: Arc<JsonMap>, fragments: FragmentDefinitions, schema: EngineSchema) -> Arc<Self> {
        Arc::new(Self { variables, fragments, schema, arguments: Mutex::default() })
    }
    /// For solving constraints with the variables only, whatever the type.
    pub(crate) fn constraints_ctx(&self) -> Ctx<'_> {
        Ctx { variables: Some(&self.variables), parent_types: None }
    }
    /// For solving constraints with the variables, for a parent that has one of the object types of
    /// `type_name`. Fails if the object types of `type_name` cannot be determined.
    pub(crate) fn constraints_ctx_for(&self, type_name: &str) -> Result<Ctx<'_>, Throwable> {
        let parent_types = self.schema.rels().possible_object_types(type_name)?;
        Ok(Ctx { variables: Some(&self.variables), parent_types: Some(parent_types) })
    }
    /// The definition of this fragment. Fails if there is none.
    fn fragment(&self, name: &Name) -> Result<&Node<FragmentDefinition>, Throwable> {
        self.fragments.get(name).ok_or_else(|| illegal(format!("Missing fragment definition: {name}")))
    }
    /// The name as it is in the schema, if it is an object, interface or union. Fails otherwise.
    pub(crate) fn composite_type(&self, name: &str) -> Result<&Name, Throwable> {
        let Some((name, definition)) = self.schema.schema().types.get_key_value(name) else {
            return Err(illegal(format!("type {name} is not defined")));
        };
        if !is_composite(definition) {
            return Err(illegal(format!("Type {name} is not a composite type")));
        }
        Ok(name)
    }
    /// The definition of a field of a type. Includes the introspection fields. `None` if the type
    /// or the field does not exist.
    pub(crate) fn field_definition(&self, type_name: &str, field: &str) -> Option<&Node<FieldDefinition>> {
        self.schema.schema().type_field(type_name, field).ok().map(|component| &component.node)
    }
    /// The type that the selections below a field are on. Fails if the field does not exist or its
    /// type cannot have selections.
    pub(crate) fn subselection_type(&self, type_name: &str, field: &str) -> Result<&Name, Throwable> {
        let Some(definition) = self.field_definition(type_name, field) else {
            return Err(illegal(format!("Field {type_name}.{field} is not defined")));
        };
        self.composite_output(&definition.ty)
            .ok_or_else(|| illegal(format!("Field {type_name}.{field} does not support subselections")))
    }
    /// All variables together. Fails if one is already defined.
    pub(crate) fn add_variables(&self, variables: &JsonMap) -> Result<JsonMap, Throwable> {
        if let Some(name) = self.variables.keys().find(|name| variables.contains_key(*name)) {
            return Err(illegal(format!("cannot rebind variable with key {name}")));
        }
        let mut all = (*self.variables).clone();
        all.extend(variables.clone());
        Ok(all)
    }
    /// The query type, for a field that gives a node of this type. Fails for types that are no nodes.
    pub(crate) fn query_type_for_node(&self, type_name: &Name) -> Result<Name, Throwable> {
        let schema = self.schema.schema();
        let interfaces = match &schema.types[type_name] {
            ExtendedType::Object(definition) => Some(&definition.implements_interfaces),
            ExtendedType::Interface(definition) => Some(&definition.implements_interfaces),
            _ => None,
        };
        let implements_node = interfaces.is_some_and(|names| names.iter().any(|interface| interface.name == "Node"));
        if *type_name != "Node" && !implements_node {
            return Err(illegal(format!(
                "Cannot call toNodelikeSelectionSet for a type that does not implement Node: {type_name}"
            )));
        }
        let query = schema.schema_definition.query.as_ref().map(|query| query.name.clone());
        query.ok_or_else(|| illegal("The schema has no query type".into()))
    }
    /// The innermost type, if it can have selections.
    pub(crate) fn composite_output<'a>(&self, ty: &'a Type) -> Option<&'a Name> {
        let name = ty.inner_named_type();
        self.schema.schema().types.get(name).is_some_and(is_composite).then_some(name)
    }
}

/// Whether the type can have selections: an object, interface or union.
pub(crate) fn is_composite(definition: &ExtendedType) -> bool {
    matches!(definition, ExtendedType::Object(_) | ExtendedType::Interface(_) | ExtendedType::Union(_))
}

/// An `IllegalArgumentException` with this message.
pub(crate) fn illegal(message: String) -> Throwable {
    IllegalArgumentException(message).into()
}

/// A field with the type condition it was selected under.
#[derive(Clone)]
pub(crate) struct FieldSelection {
    /// The field as it was written, with the selections below it.
    pub(crate) field: Node<Field>,
    /// The type of the fragment, or of the selection set, that the field is directly in.
    pub(crate) type_condition: Name,
    /// The conditions of the field and of all fragments around it: their `@skip` and `@include` and
    /// the object types of their type conditions.
    pub(crate) constraints: Constraints,
}
impl FieldSelection {
    /// The names that identify this selection to resolvers.
    pub(crate) fn to_engine_selection(&self) -> EngineSelection {
        EngineSelection {
            type_condition: self.type_condition.to_string(),
            field_name: self.field.name.to_string(),
            selection_name: self.field.response_name().to_string(),
        }
    }
}
/// As in graphql-java, a field only equals itself. The same text elsewhere is a different field.
impl PartialEq for FieldSelection {
    fn eq(&self, other: &Self) -> bool {
        self.field.ptr_eq(&other.field)
            && self.type_condition == other.type_condition
            && self.constraints == other.constraints
    }
}

/// Selections that are dropped by `@skip` or `@include`, with the types they were dropped for.
type Excluded = IndexMap<Name, IndexSet<Name>>;

/// The selections as a flat list of fields with type conditions, where `@skip` and `@include` are
/// applied as soon as their variables are known. Selections below a field are only looked at when
/// they are asked for. Cheap to clone.
#[derive(Clone)]
pub struct EngineSelectionSetImpl(Arc<Inner>);

/// The state of an `EngineSelectionSetImpl`.
#[derive(Clone)]
struct Inner {
    /// The type that the selections are on.
    type_name: Name,
    /// Includes fields within fragments, but not the selections below fields.
    selections: Vec<FieldSelection>,
    /// The types for [`EngineSelectionSet::requests_type`].
    requested_types: IndexSet<Name>,
    /// Rules out selections that cannot be reached.
    constraints: Constraints,
    /// One selection can be dropped for several types. They tell whether the selection was dropped
    /// for the type that the selections are later narrowed to.
    excluded: Excluded,
    /// Shared with the selection sets that are made from this one.
    ctx: Arc<Context>,
    positions: Positions,
}

/// Where the selections with a result key are, in order. Made when first asked for, because the objects of a list ask
/// for each key again. A copy starts empty, because its selections can change.
#[derive(Default)]
struct Positions(OnceLock<HashMap<Name, Vec<usize>>>);
impl Clone for Positions {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl EngineSelectionSetImpl {
    /// The selections on the type they were parsed for, with these values for variables.
    ///
    /// Fails if the type has no selections, or if a fragment is missing or cyclic.
    pub fn create(selections: ParsedSelections, variables: JsonMap, schema: EngineSchema) -> Result<Self, Throwable> {
        let ParsedSelections { type_name, selections, fragments } = selections;
        let ctx = Context::new(Arc::new(variables), fragments, schema);
        let Ok(type_name) = ctx.composite_type(&type_name).cloned() else {
            let found = ctx.schema.schema().types.get(type_name.as_str()).map_or("null", |_| type_name.as_str());
            return Err(illegal(format!(
                "Expected {type_name} to map to a GraphQLCompositeType, but instead found {found}"
            )));
        };
        Self::of_lists(type_name, &[&selections], ctx)
    }

    /// The merged selections of some fields that have the same type.
    fn of_lists(type_name: Name, lists: &[&[Selection]], ctx: Arc<Context>) -> Result<Self, Throwable> {
        let mut inner = Inner {
            constraints: Constraints::Unconstrained.narrow_to_impls(&type_name, &ctx.schema)?,
            type_name,
            selections: Vec::new(),
            requested_types: IndexSet::default(),
            excluded: Excluded::default(),
            ctx,
            positions: Positions::default(),
        };
        for list in lists {
            inner.add(list)?;
        }
        Ok(Self(Arc::new(inner)))
    }

    /// With these selections added. They must be valid for the type of this selection set.
    pub fn plus(&self, selections: &[Selection]) -> Result<Self, Throwable> {
        let mut inner = (*self.0).clone();
        inner.add(selections)?;
        Ok(Self(Arc::new(inner)))
    }

    /// The type that the selections are on.
    pub(crate) fn type_condition(&self) -> &Name {
        &self.0.type_name
    }
    /// The fields of this level in the order they were selected, including those within fragments.
    pub(crate) fn field_selections(&self) -> &[FieldSelection] {
        &self.0.selections
    }
    /// The variables, fragments and schema of these selections.
    pub(crate) fn ctx(&self) -> &Arc<Context> {
        &self.0.ctx
    }

    /// With values for more variables. Fields that these values rule out are removed and their
    /// result keys recorded as conditionally excluded. Fails if a variable already has a value.
    pub(crate) fn with_variables(&self, variables: &JsonMap) -> Result<Self, Throwable> {
        let Inner { ctx, selections, .. } = &*self.0;
        let all = Arc::new(ctx.add_variables(variables)?);
        let ctx = Context::new(all, ctx.fragments.clone(), ctx.schema.clone());

        let mut excluded = self.0.excluded.clone();
        let mut kept = Vec::new();
        for selection in selections {
            if selection.constraints.solve(ctx.constraints_ctx()).is_drop() {
                let types = excluded.entry(selection.field.response_name().clone()).or_default();
                types.insert(selection.type_condition.clone());
            } else {
                kept.push(selection.clone());
            }
        }
        Ok(Self(Arc::new(Inner { selections: kept, excluded, ctx, ..(*self.0).clone() })))
    }

    /// Whether some object can have both types.
    fn is_spreadable(&self, a: &str, b: &str) -> Result<bool, Throwable> {
        self.0.ctx.schema.rels().is_spreadable(a, b)
    }

    /// Whether the field is selected for every value of this type.
    fn is_selectable_on(&self, selection: &FieldSelection, type_name: &str) -> Result<bool, Throwable> {
        let relation = self.0.ctx.schema.rels().relation_unwrapped(&selection.type_condition, type_name)?;
        Ok(matches!(relation, GraphQLTypeRelation::Same | GraphQLTypeRelation::WiderThan)
            && !selection.constraints.solve(self.0.ctx.constraints_ctx_for(type_name)?).is_drop())
    }

    /// Whether the field is selected for some value of this type.
    fn is_spreadable_to(&self, selection: &FieldSelection, type_name: &str) -> Result<bool, Throwable> {
        Ok(self.is_spreadable(&selection.type_condition, type_name)?
            && !selection.constraints.solve(self.0.ctx.constraints_ctx_for(type_name)?).is_drop())
    }

    /// The selections with this alias or name, whatever type they are on.
    pub(super) fn with_result_key(&self, key: &str) -> impl Iterator<Item = &FieldSelection> {
        let selections = &self.0.selections;
        let positions = self.0.positions.0.get_or_init(|| {
            let mut positions = HashMap::<_, Vec<_>>::new();
            for (position, selection) in selections.iter().enumerate() {
                positions.entry(selection.field.response_name().clone()).or_default().push(position);
            }
            positions
        });
        positions.get(key).into_iter().flatten().map(|position| &selections[*position])
    }

    /// The selections of the field with this name, whatever type they are on.
    fn of_field<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a FieldSelection> {
        self.0.selections.iter().filter(move |selection| selection.field.name == name)
    }

    /// The first of these selections that is selected for every value of this type.
    fn first_on<'a>(
        &self,
        type_name: &str,
        selections: impl Iterator<Item = &'a FieldSelection>,
    ) -> Result<Option<&'a FieldSelection>, Throwable> {
        let type_name = self.0.ctx.composite_type(type_name)?;
        for selection in selections {
            if self.is_selectable_on(selection, type_name)? {
                return Ok(Some(selection));
            }
        }
        Ok(None)
    }

    /// The first field with this alias or name that is selected for every value of this type.
    fn find_by_result_key(&self, type_name: &str, key: &str) -> Result<Option<&FieldSelection>, Throwable> {
        self.first_on(type_name, self.with_result_key(key))
    }

    /// What is below those of these selections that are selected on `type_name`, as one selection set
    /// on `subselection_type`. Fails if `type_name` cannot be spread on the type of this set.
    fn subselections<'a>(
        &self,
        type_name: &str,
        subselection_type: &Name,
        selections: impl Iterator<Item = &'a FieldSelection>,
    ) -> Result<Self, Throwable> {
        if !self.is_spreadable(&self.0.type_name, type_name)? {
            return Err(self.not_spreadable(type_name));
        }
        let mut lists: Vec<&[Selection]> = Vec::new();
        for selection in selections {
            if self.is_selectable_on(selection, type_name)? {
                lists.push(&selection.field.selection_set);
            }
        }
        // A field without selections is a mistake that validation reports.
        lists.retain(|list| !list.is_empty());
        Self::of_lists(subselection_type.clone(), &lists, self.0.ctx.clone())
    }

    /// The selections that apply to this type, which must be possible for this selection set.
    ///
    /// Requested types and excluded keys that cannot apply to the type are dropped as well.
    pub(crate) fn narrow_to(&self, type_name: &str) -> Result<Self, Throwable> {
        let ctx = &self.0.ctx;
        let target = ctx.composite_type(type_name)?;
        if *target == self.0.type_name {
            return Ok(self.clone());
        }
        if !self.is_spreadable(&self.0.type_name, target)? {
            return Err(self.not_spreadable(type_name));
        }
        let mut narrowed = Inner {
            type_name: target.clone(),
            selections: Vec::new(),
            requested_types: IndexSet::default(),
            constraints: self.0.constraints.narrow_to_impls(target, &ctx.schema)?,
            excluded: Excluded::default(),
            ctx: ctx.clone(),
            positions: Positions::default(),
        };
        for selection in &self.0.selections {
            if self.is_spreadable_to(selection, target)? {
                narrowed.selections.push(selection.clone());
            }
        }
        for requested in &self.0.requested_types {
            if self.is_spreadable(requested, target)? {
                narrowed.requested_types.insert(requested.clone());
            }
        }
        for (key, types) in &self.0.excluded {
            if types.iter().any(|excluded| self.is_spreadable(excluded, target).unwrap_or(false)) {
                narrowed.excluded.insert(key.clone(), types.clone());
            }
        }
        Ok(Self(Arc::new(narrowed)))
    }

    /// With only these fields. The requested types become the type of this set and the type
    /// conditions of the fields.
    pub(crate) fn with_selections(&self, selections: Vec<FieldSelection>) -> Self {
        let mut requested_types = IndexSet::from_iter([self.0.type_name.clone()]);
        requested_types.extend(selections.iter().map(|selection| selection.type_condition.clone()));
        Self(Arc::new(Inner { selections, requested_types, ..(*self.0).clone() }))
    }

    /// The selections below one field, whose type is `type_name`.
    pub(crate) fn below(&self, type_name: &Name, selections: &[Selection]) -> Result<Self, Throwable> {
        Self::of_lists(type_name.clone(), &[selections], self.0.ctx.clone())
    }

    /// The error for a type that no object of this selection set can have.
    fn not_spreadable(&self, type_name: &str) -> Throwable {
        illegal(format!("Selections of type {type_name} are not spreadable in type {}", self.0.type_name))
    }

    /// The selections as syntax. `keeps_empty` says whether a field stays, with `__typename`, if nothing is left of
    /// the selections below it.
    fn to_ast(&self, keeps_empty: bool) -> Result<Vec<Selection>, Throwable> {
        let mut by_type: IndexMap<&Name, Vec<Selection>> = IndexMap::default();
        for selection in &self.0.selections {
            let fields = by_type.entry(&selection.type_condition).or_default();
            fields.push(Selection::Field(selection.field.clone()));
        }
        let fragments: Vec<_> =
            by_type.into_iter().map(|(type_name, fields)| inline_fragment(type_name, fields)).collect();
        let selections = self.inline_all(&fragments, &self.0.constraints, keeps_empty)?;
        Ok(selections.unwrap_or_else(|| if keeps_empty { vec![typename()] } else { Vec::new() }))
    }

    /// The selection without fragment spreads, or `None` if nothing is left of it. See `to_ast` for `keeps_empty`.
    fn inline(
        &self,
        selection: &Selection,
        constraints: &Constraints,
        keeps_empty: bool,
    ) -> Result<Option<Selection>, Throwable> {
        // Types were taken into account when the selections were added. They would be wrong here,
        // because the constraints are about the type of this selection set and not about nested types.
        let constraints = constraints.with_directives(selection.directives())?.clear_types();
        if constraints.solve(self.0.ctx.constraints_ctx()).is_drop() {
            return Ok(None);
        }
        Ok(match selection {
            Selection::Field(field) if field.selection_set.is_empty() => Some(selection.clone()),
            Selection::Field(field) => {
                let below = self.inline_all(&field.selection_set, &constraints, keeps_empty)?;
                below.or_else(|| keeps_empty.then(|| vec![typename()])).map(|selections| {
                    let mut field = field.clone();
                    field.make_mut().selection_set = selections;
                    Selection::Field(field)
                })
            }
            Selection::InlineFragment(fragment) => {
                self.inline_all(&fragment.selection_set, &constraints, keeps_empty)?.map(|selections| {
                    let mut fragment = fragment.clone();
                    fragment.make_mut().selection_set = selections;
                    Selection::InlineFragment(fragment)
                })
            }
            Selection::FragmentSpread(spread) => {
                let fragment = self.0.ctx.fragment(&spread.fragment_name)?;
                let selections = self.inline_all(&fragment.selection_set, &constraints, keeps_empty)?;
                selections.map(|selections| inline_fragment(&fragment.type_condition, selections))
            }
        })
    }

    /// These selections without fragment spreads, or `None` if nothing is left of them.
    fn inline_all(
        &self,
        selections: &[Selection],
        constraints: &Constraints,
        keeps_empty: bool,
    ) -> Result<Option<Vec<Selection>>, Throwable> {
        let mut inlined = Vec::with_capacity(selections.len());
        for selection in selections {
            inlined.extend(self.inline(selection, constraints, keeps_empty)?);
        }
        Ok(Some(inlined).filter(|inlined| !inlined.is_empty()))
    }
}

/// `__typename`
fn typename() -> Selection {
    Selection::Field(typename_syntax())
}
/// `... on type_condition { selection_set }`
fn inline_fragment(type_condition: &Name, selection_set: Vec<Selection>) -> Selection {
    let type_condition = Some(type_condition.clone());
    Selection::InlineFragment(Node::new(InlineFragment {
        type_condition,
        directives: Default::default(),
        selection_set,
    }))
}

impl Inner {
    /// Adds selections on the type of this selection set.
    fn add(&mut self, selections: &[Selection]) -> Result<(), Throwable> {
        let ctx = self.ctx.clone();
        let (type_name, constraints) = (self.type_name.clone(), self.constraints.clone());
        self.collect(&ctx, &type_name, selections, &constraints, &mut Vec::new())
    }

    /// Adds the fields in `selections`, which are on `type_name` and under `constraints`, going into
    /// fragments. `spreads` are the fragments that these selections are within.
    ///
    /// A selection that the known variables rule out is not added. The result keys in it are
    /// recorded as excluded instead. Fails for a missing fragment or a fragment that spreads itself.
    fn collect<'a>(
        &mut self,
        ctx: &'a Context,
        type_name: &Name,
        selections: &'a [Selection],
        constraints: &Constraints,
        spreads: &mut Vec<&'a Name>,
    ) -> Result<(), Throwable> {
        self.requested_types.insert(type_name.clone());
        for selection in selections {
            let with_directives = constraints.with_directives(selection.directives())?;
            if with_directives.clear_types().solve(ctx.constraints_ctx()).is_drop() {
                let types = applicable_types(ctx, type_name, constraints)?;
                collect_dropped(ctx, types, selection, &mut self.excluded, spreads)?;
                continue;
            }
            match selection {
                Selection::Field(field) => {
                    if !with_directives.solve(ctx.constraints_ctx()).is_drop() {
                        let (field, type_condition) = (field.clone(), type_name.clone());
                        self.selections.push(FieldSelection { field, type_condition, constraints: with_directives });
                    }
                }
                Selection::InlineFragment(fragment) => {
                    let condition =
                        fragment.type_condition.as_ref().map(|name| ctx.composite_type(name)).transpose()?;
                    // Without a condition, upstream narrows to the type of the whole selection set.
                    let narrowed =
                        with_directives.narrow_to_impls(condition.unwrap_or(&self.type_name), &ctx.schema)?;
                    if !narrowed.solve(ctx.constraints_ctx()).is_drop() {
                        let type_name = condition.unwrap_or(type_name);
                        self.collect(ctx, type_name, &fragment.selection_set, &narrowed, spreads)?;
                    }
                }
                Selection::FragmentSpread(spread) => {
                    let name = &spread.fragment_name;
                    let fragment = ctx.fragment(name)?;
                    let condition = ctx.composite_type(&fragment.type_condition)?;
                    let narrowed = with_directives.narrow_to_impls(condition, &ctx.schema)?;
                    if narrowed.solve(ctx.constraints_ctx()).is_drop() {
                        continue;
                    }
                    if spreads.contains(&name) {
                        return Err(illegal("Cyclic fragment spreads detected".into()));
                    }
                    spreads.push(name);
                    self.collect(ctx, condition, &fragment.selection_set, &narrowed, spreads)?;
                    spreads.pop();
                }
            }
        }
        Ok(())
    }
}

/// The object types for which the constraints can be met.
fn applicable_types(ctx: &Context, type_name: &str, constraints: &Constraints) -> Result<IndexSet<Name>, Throwable> {
    let mut types = IndexSet::default();
    for object_type in ctx.schema.rels().possible_object_types(type_name)?.iter() {
        if !constraints.solve(ctx.constraints_ctx_for(object_type)?).is_drop() {
            types.insert(object_type.clone());
        }
    }
    Ok(types)
}

/// Records the fields within a dropped selection. A missing fragment is fine here.
fn collect_dropped<'a>(
    ctx: &'a Context,
    types: IndexSet<Name>,
    selection: &'a Selection,
    excluded: &mut Excluded,
    spreads: &mut Vec<&'a Name>,
) -> Result<(), Throwable> {
    let (condition, selections, spread) = match selection {
        Selection::Field(field) => {
            excluded.entry(field.response_name().clone()).or_default().extend(types);
            return Ok(());
        }
        Selection::InlineFragment(fragment) => (fragment.type_condition.as_ref(), &fragment.selection_set, None),
        Selection::FragmentSpread(spread) => {
            // Upstream never ends for a dropped spread of a cyclic fragment.
            let name = &spread.fragment_name;
            let Some(fragment) = ctx.fragments.get(name).filter(|_| !spreads.contains(&name)) else {
                return Ok(());
            };
            (Some(&fragment.type_condition), &fragment.selection_set, Some(name))
        }
    };
    let types = match condition {
        None => types,
        Some(condition) => {
            let possible = ctx.schema.rels().possible_object_types(ctx.composite_type(condition)?)?;
            types.into_iter().filter(|object_type| possible.contains(object_type)).collect()
        }
    };
    spreads.extend(spread);
    for selection in selections {
        collect_dropped(ctx, types.clone(), selection, excluded, spreads)?;
    }
    if spread.is_some() {
        spreads.pop();
    }
    Ok(())
}

/// Equal if they have the same type, fields, requested types, constraints and context. The
/// excluded keys are not compared.
impl PartialEq for EngineSelectionSetImpl {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (&*self.0, &*other.0);
        Arc::ptr_eq(&self.0, &other.0)
            || a.type_name == b.type_name
                && a.selections == b.selections
                && a.requested_types == b.requested_types
                && a.constraints == b.constraints
                && a.ctx == b.ctx
    }
}
/// Equal if the schema and the variables are equal and the fragments are the same nodes.
impl PartialEq for Context {
    fn eq(&self, other: &Self) -> bool {
        let same_fragments = || {
            self.fragments.len() == other.fragments.len()
                && self.fragments.iter().all(|a| other.fragments.get(&a.name).is_some_and(|b| a.ptr_eq(b)))
        };
        std::ptr::eq(self, other)
            || self.schema == other.schema && self.variables == other.variables && same_fragments()
    }
}

impl EngineSelectionSet for EngineSelectionSetImpl {
    fn type_name(&self) -> &str {
        &self.0.type_name
    }

    fn schema(&self) -> &EngineSchema {
        &self.0.ctx.schema
    }

    fn selections(&self) -> Vec<EngineSelection> {
        self.0.selections.iter().map(FieldSelection::to_engine_selection).collect()
    }

    fn conditionally_excluded_result_keys(&self) -> IndexSet<String> {
        self.0.excluded.keys().map(|key| key.to_string()).collect()
    }

    fn traversable_selections(&self) -> Vec<EngineSelection> {
        let ctx = &self.0.ctx;
        let traversable = self.0.selections.iter().filter(|selection| {
            // Selections can widen the type and then narrow it to a different one.
            let is_reachable = self.is_spreadable_to(selection, &self.0.type_name).unwrap_or(false);
            let definition = ctx.field_definition(&selection.type_condition, &selection.field.name);
            is_reachable && definition.is_some_and(|definition| ctx.composite_output(&definition.ty).is_some())
        });
        traversable.map(FieldSelection::to_engine_selection).collect()
    }

    fn to_selection_set(&self) -> Result<Vec<Selection>, Throwable> {
        self.to_ast(false)
    }
    fn to_executable_selection_set(&self) -> Result<Vec<Selection>, Throwable> {
        self.to_ast(true)
    }

    fn add_variables(&self, variables: &JsonMap) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        Ok(Arc::new(self.with_variables(variables)?))
    }

    fn to_fragment(&self) -> Result<Fragment, Throwable> {
        Ok(Fragment::new(to_document(self)?, (*self.0.ctx.variables).clone()))
    }

    fn to_nodelike_selection_set(
        &self,
        node_field_name: &str,
        arguments: &[Node<Argument>],
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        let query = self.0.ctx.query_type_for_node(&self.0.type_name)?;
        let selection_set = self.to_selection_set()?;
        let mut selections = Vec::new();
        if !selection_set.is_empty() {
            let field = Field {
                alias: None,
                name: Name::new(node_field_name).map_err(Throwable::from_error)?,
                arguments: arguments.to_vec(),
                directives: Default::default(),
                selection_set,
            };
            let constraints = Constraints::Unconstrained;
            selections.push(FieldSelection { field: Node::new(field), type_condition: query.clone(), constraints });
        }
        Ok(Arc::new(Self(Arc::new(Inner {
            type_name: query,
            selections,
            constraints: Constraints::Unconstrained,
            ..(*self.0).clone()
        }))))
    }

    fn print_as_field_set(&self) -> Result<String, Throwable> {
        let selections = self.to_selection_set()?;
        let printed = selections.iter().map(|selection| selection.serialize().no_indent().to_string());
        Ok(printed.collect::<Vec<_>>().join("\n"))
    }

    fn contains_field(&self, type_name: &str, field: &str) -> Result<bool, Throwable> {
        Ok(self.first_on(type_name, self.of_field(field))?.is_some())
    }

    fn contains_selection(&self, type_name: &str, selection_name: &str) -> Result<bool, Throwable> {
        Ok(self.find_by_result_key(type_name, selection_name)?.is_some())
    }

    fn resolve_selection(&self, type_name: &str, selection_name: &str) -> Result<EngineSelection, Throwable> {
        match self.find_by_result_key(type_name, selection_name)? {
            Some(selection) => Ok(selection.to_engine_selection()),
            None => Err(no_selection(selection_name)),
        }
    }

    fn requests_type(&self, type_name: &str) -> Result<bool, Throwable> {
        let type_name = self.0.ctx.composite_type(type_name)?;
        for requested in &self.0.requested_types {
            let relation = self.0.ctx.schema.rels().relation_unwrapped(requested, type_name)?;
            if matches!(relation, GraphQLTypeRelation::Same | GraphQLTypeRelation::NarrowerThan) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn selection_set_for_field(&self, type_name: &str, field: &str) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        let subselection_type = self.0.ctx.subselection_type(type_name, field)?;
        Ok(Arc::new(self.subselections(type_name, subselection_type, self.of_field(field))?))
    }

    fn selection_set_for_selection(
        &self,
        type_name: &str,
        selection_name: &str,
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        let field = self.resolve_selection(type_name, selection_name)?.field_name;
        let subselection_type = self.0.ctx.subselection_type(type_name, &field)?;
        Ok(Arc::new(self.subselections(type_name, subselection_type, self.with_result_key(selection_name))?))
    }

    fn selection_set_for_type(&self, type_name: &str) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        let ctx = &self.0.ctx;
        if *ctx.composite_type(type_name)? == self.0.type_name {
            return Ok(Arc::new(self.clone()));
        }
        let is_object = ctx.schema.schema().get_object(type_name).is_some();
        let narrowed = self.narrow_to(type_name)?;
        Ok(if is_object { Arc::new(ProjectedEngineSelectionSet::new(narrowed)) } else { Arc::new(narrowed) })
    }

    fn is_empty(&self) -> bool {
        self.0.selections.is_empty()
    }

    fn is_transitively_empty(&self) -> Result<bool, Throwable> {
        let ctx = &self.0.ctx;
        let mut seen = IndexSet::default();
        for FieldSelection { field, type_condition, .. } in &self.0.selections {
            if !seen.insert(&field.name) {
                continue;
            }
            let is_union = ctx.schema.schema().get_union(type_condition).is_some();
            let definition = ctx.field_definition(type_condition, &field.name);
            let is_leaf = definition.is_none_or(|definition| ctx.composite_output(&definition.ty).is_none());
            if is_union
                || is_leaf
                || !self.selection_set_for_field(type_condition, &field.name)?.is_transitively_empty()?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn arguments_of_selection(&self, type_name: &str, selection_name: &str) -> Result<Option<Arc<JsonMap>>, Throwable> {
        let Some(selection) = self.find_by_result_key(type_name, selection_name)? else { return Ok(None) };
        let ctx = &self.0.ctx;
        let field = &selection.field;
        // The definition on the requested type, because its defaults can differ from the interface's.
        let definition = ctx.field_definition(type_name, &field.name);
        let definition =
            definition.ok_or_else(|| illegal(format!("Field {type_name}.{} is not defined", field.name)))?;
        if definition.arguments.is_empty() {
            return Ok(Some(Arc::default()));
        }
        // The objects of a list ask for the same ones, and they can be large.
        let key = (std::ptr::from_ref::<Field>(field).addr(), ctx.composite_type(type_name)?.clone());
        let mut known = ctx.arguments.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, arguments)) = known.get(&key) {
            return Ok(Some(arguments.clone()));
        }
        let arguments = argument_values(ctx.schema.schema(), &definition.arguments, &field.arguments, &ctx.variables)?;
        let arguments = Arc::new(arguments);
        known.insert(key, (field.clone(), arguments.clone()));
        Ok(Some(arguments))
    }

    fn field_directives_of_selection(
        &self,
        type_name: &str,
        selection_name: &str,
    ) -> Result<Option<Arc<dyn FieldDirectives>>, Throwable> {
        let selection = self.find_by_result_key(type_name, selection_name)?;
        Ok(selection.map(|selection| FieldSelectionDirectives::of(&selection.field, &self.0.ctx)))
    }

    fn is_equal(&self, other: &dyn EngineSelectionSet) -> bool {
        let other: &dyn Any = other;
        match other.downcast_ref::<ProjectedEngineSelectionSet>() {
            Some(projected) => *self == *projected.source(),
            None => other.downcast_ref::<Self>().is_some_and(|other| self == other),
        }
    }
}

/// The error for a result key that is not selected.
pub(crate) fn no_selection(selection_name: &str) -> Throwable {
    illegal(format!("No selection found for selectionName `{selection_name}`"))
}

/// Gives the directives of any kind of selection.
pub(crate) trait SelectionDirectives {
    /// The directives on the field, spread or inline fragment.
    fn directives(&self) -> &DirectiveList;
}
impl SelectionDirectives for Selection {
    fn directives(&self) -> &DirectiveList {
        match self {
            Selection::Field(field) => &field.directives,
            Selection::FragmentSpread(spread) => &spread.directives,
            Selection::InlineFragment(fragment) => &fragment.directives,
        }
    }
}
