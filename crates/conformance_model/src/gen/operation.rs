//! Operations that are valid by construction, and values for their variables.
//!
//! The hard rule is that fields with the same response key must merge. The generator knows for each selection set
//! which fields can end up at the same place of the response (`Entry`), and it changes the alias of a new field
//! until the field merges with all of them.
use std::collections::BTreeSet;

use super::exclusion::{NULL_FOR_CONDITION, NULL_FOR_NON_NULL_POSITION};
use super::values::{self, Position};
use super::{Draw, GenConfig};
use crate::case::{
    Condition, ConditionKind, FieldSelection, FieldSpec, FragmentDefinition, InputSpec, InputValue, JsonMap,
    OperationDefinition, OperationKind, OperationSpec, SchemaSpec, Selection, TypeRef, MUTATION,
};
use crate::validity::overlap;

/// A field that can be at a place of the response.
#[derive(Debug, Clone)]
struct Entry {
    key: String,
    /// The type that it is selected on.
    parent: String,
    name: String,
    arguments: Vec<(String, InputValue)>,
    ty: TypeRef,
    below: Vec<Entry>,
}

/// A variable, and how its value is limited.
struct Variable {
    definition: InputSpec,
    /// The names in [`super::EXCLUDABLE`] that apply if the variable is null.
    if_null: BTreeSet<&'static str>,
}

struct Generator<'a> {
    config: &'a GenConfig,
    schema: &'a SchemaSpec,
    fragments: Vec<FragmentDefinition>,
    /// What each fragment selects.
    entries: Vec<Vec<Entry>>,
    variables: Vec<Variable>,
    /// How many fragments surround the selections that are being generated.
    nesting: usize,
}

/// A document and the variables of its request.
pub fn generate(config: &GenConfig, schema: &SchemaSpec, draw: &mut Draw) -> (OperationSpec, JsonMap) {
    let (fragments, entries, variables) = Default::default();
    let mut generator = Generator { config, schema, fragments, entries, variables, nesting: 0 };
    let count = if draw.chance(config.operation_count_weight) { 2 } else { 1 };
    let mut operations = Vec::new();
    for index in 0..count {
        let is_mutation = draw.chance(config.mutation_weight) && schema.get(MUTATION).is_some();
        let kind = if is_mutation { OperationKind::Mutation } else { OperationKind::Query };
        let name = (draw.chance(0.2) || count > 1).then(|| format!("Op{index}"));
        let mut entries = Vec::new();
        let depth = draw.range((1, config.max_selection_set_depth));
        let selections = generator.selections(kind.type_name(), depth, &[], &mut entries, draw);
        operations.push(OperationDefinition { kind, name, variables: Vec::new(), selections });
    }
    let selected = draw.below(count);
    let operation_name = operations[selected].name.clone().filter(|_| draw.chance(0.5) || count > 1);
    let Generator { fragments, variables: mut pool, .. } = generator;
    // An excluded null is left out, which is valid wherever the null was.
    let is_excluded =
        |if_null: &BTreeSet<&'static str>| if_null.iter().any(|feature| config.excluded.contains(*feature));
    for Variable { definition, if_null } in &mut pool {
        definition.default.take_if(|default| *default == InputValue::Null && is_excluded(if_null));
    }
    for operation in &mut operations {
        let used = used_variables(operation, &fragments);
        let definitions = pool.iter().map(|variable| &variable.definition);
        operation.variables = definitions.filter(|definition| used.contains(&definition.name)).cloned().collect();
    }
    let mut variables = JsonMap::new();
    for Variable { definition, if_null } in &pool {
        let can_be_absent = !definition.ty.is_non_null() || definition.default.is_some();
        let is_absent = draw.chance(0.3) && can_be_absent;
        let value = values::json(config, schema, &definition.ty, 2, draw);
        if !is_absent && !(value.is_null() && is_excluded(if_null)) {
            variables.insert(definition.name.clone(), value);
        }
    }
    (OperationSpec { operations, fragments, operation_name }, variables)
}

/// The variables of an operation and of the fragments that it reaches.
pub fn used_variables(operation: &OperationDefinition, fragments: &[FragmentDefinition]) -> BTreeSet<String> {
    fn collect<'a>(
        selections: &'a [Selection],
        fragments: &'a [FragmentDefinition],
        visited: &mut BTreeSet<&'a str>,
        used: &mut BTreeSet<String>,
    ) {
        for selection in selections {
            let (conditions, below) = match selection {
                Selection::Field(field) => {
                    for (_, value) in &field.arguments {
                        value.variables(&mut |name| {
                            let _ = used.insert(name.to_owned());
                        });
                    }
                    (&field.conditions, &field.selections[..])
                }
                Selection::Inline { conditions, selections, .. } => (conditions, &selections[..]),
                Selection::Spread { fragment, conditions } => {
                    let found = fragments.iter().find(|found| found.name == *fragment);
                    let found = found.filter(|found| visited.insert(&found.name));
                    (conditions, found.map_or(&[][..], |found| &found.selections))
                }
            };
            for condition in conditions {
                condition.value.variables(&mut |name| {
                    let _ = used.insert(name.to_owned());
                });
            }
            collect(below, fragments, visited, used);
        }
    }
    let mut used = BTreeSet::new();
    collect(&operation.selections, fragments, &mut BTreeSet::new(), &mut used);
    used
}

impl Generator<'_> {
    /// Selections on a type. `around` has the entries of other selection sets for the same place, and `entries`
    /// gets those of the new selections.
    fn selections(
        &mut self,
        parent: &str,
        depth: usize,
        around: &[Entry],
        entries: &mut Vec<Entry>,
        draw: &mut Draw,
    ) -> Vec<Selection> {
        let count = draw.range((1, self.config.selection_set_size));
        let mut selections = Vec::new();
        for _ in 0..count {
            let known: Vec<_> = around.iter().chain(&*entries).cloned().collect();
            let is_inline = draw.chance(self.config.inline_fragment_weight) && self.nesting < 3;
            let is_spread = draw.chance(self.config.fragment_spread_weight) && self.nesting < 3;
            selections.push(if is_inline {
                self.inline(parent, depth, &known, entries, draw)
            } else if is_spread {
                self.spread(parent, depth, &known, entries, draw)
            } else {
                self.field(parent, depth, &known, entries, draw)
            });
        }
        selections
    }

    fn inline(
        &mut self,
        parent: &str,
        depth: usize,
        known: &[Entry],
        entries: &mut Vec<Entry>,
        draw: &mut Draw,
    ) -> Selection {
        let on = self.type_condition(parent, draw);
        let on = (!draw.chance(self.config.untyped_inline_fragment_weight)).then_some(on);
        let conditions = self.conditions(draw);
        self.nesting += 1;
        // The new entries must also merge with the known ones, which `entries` has only a part of.
        let mut own = Vec::new();
        let selections = self.selections(on.as_deref().unwrap_or(parent), depth, known, &mut own, draw);
        entries.extend(own);
        self.nesting -= 1;
        Selection::Inline { on, conditions, selections }
    }

    fn spread(
        &mut self,
        parent: &str,
        depth: usize,
        known: &[Entry],
        entries: &mut Vec<Entry>,
        draw: &mut Draw,
    ) -> Selection {
        let fits = |index: &usize| {
            let can_merge = |new: &Entry| known.iter().all(|known| self.can_merge(known, new, false));
            overlap(self.schema, parent, &self.fragments[*index].on) && self.entries[*index].iter().all(can_merge)
        };
        let fitting: Vec<_> = (0..self.fragments.len()).filter(fits).collect();
        let is_new = draw.chance(self.config.fragment_definition_weight);
        let index = if fitting.is_empty() || is_new {
            let on = self.type_condition(parent, draw);
            let mut own = Vec::new();
            self.nesting += 1;
            let selections = self.selections(&on, depth, known, &mut own, draw);
            self.nesting -= 1;
            // It is added once it is complete, so fragments never form a cycle.
            let name = format!("F{}", self.fragments.len());
            self.fragments.push(FragmentDefinition { name, on, selections });
            self.entries.push(own);
            self.fragments.len() - 1
        } else {
            *draw.pick(&fitting)
        };
        entries.extend(self.entries[index].iter().cloned());
        let conditions = self.conditions(draw);
        Selection::Spread { fragment: self.fragments[index].name.clone(), conditions }
    }

    /// A type that an object of the type can also have.
    fn type_condition(&self, parent: &str, draw: &mut Draw) -> String {
        let names = self.schema.types.iter().map(|ty| ty.name.as_str());
        let names: Vec<_> = names.filter(|name| overlap(self.schema, parent, name)).collect();
        (*draw.pick(&names)).to_owned()
    }

    fn field(
        &mut self,
        parent: &str,
        depth: usize,
        known: &[Entry],
        entries: &mut Vec<Entry>,
        draw: &mut Draw,
    ) -> Selection {
        let schema = self.schema;
        // Deeper selections are not wanted at the last level, but `__typename` is always possible there.
        let is_wanted = |field: &&FieldSpec| depth > 1 || !schema.is_composite(field.ty.name());
        let wanted: Vec<_> = schema.fields(parent).iter().filter(is_wanted).collect();
        // An object can have arguments that its interface does not know, and unrelated types can have anything.
        let has_arguments = |field: &FieldSpec, entry: &Entry| {
            let definitions = schema.field(&entry.parent, &entry.name).map_or(&[][..], |field| &field.arguments);
            let find =
                |all: &[InputSpec], name: &str| all.iter().find(|input| input.name == name).map(|i| i.ty.clone());
            let is_given = |argument: &InputSpec| entry.arguments.iter().any(|(name, _)| *name == argument.name);
            let is_required = |argument: &&InputSpec| argument.ty.is_non_null() && argument.default.is_none();
            let is_same = |name: &str| find(&field.arguments, name) == find(definitions, name);
            entry.arguments.iter().all(|(name, _)| is_same(name))
                && field.arguments.iter().filter(is_required).all(is_given)
        };
        let can_repeat =
            |entry: &&Entry| schema.field(parent, &entry.name).is_some_and(|field| has_arguments(field, entry));
        let repeatable: Vec<_> = known.iter().filter(can_repeat).collect();
        let is_typename = draw.chance(self.config.typename_weight);
        let repeats = draw.chance(self.config.merge_weight);
        let is_aliased = draw.chance(self.config.alias_weight);
        let alias = *draw.pick(&["a", "b", "c"]);
        let (name, arguments, ty, key);
        if repeats && !repeatable.is_empty() {
            let entry = *draw.pick(&repeatable);
            (name, arguments, key) = (entry.name.clone(), entry.arguments.clone(), entry.key.clone());
            ty = schema.field(parent, &name).expect("it is filtered").ty.clone();
        } else {
            if is_typename || wanted.is_empty() {
                (name, arguments, ty) = ("__typename".to_owned(), vec![], TypeRef::named("String").non_null());
            } else {
                let field = *draw.pick(&wanted);
                (name, arguments, ty) = (field.name.clone(), self.arguments(&field.arguments, draw), field.ty.clone());
            }
            key = if is_aliased { alias.to_owned() } else { name.clone() };
        }
        let mut entry = Entry { key, parent: parent.to_owned(), name, arguments, ty, below: Vec::new() };
        let mut number = 0;
        while !known.iter().all(|known| self.can_merge(known, &entry, false)) {
            number += 1;
            entry.key = format!("{}{number}", entry.name.trim_start_matches('_'));
        }
        let conditions = self.conditions(draw);
        let mut selections = Vec::new();
        if schema.is_composite(entry.ty.name()) {
            let same_key = known.iter().filter(|known| known.key == entry.key);
            let around: Vec<_> = same_key.flat_map(|known| known.below.iter().cloned()).collect();
            let depth = depth.saturating_sub(1);
            selections = self.selections(entry.ty.name(), depth, &around, &mut entry.below, draw);
        }
        let (name, arguments) = (entry.name.clone(), entry.arguments.clone());
        let alias = (entry.key != name).then(|| entry.key.clone());
        entries.push(entry);
        Selection::Field(FieldSelection { alias, name, arguments, conditions, selections })
    }

    /// `FieldsInSetCanMerge` and `SameResponseShape` for two fields. `is_apart` says that no object can have both.
    fn can_merge(&self, a: &Entry, b: &Entry, is_apart: bool) -> bool {
        if a.key != b.key {
            return true;
        }
        let are_objects = self.schema.is_object(&a.parent) && self.schema.is_object(&b.parent);
        let is_apart = is_apart || a.parent != b.parent && are_objects;
        if !is_apart && (a.name != b.name || a.arguments != b.arguments) {
            return false;
        }
        let merges_with = |a: &Entry| b.below.iter().all(|b| self.can_merge(a, b, is_apart));
        self.same_shape(&a.ty, &b.ty) && a.below.iter().all(merges_with)
    }
    fn same_shape(&self, a: &TypeRef, b: &TypeRef) -> bool {
        match (a, b) {
            (TypeRef::NonNull(a), TypeRef::NonNull(b)) | (TypeRef::List(a), TypeRef::List(b)) => self.same_shape(a, b),
            (TypeRef::Named(a), TypeRef::Named(b)) => {
                a == b || self.schema.is_composite(a) && self.schema.is_composite(b)
            }
            _ => false,
        }
    }

    fn arguments(&mut self, definitions: &[InputSpec], draw: &mut Draw) -> Vec<(String, InputValue)> {
        let mut arguments = Vec::new();
        for definition in definitions {
            let is_required = definition.ty.is_non_null() && definition.default.is_none();
            let is_wanted = draw.chance(0.6);
            if is_required || is_wanted {
                let (config, schema, variables) = (self.config, self.schema, &mut self.variables);
                let mut variable = |position: Position<'_>, draw: &mut Draw| {
                    let is_wanted = draw.chance(config.variable_weight);
                    is_wanted.then(|| choose_variable(config, schema, variables, position, false, draw))
                };
                let position = Position::of(definition);
                let value = values::literal(config, schema, position, 2, draw, &mut variable);
                arguments.push((definition.name.clone(), value));
            }
        }
        if arguments.len() > 1 && draw.chance(0.2) {
            arguments.reverse();
        }
        arguments
    }

    /// `@skip`, `@include`, both or none.
    fn conditions(&mut self, draw: &mut Draw) -> Vec<Condition> {
        if !draw.chance(self.config.condition_weight) {
            return Vec::new();
        }
        let mut kinds = vec![ConditionKind::Skip, ConditionKind::Include];
        if draw.chance(0.5) {
            kinds.reverse();
        }
        if !draw.chance(0.3) {
            kinds.pop();
        }
        let boolean = TypeRef::named("Boolean").non_null();
        let mut conditions = Vec::new();
        for kind in kinds {
            // A selection that is kept leads to more.
            let literal = InputValue::Boolean(draw.chance(0.7) == (kind == ConditionKind::Include));
            let value = if draw.chance(0.6) {
                let position = Position::plain(&boolean);
                let variables = &mut self.variables;
                InputValue::Variable(choose_variable(self.config, self.schema, variables, position, true, draw))
            } else {
                literal
            };
            conditions.push(Condition { kind, value });
        }
        conditions
    }
}

/// A variable that is allowed in the position: one that exists, or a new one.
fn choose_variable(
    config: &GenConfig,
    schema: &SchemaSpec,
    variables: &mut Vec<Variable>,
    position: Position<'_>,
    is_condition: bool,
    draw: &mut Draw,
) -> String {
    let fitting: Vec<_> = (0..variables.len()).filter(|index| is_allowed(&variables[*index], position)).collect();
    let reuses = draw.chance(0.6);
    let index = if reuses && !fitting.is_empty() {
        *draw.pick(&fitting)
    } else {
        variables.push(new_variable(config, schema, variables.len(), position, draw));
        variables.len() - 1
    };
    let variable = &mut variables[index];
    if position.ty.is_non_null() && !variable.definition.ty.is_non_null() {
        variable.if_null.insert(if is_condition { NULL_FOR_CONDITION } else { NULL_FOR_NON_NULL_POSITION });
    }
    variable.definition.name.clone()
}
fn new_variable(
    config: &GenConfig,
    schema: &SchemaSpec,
    number: usize,
    position: Position<'_>,
    draw: &mut Draw,
) -> Variable {
    let wants_default = draw.chance(0.4);
    let can_be_nullable = !position.is_one_of && (!position.ty.is_non_null() || position.has_default || wants_default);
    let is_nullable = draw.chance(0.6) && can_be_nullable;
    let nullable = position.ty.nullable().clone();
    let ty = if is_nullable { nullable.clone() } else { nullable.clone().non_null() };
    // The default must not be null if it is what makes the variable valid here.
    let needs_default = is_nullable && position.ty.is_non_null() && !position.has_default;
    let of_default = if needs_default { nullable.non_null() } else { ty.clone() };
    let default = values::literal(config, schema, Position::plain(&of_default), 1, draw, &mut |_, _| None);
    let default = (wants_default || needs_default).then_some(default);
    Variable { definition: InputSpec { name: format!("v{number}"), ty, default }, if_null: BTreeSet::new() }
}

/// `IsVariableUsageAllowed`, and the rule for `@oneOf`.
fn is_allowed(variable: &Variable, position: Position<'_>) -> bool {
    let InputSpec { ty, default, .. } = &variable.definition;
    if position.is_one_of && !ty.is_non_null() {
        return false;
    }
    if position.ty.is_non_null() && !ty.is_non_null() {
        let has_default = default.as_ref().is_some_and(|value| *value != InputValue::Null);
        return (has_default || position.has_default) && is_compatible(ty, position.ty.nullable());
    }
    is_compatible(ty, position.ty)
}
/// `AreTypesCompatible`
fn is_compatible(variable: &TypeRef, location: &TypeRef) -> bool {
    match (variable, location) {
        (TypeRef::NonNull(variable), TypeRef::NonNull(location)) => is_compatible(variable, location),
        (_, TypeRef::NonNull(_)) => false,
        (TypeRef::NonNull(variable), location) => is_compatible(variable, location),
        (TypeRef::List(variable), TypeRef::List(location)) => is_compatible(variable, location),
        (TypeRef::Named(variable), TypeRef::Named(location)) => variable == location,
        _ => false,
    }
}
