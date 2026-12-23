//! Finds the fields to execute on an object (section 6.3.2 of the GraphQL specification).
//!
//! The selections of a plan have constraints (`runtime::constraints`): `@skip`, `@include` and type
//! conditions. Collecting solves them for one object type and one set of variables, follows fragments, and
//! groups the remaining fields by response key in a `Collected`. It also notes the `@defer` that each field is
//! in, for `runtime::incremental`.
//!
//! `CollectFields` works on the selections of a plan and `CollectSubfields` on those below a field. Fetching
//! and completing an object both ask for its fields, and so does every item of a list, so the engine uses the
//! cached implementations. `field_helpers::collect_fields` is the entry point for the current object.
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, OnceLock};

use apollo_compiler::ast::{Directive, Value};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use cortenql_graphql::masked_set::MaskedSet;
use serde_json::Value as JsonValue;

use crate::api::engine_schema::EngineSchema;
use crate::api::JsonMap;
use crate::runtime::constraints::{Constraints, Ctx, Resolution};
use crate::runtime::execution::plain_fields::Shape;
use crate::runtime::incremental::defer::{Defer, DeferUsage, DeferUsageSet};
use crate::runtime::query_plan::{
    Field, FieldChildPlan, FragmentDefinition, Fragments, Selection, SelectionSet, SelectionVariableReference,
    VariableUse,
};

/// A selected field and the `@defer` it is in.
#[derive(Clone)]
pub struct FieldDetails {
    /// The field of the plan, without constraints and with only the child plans that apply to the object type.
    pub field: Arc<Field>,
    /// The innermost enabled `@defer` around this occurrence. `None` if there is none, or if incremental
    /// delivery is off.
    pub defer_usage: Option<Arc<DeferUsage>>,
}
/// Whether both come from the same place in the document and are in the same `@defer`.
impl PartialEq for FieldDetails {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (&self.field, &other.field);
        let same_set = match (&a.selection_set, &b.selection_set) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        a.field.ptr_eq(&b.field) && same_set && a.child_plans == b.child_plans && self.defer_usage == other.defer_usage
    }
}

/// The fields by response key, in the order of the query.
pub type CollectedFields = IndexMap<Name, Arc<CollectedField>>;

/// All selections of one response key on one object type.
///
/// Aligned so that the counter of an `Arc` around it is not on the same cache line. All requests share this, and each
/// change of the counter would make the other threads load the data again.
#[repr(align(64))]
pub struct CollectedField {
    /// Not merged, and never empty.
    occurrences: Vec<FieldDetails>,
    /// Needed to merge the selections of the occurrences.
    schema: EngineSchema,
    /// The merged selections of all occurrences, computed when first asked for.
    selection_set: OnceLock<Result<Option<Arc<SelectionSet>>, Throwable>>,
    /// See `plain_shape`.
    plain_shape: OnceLock<Option<Shape>>,
    /// See `value_shape`.
    value_shape: OnceLock<Option<Shape>>,
    /// The fields of the objects that this field resolves to.
    pub(crate) subfields: KnownFields,
}
impl CollectedField {
    /// A field with these occurrences, which must all have the same response key.
    ///
    /// # Panics
    /// If there are no occurrences.
    pub fn new(occurrences: Vec<FieldDetails>, schema: EngineSchema) -> Self {
        assert!(!occurrences.is_empty(), "a collected field has occurrences");
        let subfields = KnownFields::default();
        let (plain_shape, value_shape) = (OnceLock::new(), OnceLock::new());
        Self { occurrences, schema, selection_set: OnceLock::new(), plain_shape, value_shape, subfields }
    }
    /// Every selection of this response key, in the order of the query. Never empty.
    pub fn occurrences(&self) -> &[FieldDetails] {
        &self.occurrences
    }
    /// The first occurrence. They all have the same name and arguments.
    pub fn field(&self) -> &Arc<Field> {
        &self.occurrences[0].field
    }
    /// The alias if there is one, otherwise the name. The key of the field in the response.
    pub fn response_key(&self) -> &Name {
        &self.field().result_key
    }
    /// The name of the field in the schema.
    pub fn field_name(&self) -> &Name {
        &self.field().field.name
    }
    /// The alias that the first occurrence has in the query, if any.
    pub fn alias(&self) -> Option<&Name> {
        self.field().field.alias.as_ref()
    }
    /// The plans for what the resolver and the checkers of the field require, taken from the first occurrence.
    pub fn child_plans(&self) -> &[FieldChildPlan] {
        &self.field().child_plans
    }
    /// The selections of all occurrences together, or `None` if the field has none.
    ///
    /// Merged once and then remembered, also if merging failed. Fails if some occurrences have selections
    /// and others do not.
    pub fn selection_set(&self) -> Result<Option<&Arc<SelectionSet>>, Throwable> {
        let merged = self.selection_set.get_or_init(|| self.merge_selection_sets());
        merged.as_ref().map(Option::as_ref).map_err(Clone::clone)
    }
    /// How the field is written straight into the response, or `None` if it cannot be (see `plain_fields`). Computed
    /// when first asked for. It is the same for each object, since they all have the type that this was collected for.
    pub fn plain_shape(&self, compute: impl FnOnce() -> Option<Shape>) -> Option<&Shape> {
        self.plain_shape.get_or_init(compute).as_ref()
    }
    /// The same for the value of the field when it is there, also if a resolver gives it.
    pub fn value_shape(&self, compute: impl FnOnce() -> Option<Shape>) -> Option<&Shape> {
        self.value_shape.get_or_init(compute).as_ref()
    }
    /// Merges the selection sets of the occurrences. A set that several occurrences share is used once.
    fn merge_selection_sets(&self) -> Result<Option<Arc<SelectionSet>>, Throwable> {
        let mut seen = HashSet::new();
        let mut sets = Vec::new();
        let mut is_leaf = false;
        for occurrence in &self.occurrences {
            match &occurrence.field.selection_set {
                // The same fragment can be spread many times. Its selections are only needed once.
                Some(set) if seen.insert(Arc::as_ptr(set)) => sets.push(set.clone()),
                Some(_) => {}
                None => is_leaf = true,
            }
        }
        if sets.is_empty() {
            return Ok(None);
        }
        if is_leaf {
            return Err(IllegalStateException("Cannot merge fields with different subselection flavors".into()).into());
        }
        SelectionSet::merge(&sets, &self.schema).map(Some)
    }
}

/// The result of collecting fields on one object.
#[derive(Default)]
pub struct Collected {
    /// The fields to execute, by response key and in the order of the query.
    pub fields: CollectedFields,
    /// The `@defer`s that start at this object, in the order they were found. Empty if incremental delivery
    /// is off.
    pub new_defer_usages: Vec<Arc<DeferUsage>>,
    /// The first enabled `@defer` that applies to the object, even if incremental delivery is off.
    /// Subscriptions do not allow any.
    pub enabled_defer: Option<Node<Directive>>,
    /// Whether any occurrence is in a `@defer`. Computed when first asked for.
    has_deferred_fields: OnceLock<bool>,
}
impl Collected {
    /// A result with these fields, the `@defer`s that start at the object, and the first enabled `@defer`.
    pub fn new(
        fields: CollectedFields,
        new_defer_usages: Vec<Arc<DeferUsage>>,
        enabled_defer: Option<Node<Directive>>,
    ) -> Self {
        Self { fields, new_defer_usages, enabled_defer, has_deferred_fields: OnceLock::new() }
    }
    /// Makes a `CollectedField` of the occurrences of each response key.
    fn from_occurrences(
        occurrences: IndexMap<Name, Vec<FieldDetails>>,
        new_defer_usages: Vec<Arc<DeferUsage>>,
        enabled_defer: Option<Node<Directive>>,
        schema: &EngineSchema,
    ) -> Self {
        let fields = occurrences.into_iter();
        let fields = fields.map(|(key, all)| (key, Arc::new(CollectedField::new(all, schema.clone()))));
        Self::new(fields.collect(), new_defer_usages, enabled_defer)
    }
    /// Whether some fields may belong to another delivery group than the parent: the parent is deferred,
    /// a `@defer` starts here, or a field is in one. Then completion has to sort the fields into groups.
    pub fn requires_execution_plan(&self, parent_usages: &DeferUsageSet) -> bool {
        let has_deferred_fields = || {
            let mut occurrences = self.fields.values().flat_map(|field| field.occurrences());
            occurrences.any(|occurrence| occurrence.defer_usage.is_some())
        };
        !parent_usages.is_empty()
            || !self.new_defer_usages.is_empty()
            || *self.has_deferred_fields.get_or_init(has_deferred_fields)
    }
}

/// Remembers the fields of one selection set in a plan, for all requests that run the plan.
///
/// Only right if they do not depend on variables (see `QueryPlan::has_fixed_fields`). Keeps the result for the first
/// object type that it is asked for, since most selections are only used on one.
#[derive(Default)]
pub(crate) struct KnownFields(OnceLock<(Name, Arc<Collected>)>);
impl KnownFields {
    /// The fields for this object type, collected now if they are not known. Not remembered if there already are
    /// those of another type.
    pub fn get_or_collect(
        &self,
        object_type: &Name,
        collect: impl FnOnce() -> Result<Arc<Collected>, Throwable>,
    ) -> Result<Arc<Collected>, Throwable> {
        if let Some((_, known)) = self.0.get().filter(|(known_type, _)| known_type == object_type) {
            return Ok(known.clone());
        }
        let collected = collect()?;
        // If another request was faster, its result is the same.
        let _ = self.0.set((object_type.clone(), collected.clone()));
        Ok(collected)
    }
}

/// What stays the same while the fields of one plan are collected.
#[derive(Clone)]
pub struct CollectContext {
    /// The schema that the operation is executed against.
    pub schema: EngineSchema,
    /// The coerced variables.
    pub variables: Arc<JsonMap>,
    /// The fragment definitions of the plan.
    pub fragments: Fragments,
    /// Without this, `@defer` has no effect.
    pub incremental_execution_enabled: bool,
}

/// Collects the fields of a selection set for an object of a type.
pub trait CollectFields: Send + Sync {
    /// Collects the fields that `selection_set` selects on an object of type `object_type`.
    ///
    /// Selections that `@skip`, `@include` or a type condition exclude are dropped. The fields start out in
    /// `defer_usage`, if any, and a `@defer` on a fragment below puts its fields in a new usage. Fails if a
    /// spread names an unknown fragment, or if a constraint cannot be decided.
    fn collect(
        &self,
        ctx: &CollectContext,
        selection_set: &Arc<SelectionSet>,
        object_type: &Name,
        defer_usage: Option<&Arc<DeferUsage>>,
    ) -> Result<Arc<Collected>, Throwable>;
}

/// Collects without remembering anything.
pub struct DefaultCollectFields;
impl CollectFields for DefaultCollectFields {
    fn collect(
        &self,
        ctx: &CollectContext,
        selection_set: &Arc<SelectionSet>,
        object_type: &Name,
        defer_usage: Option<&Arc<DeferUsage>>,
    ) -> Result<Arc<Collected>, Throwable> {
        let parent_types = MaskedSet::new([object_type.clone()]);
        let known = Ctx { variables: Some(&ctx.variables), parent_types: Some(&parent_types) };
        let mut visited: HashMap<&Name, HashSet<Option<Defer>>> = HashMap::new();
        let mut occurrences: IndexMap<Name, Vec<FieldDetails>> = IndexMap::default();
        let mut new_usages = Vec::new();
        let mut enabled_defer = None;

        let initial_usage = defer_usage.filter(|_| ctx.incremental_execution_enabled).cloned();
        // A stack, so the selections are in reverse.
        let mut pending: Vec<(&Selection, Option<Arc<DeferUsage>>)> = Vec::new();
        pending.extend(selection_set.selections.iter().rev().map(|selection| (selection, initial_usage.clone())));
        while let Some((selection, usage)) = pending.pop() {
            match selection.constraints().solve(known) {
                Resolution::Drop => continue,
                Resolution::Collect => {}
                Resolution::Unsolved => {
                    let message = format!("Could not collect selection: {}", describe(selection));
                    return Err(IllegalStateException(message).into());
                }
            }
            let is_enabled = |directive: &&Node<Directive>| {
                argument_value(directive, "if", &ctx.variables) != Some(JsonValue::Bool(false))
            };
            let directive = selection.defer_directive().filter(is_enabled);
            // Subscriptions need to know about this even if the fragment was visited before.
            enabled_defer = enabled_defer.or_else(|| directive.cloned());
            let new_usage = directive.filter(|_| ctx.incremental_execution_enabled).map(|directive| {
                let label = argument_value(directive, "label", &ctx.variables);
                let label = label.and_then(|label| label.as_str().map(str::to_owned));
                DeferUsage::new(Defer::new(label, directive.clone()), usage.clone())
            });
            let selections = match selection {
                Selection::Field(field) => {
                    let details = FieldDetails { field: collected(field, object_type, ctx), defer_usage: usage };
                    occurrences.entry(field.result_key.clone()).or_default().push(details);
                    continue;
                }
                Selection::InlineFragment(fragment) => &fragment.selection_set.selections,
                Selection::FragmentSpread(spread) => {
                    let definition = fragment(&ctx.fragments, &spread.name)?;
                    let defers = visited.entry(&spread.name).or_default();
                    let defer = new_usage.as_ref().or(usage.as_ref()).map(|usage| usage.defer.clone());
                    // The same `@defer` is only visited once, even if the one around it differs.
                    if defers.contains(&None) || !defers.insert(defer) {
                        continue;
                    }
                    &definition.selection_set.selections
                }
            };
            new_usages.extend(new_usage.clone());
            let usage = new_usage.or(usage);
            pending.extend(selections.iter().rev().map(|selection| (selection, usage.clone())));
        }
        Ok(Arc::new(Collected::from_occurrences(occurrences, new_usages, enabled_defer, &ctx.schema)))
    }
}

/// The selection as it is written in a query, for error messages.
fn describe(selection: &Selection) -> String {
    match selection {
        Selection::Field(field) => field.to_string(),
        Selection::InlineFragment(fragment) => format!("... on {}", fragment.selection_set.parent_type),
        Selection::FragmentSpread(spread) => format!("...{}", spread.name),
    }
}

/// The definition of a fragment. Fails if the plan has none of that name.
fn fragment<'a>(fragments: &'a Fragments, name: &str) -> Result<&'a Arc<FragmentDefinition>, Throwable> {
    let error = || IllegalArgumentException(format!("Fragment `{name}` is not defined")).into();
    fragments.get(name).ok_or_else(error)
}

/// The field without constraints, and only with the child plans that apply to this object type.
///
/// A child plan applies if it is on the object type or on a root type, and if it was made for this field of
/// this type. The field is not copied if nothing changes.
fn collected(field: &Arc<Field>, object_type: &Name, ctx: &CollectContext) -> Arc<Field> {
    let schema = &ctx.schema.schema().schema_definition;
    let applies = |plan: &FieldChildPlan| {
        let mut roots = [&schema.query, &schema.mutation, &schema.subscription].into_iter().flatten();
        let is_on_type = plan.parent_type == *object_type || roots.any(|root| root.name == plan.parent_type);
        let (origin_type, origin_field) = &plan.origin_coordinate;
        let is_for_field = field.field.name == origin_field.as_str() && *object_type == origin_type.as_str();
        is_on_type && is_for_field
    };
    if field.constraints == Constraints::Unconstrained && field.child_plans.iter().all(applies) {
        return field.clone();
    }
    let mut field = Field::clone(field);
    field.child_plans = field.child_plans.iter().filter(|plan| applies(plan)).cloned().collect();
    field.constraints = Constraints::Unconstrained;
    Arc::new(field)
}

/// The value of a boolean or string argument of a directive, with a variable replaced by its value.
/// `None` if the argument or its variable is missing, or if the value is of another kind.
fn argument_value(directive: &Directive, name: &str, variables: &JsonMap) -> Option<JsonValue> {
    match &**directive.specified_argument_by_name(name)? {
        Value::Variable(variable) => variables.get(variable.as_str()).cloned(),
        Value::Boolean(value) => Some((*value).into()),
        Value::String(value) => Some(value.as_str().into()),
        _ => None,
    }
}

/// Remembers results. Create one per execution.
///
/// Resolving and completing an object both need its fields, and so does every object in a list.
/// Plans do not change, so they are compared by address, which is fast.
pub struct CachedCollectFields {
    /// Does the collecting when there is no result yet.
    underlying: Arc<dyn CollectFields>,
    /// The results so far.
    results: Mutex<HashMap<CollectKey, Arc<Collected>>>,
    /// The variables that the result for a selection set depends on.
    variable_names: Mutex<HashMap<VariableNamesKey, Arc<IndexSet<Name>>>>,
}

/// What a result of `CachedCollectFields` depends on.
#[derive(PartialEq, Eq, Hash)]
struct CollectKey {
    object_type: Name,
    selection_set: ByAddress<SelectionSet>,
    /// Only those that matter. The same plan can run with different values in one request.
    variables: Vec<JsonValue>,
    incremental_execution_enabled: bool,
    defer_usage: Option<ByAddress<DeferUsage>>,
}
/// What the variable names of `CachedCollectFields` depend on.
#[derive(PartialEq, Eq, Hash)]
struct VariableNamesKey {
    object_type: Name,
    selection_set: ByAddress<SelectionSet>,
    fragments: ByAddress<IndexMap<Name, Arc<FragmentDefinition>>>,
}

/// Compares and hashes an `Arc` by its address. Holds the value, so that its address cannot be used for
/// another one while this is a key.
struct ByAddress<T>(Arc<T>);
impl<T> PartialEq for ByAddress<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl<T> Eq for ByAddress<T> {}
impl<T> Hash for ByAddress<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.0).hash(state);
    }
}

impl Default for CachedCollectFields {
    fn default() -> Self {
        Self::new(Arc::new(DefaultCollectFields))
    }
}
impl CachedCollectFields {
    /// A cache in front of `underlying`.
    pub fn new(underlying: Arc<dyn CollectFields>) -> Self {
        Self { underlying, results: Mutex::default(), variable_names: Mutex::default() }
    }

    /// The names of the variables that matter for these selections on this type. Found once per selection
    /// set, type and set of fragments.
    fn variable_names(
        &self,
        ctx: &CollectContext,
        selection_set: &Arc<SelectionSet>,
        object_type: &Name,
    ) -> Result<Arc<IndexSet<Name>>, Throwable> {
        let key = VariableNamesKey {
            object_type: object_type.clone(),
            selection_set: ByAddress(selection_set.clone()),
            fragments: ByAddress(ctx.fragments.map.clone()),
        };
        let mut known = self.variable_names.lock().unwrap();
        if let Some(names) = known.get(&key) {
            return Ok(names.clone());
        }
        let names = Arc::new(find_variable_names(&ctx.fragments, selection_set, object_type)?);
        known.insert(key, names.clone());
        Ok(names)
    }
}
impl CollectFields for CachedCollectFields {
    fn collect(
        &self,
        ctx: &CollectContext,
        selection_set: &Arc<SelectionSet>,
        object_type: &Name,
        defer_usage: Option<&Arc<DeferUsage>>,
    ) -> Result<Arc<Collected>, Throwable> {
        let names = self.variable_names(ctx, selection_set, object_type)?;
        let value = |name: &Name| ctx.variables.get(name.as_str()).cloned().unwrap_or_default();
        let key = CollectKey {
            object_type: object_type.clone(),
            selection_set: ByAddress(selection_set.clone()),
            variables: names.iter().map(value).collect(),
            incremental_execution_enabled: ctx.incremental_execution_enabled,
            defer_usage: defer_usage.filter(|_| ctx.incremental_execution_enabled).cloned().map(ByAddress),
        };
        // Held while collecting, so that the same fields are never collected twice.
        let mut results = self.results.lock().unwrap();
        if let Some(result) = results.get(&key) {
            return Ok(result.clone());
        }
        let result = self.underlying.collect(ctx, selection_set, object_type, defer_usage)?;
        results.insert(key, result.clone());
        Ok(result)
    }
}

/// The variables in `@skip`, `@include` and `@defer` that decide which fields these selections give on
/// `object_type`. Those in field arguments, below the fields, or on fragments of other types do not matter.
///
/// Fails if a spread names an unknown fragment.
fn find_variable_names(
    fragments: &Fragments,
    selection_set: &SelectionSet,
    object_type: &Name,
) -> Result<IndexSet<Name>, Throwable> {
    let mut names = IndexSet::default();
    let mut add = |references: &[SelectionVariableReference], defer: Option<&Node<Directive>>| {
        let conditional = references.iter().filter(|reference| reference.kind == VariableUse::ConditionalDirective);
        names.extend(conditional.map(|reference| reference.name.clone()));
        for argument in ["if", "label"] {
            let value = defer.and_then(|directive| directive.specified_argument_by_name(argument));
            if let Some(Value::Variable(name)) = value.map(|value| &**value) {
                names.insert(name.clone());
            }
        }
    };
    add(&selection_set.enclosing_variable_references, None);

    let parent_types = MaskedSet::new([object_type.clone()]);
    let known = Ctx { variables: None, parent_types: Some(&parent_types) };
    let mut visited = HashSet::new();
    let mut pending: Vec<_> = selection_set.selections.iter().rev().collect();
    while let Some(selection) = pending.pop() {
        if selection.constraints().solve(known).is_drop() {
            continue;
        }
        add(selection.variable_references(), selection.defer_directive());
        match selection {
            Selection::Field(_) => {}
            Selection::InlineFragment(fragment) => pending.extend(fragment.selection_set.selections.iter().rev()),
            Selection::FragmentSpread(spread) => {
                if visited.insert(&spread.name) {
                    let definition = fragment(fragments, &spread.name)?;
                    add(&definition.variable_references, None);
                    pending.extend(definition.selection_set.selections.iter().rev());
                }
            }
        }
    }
    Ok(names)
}

/// Collects the fields below a field, for an object that it returned.
pub trait CollectSubfields: Send + Sync {
    /// The fields that `field` selects on an object of type `object_type`.
    ///
    /// The selections of each occurrence of the field are collected in the `@defer` of that occurrence.
    /// A subfield that several occurrences reach through the same fragment is listed once.
    fn collect(
        &self,
        ctx: &CollectContext,
        object_type: &Name,
        field: &Arc<CollectedField>,
    ) -> Result<Arc<Collected>, Throwable>;
}

/// Collects the selections of each occurrence with the given `CollectFields` and puts the results together.
pub struct DefaultCollectSubfields(pub Arc<dyn CollectFields>);
impl CollectSubfields for DefaultCollectSubfields {
    fn collect(
        &self,
        ctx: &CollectContext,
        object_type: &Name,
        field: &Arc<CollectedField>,
    ) -> Result<Arc<Collected>, Throwable> {
        let mut occurrences: IndexMap<Name, Vec<FieldDetails>> = IndexMap::default();
        let mut new_usages = Vec::new();
        let mut enabled_defer = None;
        for FieldDetails { field, defer_usage } in field.occurrences() {
            let Some(set) = field.selection_set.as_ref().filter(|set| !set.selections.is_empty()) else { continue };
            let collected = self.0.collect(ctx, set, object_type, defer_usage.as_ref())?;
            for (key, subfield) in &collected.fields {
                let all = occurrences.entry(key.clone()).or_default();
                // If two occurrences spread the same fragment, its fields are found twice.
                for occurrence in subfield.occurrences() {
                    if !all.contains(occurrence) {
                        all.push(occurrence.clone());
                    }
                }
            }
            new_usages.extend_from_slice(&collected.new_defer_usages);
            enabled_defer = enabled_defer.or_else(|| collected.enabled_defer.clone());
        }
        Ok(Arc::new(Collected::from_occurrences(occurrences, new_usages, enabled_defer, &ctx.schema)))
    }
}

/// Remembers results. The items of a list have the same field and variables, so those are compared
/// by address.
pub struct CachedCollectSubfields {
    /// Does the collecting when there is no result yet.
    underlying: Arc<dyn CollectSubfields>,
    /// The results so far.
    results: Mutex<HashMap<SubfieldsKey, Arc<Collected>>>,
}
/// What a result of `CachedCollectSubfields` depends on.
#[derive(PartialEq, Eq, Hash)]
struct SubfieldsKey {
    schema: EngineSchema,
    object_type: Name,
    field: ByAddress<CollectedField>,
    variables: ByAddress<JsonMap>,
    fragments: ByAddress<IndexMap<Name, Arc<FragmentDefinition>>>,
    incremental_execution_enabled: bool,
}
impl Default for CachedCollectSubfields {
    fn default() -> Self {
        Self::new(Arc::new(DefaultCollectSubfields(Arc::new(DefaultCollectFields))))
    }
}
impl CachedCollectSubfields {
    /// A cache in front of `underlying`.
    pub fn new(underlying: Arc<dyn CollectSubfields>) -> Self {
        Self { underlying, results: Mutex::default() }
    }
}
impl CollectSubfields for CachedCollectSubfields {
    fn collect(
        &self,
        ctx: &CollectContext,
        object_type: &Name,
        field: &Arc<CollectedField>,
    ) -> Result<Arc<Collected>, Throwable> {
        let key = SubfieldsKey {
            schema: ctx.schema.clone(),
            object_type: object_type.clone(),
            field: ByAddress(field.clone()),
            variables: ByAddress(ctx.variables.clone()),
            fragments: ByAddress(ctx.fragments.map.clone()),
            incremental_execution_enabled: ctx.incremental_execution_enabled,
        };
        let mut results = self.results.lock().unwrap();
        if let Some(result) = results.get(&key) {
            return Ok(result.clone());
        }
        let result = self.underlying.collect(ctx, object_type, field)?;
        results.insert(key, result.clone());
        Ok(result)
    }
}
