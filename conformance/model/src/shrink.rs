//! Makes a failing case smaller.
//!
//! The shrinker works on the case and not on the random draws. An *edit* removes or simplifies one thing, such as
//! a selection, a resolver or a type. [`repair`] then removes everything that refers to what is gone, and a
//! result that is not valid, or not smaller, is skipped. Larger parts come first, in the order that the design
//! gives: the operation, the behaviours, the world, the schema.
use std::collections::BTreeSet;

use serde_json::Value as JsonValue;

use crate::case::{
    Behaviour, Case, Condition, Denies, FieldSelection, InputSpec, InputValue, ObjectId, Requirement, SchemaSpec,
    Selection, Timing, TypeKind, TypeRef, WorldValue, QUERY, SUBSCRIPTION,
};
use crate::gen::used_variables;
use crate::{scalars, validity};

/// Searches for a smaller case that still fails. `proptest` drives it through [`crate::gen::CaseTree`].
pub struct Shrinker {
    /// The smallest case that is known to fail.
    best: Case,
    /// The case that is being tried.
    trying: Option<Case>,
    /// The edit to try next.
    position: usize,
    /// Whether an edit has worked since the first one was tried.
    has_progressed: bool,
}
impl Shrinker {
    /// Starts with a case.
    pub fn new(case: Case) -> Self {
        Self { best: case, trying: None, position: 0, has_progressed: false }
    }
    /// The case to try now.
    pub fn current(&self) -> &Case {
        self.trying.as_ref().unwrap_or(&self.best)
    }
    /// The current case failed. Goes on with a smaller one, if there is any.
    pub fn simplify(&mut self) -> bool {
        if let Some(smaller) = self.trying.take() {
            self.best = smaller;
            self.has_progressed = true;
            // What the edit removed made room for the next one at the same position.
            self.position -= 1;
        }
        self.advance()
    }
    /// The current case did not fail. Goes back, and on with another one, if there is any.
    pub fn complicate(&mut self) -> bool {
        self.trying = None;
        self.advance()
    }
    fn advance(&mut self) -> bool {
        loop {
            let mut case = self.best.clone();
            let is_edited = edit(&mut case, self.position);
            self.position += 1;
            if is_edited {
                repair(&mut case);
                if size(&case) < size(&self.best) && validity::check(&case).is_ok() {
                    self.trying = Some(case);
                    return true;
                }
            } else if std::mem::take(&mut self.has_progressed) {
                self.position = 0;
            } else {
                return false;
            }
        }
    }
}
fn size(case: &Case) -> usize {
    serde_json::to_string(case).expect("a case is always serializable").len()
}

/// Counts down to the edit that should be applied.
struct Countdown(Option<usize>);
impl Countdown {
    /// Whether this is the one.
    fn hits(&mut self) -> bool {
        self.0 = match self.0 {
            Some(0) => {
                self.0 = None;
                return true;
            }
            left => left.map(|left| left - 1),
        };
        false
    }
    fn is_done(&self) -> bool {
        self.0.is_none()
    }
    /// Removes one item, if it is its turn. At least `keep` items are left.
    fn remove_one<T>(&mut self, items: &mut Vec<T>, keep: usize) {
        if items.len() > keep {
            if let Some(index) = (0..items.len()).find(|_| self.hits()) {
                items.remove(index);
            }
        }
    }
    /// Removes all items, if there are several and it is their turn.
    fn remove_all<T>(&mut self, items: &mut Vec<T>) {
        if items.len() > 1 && self.hits() {
            items.clear();
        }
    }
    fn clear<T>(&mut self, value: &mut Option<T>) {
        if value.is_some() && self.hits() {
            *value = None;
        }
    }
    fn replace<T: PartialEq>(&mut self, value: &mut T, simple: T) {
        if *value != simple && self.hits() {
            *value = simple;
        }
    }
}

/// Applies the edit with this number. False if there are not so many.
fn edit(case: &mut Case, number: usize) -> bool {
    let mut countdown = Countdown(Some(number));
    let steps: [fn(&mut Case, &mut Countdown); 5] =
        [edit_structure, edit_behaviours, edit_details, edit_world, edit_schema];
    for step in steps {
        step(case, &mut countdown);
        if countdown.is_done() {
            return true;
        }
    }
    false
}

/// All selection sets that are written in the document, the outer ones first.
fn for_each_set(case: &mut Case, visit: &mut impl FnMut(&mut Vec<Selection>)) {
    fn walk(selections: &mut Vec<Selection>, visit: &mut impl FnMut(&mut Vec<Selection>)) {
        visit(selections);
        for selection in selections {
            match selection {
                Selection::Field(FieldSelection { selections, .. }) | Selection::Inline { selections, .. } => {
                    walk(selections, visit);
                }
                Selection::Spread { .. } => {}
            }
        }
    }
    case.operation.operations.iter_mut().for_each(|operation| walk(&mut operation.selections, visit));
    case.operation.fragments.iter_mut().for_each(|fragment| walk(&mut fragment.selections, visit));
    for requires in requirements(case) {
        walk(&mut requires.object, visit);
        walk(&mut requires.query, visit);
    }
}

fn requirements(case: &mut Case) -> impl Iterator<Item = &mut Requirement> {
    let resolvers = case.resolvers.iter_mut().map(|resolver| &mut resolver.requires);
    resolvers.chain(case.checkers.iter_mut().map(|checker| &mut checker.requires))
}

fn typename() -> Selection {
    let (arguments, conditions, selections) = Default::default();
    Selection::Field(FieldSelection { alias: None, name: "__typename".into(), arguments, conditions, selections })
}

fn edit_structure(case: &mut Case, countdown: &mut Countdown) {
    if case.operation.operations.len() > 1 && countdown.hits() {
        let selected = case.operation.operation_name.clone();
        case.operation.operations.retain(|operation| operation.name == selected);
    }
    countdown.remove_one(&mut case.operation.fragments, 0);
    for_each_set(case, &mut |selections| countdown.remove_one(selections, 0));
    let fragments = case.operation.fragments.clone();
    for_each_set(case, &mut |selections| {
        let mut index = 0;
        while index < selections.len() {
            match &selections[index] {
                // The selections take the place of the fragment.
                Selection::Inline { selections: inner, .. } if countdown.hits() => {
                    let inner = inner.clone();
                    selections.splice(index..=index, inner);
                }
                Selection::Spread { fragment, conditions } if countdown.hits() => {
                    if let Some(found) = fragments.iter().find(|found| found.name == *fragment) {
                        let (on, conditions) = (Some(found.on.clone()), conditions.clone());
                        selections[index] = Selection::Inline { on, conditions, selections: found.selections.clone() };
                    }
                }
                // `__typename` is the smallest selection that every type has.
                Selection::Field(field) if !field.selections.is_empty() && countdown.hits() => {
                    selections[index] = typename();
                }
                // The selections below a field of the same type take its place.
                Selection::Field(field) if !field.selections.is_empty() && countdown.hits() => {
                    let inner = field.selections.clone();
                    selections.splice(index..=index, inner);
                }
                _ => {}
            }
            index += 1;
        }
    });
}

fn edit_behaviours(case: &mut Case, countdown: &mut Countdown) {
    countdown.remove_all(&mut case.resolvers);
    countdown.remove_all(&mut case.data);
    countdown.remove_all(&mut case.checkers);
    countdown.remove_all(&mut case.nodes);
    countdown.replace(&mut case.is_by_reference, false);
    countdown.remove_one(&mut case.checkers, 0);
    countdown.remove_one(&mut case.nodes, 0);
    requirements(case).for_each(|requires| countdown.replace(requires, Requirement::default()));
    for node in &mut case.nodes {
        countdown.remove_one(&mut node.missing, 0);
        countdown.replace(&mut node.timing, Timing::Ready);
        countdown.replace(&mut node.is_batching, false);
        countdown.replace(&mut node.is_selective, false);
    }
    for checker in &mut case.checkers {
        countdown.replace(&mut checker.timing, Timing::Ready);
        countdown.replace(&mut checker.is_for_clients_only, false);
        if checker.denies == Denies::Some {
            countdown.replace(&mut checker.denies, Denies::Nothing);
            countdown.replace(&mut checker.denies, Denies::Everything);
        }
    }
    for resolver in &mut case.resolvers {
        countdown.replace(&mut resolver.is_batching, false);
        countdown.replace(&mut resolver.is_selective, false);
    }
    countdown.remove_one(&mut case.events, 0);
    countdown.remove_one(&mut case.resolvers, 0);
    countdown.remove_one(&mut case.data, 0);
    let resolvers = case.resolvers.iter_mut().map(|resolver| (&mut resolver.result, &mut resolver.timing));
    let data = case.data.iter_mut().map(|data| (&mut data.result, &mut data.timing));
    let events = case.events.iter_mut().map(|event| (&mut event.result, &mut event.timing));
    for (result, timing) in resolvers.chain(data).chain(events) {
        countdown.replace(timing, Timing::Ready);
        match result {
            Behaviour::World => {}
            Behaviour::Null => countdown.replace(result, Behaviour::World),
            Behaviour::Fail(message) if !message.is_empty() => {
                countdown.replace(message, String::new());
                countdown.replace(result, Behaviour::World);
            }
            Behaviour::Digest | Behaviour::Fail(_) | Behaviour::NullItem(_) | Behaviour::Raw { .. } => {
                countdown.replace(result, Behaviour::Null);
                countdown.replace(result, Behaviour::World);
            }
        }
    }
}

fn edit_details(case: &mut Case, countdown: &mut Countdown) {
    for_each_set(case, &mut |selections| {
        for selection in selections {
            match selection {
                Selection::Field(field) => {
                    edit_conditions(&mut field.conditions, countdown);
                    countdown.clear(&mut field.alias);
                    countdown.remove_one(&mut field.arguments, 0);
                    field.arguments.iter_mut().for_each(|(_, value)| edit_input(value, countdown));
                }
                Selection::Spread { conditions, .. } => edit_conditions(conditions, countdown),
                Selection::Inline { on, conditions, .. } => {
                    edit_conditions(conditions, countdown);
                    countdown.clear(on);
                }
            }
        }
    });
    for operation in &mut case.operation.operations {
        for variable in &mut operation.variables {
            edit_default(variable, countdown);
            if variable.ty.is_non_null() && countdown.hits() {
                variable.ty = variable.ty.nullable().clone();
            }
        }
    }
    if let [only] = &mut case.operation.operations[..] {
        if only.name.is_some() && countdown.hits() {
            only.name = None;
            case.operation.operation_name = None;
        }
        countdown.clear(&mut case.operation.operation_name);
    }
    let names: Vec<_> = case.variables.keys().cloned().collect();
    if let Some(name) = names.into_iter().find(|_| countdown.hits()) {
        case.variables.shift_remove(&name);
    }
    case.variables.values_mut().for_each(|value| edit_json(value, countdown));
}
fn edit_conditions(conditions: &mut Vec<Condition>, countdown: &mut Countdown) {
    countdown.remove_one(conditions, 0);
    for condition in conditions {
        countdown.replace(&mut condition.value, InputValue::Boolean(true));
        countdown.replace(&mut condition.value, InputValue::Boolean(false));
    }
}
fn edit_default(input: &mut InputSpec, countdown: &mut Countdown) {
    countdown.clear(&mut input.default);
    input.default.iter_mut().for_each(|default| edit_input(default, countdown));
}
fn edit_input(value: &mut InputValue, countdown: &mut Countdown) {
    match value {
        InputValue::List(items) => {
            countdown.remove_one(items, 0);
            items.iter_mut().for_each(|item| edit_input(item, countdown));
        }
        InputValue::Object(fields) => {
            countdown.remove_one(fields, 0);
            fields.iter_mut().for_each(|(_, value)| edit_input(value, countdown));
        }
        InputValue::Int(number) => countdown.replace(number, 0),
        InputValue::String(text) => countdown.replace(text, String::new()),
        InputValue::Variable(_) => countdown.replace(value, InputValue::Null),
        InputValue::Number(text) => countdown.replace(text, "0".to_owned()),
        _ => {}
    }
}
fn edit_json(value: &mut JsonValue, countdown: &mut Countdown) {
    match value {
        JsonValue::Null | JsonValue::Bool(_) => {}
        JsonValue::Number(_) => countdown.replace(value, 0.into()),
        JsonValue::String(text) => countdown.replace(text, String::new()),
        JsonValue::Array(items) => {
            countdown.remove_one(items, 0);
            items.iter_mut().for_each(|item| edit_json(item, countdown));
        }
        JsonValue::Object(fields) => {
            let names: Vec<_> = fields.keys().cloned().collect();
            if let Some(name) = names.into_iter().find(|_| countdown.hits()) {
                fields.shift_remove(&name);
            }
            fields.values_mut().for_each(|value| edit_json(value, countdown));
        }
    }
}

fn edit_world(case: &mut Case, countdown: &mut Countdown) {
    countdown.remove_one(&mut case.world.objects, 1);
    for object in &mut case.world.objects {
        object.fields.values_mut().for_each(|value| edit_world_value(value, countdown));
    }
    case.events.iter_mut().for_each(|event| edit_world_value(&mut event.value, countdown));
}
fn edit_world_value(value: &mut WorldValue, countdown: &mut Countdown) {
    countdown.replace(value, WorldValue::Null);
    match value {
        WorldValue::List(items) => {
            countdown.remove_one(items, 0);
            items.iter_mut().for_each(|item| edit_world_value(item, countdown));
        }
        WorldValue::Scalar(value) => edit_json(value, countdown),
        WorldValue::Null | WorldValue::Object(_) => {}
    }
}

fn edit_schema(case: &mut Case, countdown: &mut Countdown) {
    countdown.remove_one(&mut case.schema.types, 1);
    for ty in &mut case.schema.types {
        match &mut ty.kind {
            TypeKind::Object { implements, fields } | TypeKind::Interface { implements, fields } => {
                countdown.remove_one(implements, 0);
                countdown.remove_one(fields, 1);
                for field in fields {
                    if let TypeRef::NonNull(nullable) = &field.ty {
                        let nullable = (**nullable).clone();
                        countdown.replace(&mut field.ty, nullable);
                    }
                    countdown.remove_one(&mut field.arguments, 0);
                    field.arguments.iter_mut().for_each(|argument| edit_default(argument, countdown));
                }
            }
            TypeKind::Union { members } => countdown.remove_one(members, 1),
            TypeKind::Enum { values } => countdown.remove_one(values, 1),
            TypeKind::Input { fields, .. } => {
                countdown.remove_one(fields, 1);
                fields.iter_mut().for_each(|field| edit_default(field, countdown));
            }
        }
    }
}

/// Removes whatever refers to something that is not there, until nothing does.
pub fn repair(case: &mut Case) {
    loop {
        let before = case.clone();
        repair_schema(&mut case.schema);
        repair_world(case);
        repair_behaviours(case);
        repair_operation(case);
        if *case == before {
            return;
        }
    }
}

fn repair_schema(schema: &mut SchemaSpec) {
    let known: BTreeSet<_> = schema.types.iter().map(|ty| ty.name.clone()).collect();
    let is_known = |name: &str| known.contains(name) || scalars::is_scalar(name);
    for ty in &mut schema.types {
        match &mut ty.kind {
            TypeKind::Object { implements, fields } | TypeKind::Interface { implements, fields } => {
                implements.retain(|name| is_known(name));
                fields.retain(|field| is_known(field.ty.name()));
                for field in fields {
                    field.arguments.retain(|argument| is_known(argument.ty.name()));
                }
            }
            TypeKind::Union { members } => members.retain(|name| is_known(name)),
            TypeKind::Input { fields, .. } => fields.retain(|field| is_known(field.ty.name())),
            TypeKind::Enum { .. } => {}
        }
    }
    schema.types.retain(|ty| match &ty.kind {
        TypeKind::Object { fields, .. } | TypeKind::Interface { fields, .. } => !fields.is_empty(),
        TypeKind::Union { members } => !members.is_empty(),
        TypeKind::Enum { values } => !values.is_empty(),
        TypeKind::Input { fields, .. } => !fields.is_empty(),
    });
}

fn repair_world(case: &mut Case) {
    let schema = &case.schema;
    case.world.objects.retain(|object| schema.is_object(&object.id.type_name));
    let ids: Vec<_> = case.world.objects.iter().map(|object| object.id.clone()).collect();
    for object in &mut case.world.objects {
        let type_name = &object.id.type_name;
        object.fields.retain(|name, _| schema.field(type_name, name).is_some());
        for (name, value) in &mut object.fields {
            let ty = &schema.field(type_name, name).expect("the others are gone").ty;
            repair_references(schema, &ids, ty.name(), value);
        }
    }
    match schema.fields(SUBSCRIPTION).first() {
        Some(field) => {
            let values = case.events.iter_mut().map(|event| &mut event.value);
            values.for_each(|value| repair_references(schema, &ids, field.ty.name(), value));
        }
        None => case.events.clear(),
    }
}
/// Another object takes the place of one that is gone.
fn repair_references(schema: &SchemaSpec, ids: &[ObjectId], type_name: &str, value: &mut WorldValue) {
    match value {
        WorldValue::List(items) => {
            items.iter_mut().for_each(|item| repair_references(schema, ids, type_name, item));
        }
        WorldValue::Object(id) if !ids.contains(id) || !schema.is_possible(type_name, &id.type_name) => {
            let mut others = ids.iter().filter(|id| schema.is_possible(type_name, &id.type_name));
            *value = others.next().map_or(WorldValue::Null, |id| WorldValue::Object(id.clone()));
        }
        _ => {}
    }
}

fn repair_behaviours(case: &mut Case) {
    let schema = &case.schema;
    let is_field =
        |type_name: &str, field: &str| schema.is_object(type_name) && schema.field(type_name, field).is_some();
    case.resolvers.retain(|resolver| {
        resolver.coordinate.split_once('.').is_some_and(|(type_name, field)| is_field(type_name, field))
    });
    case.nodes.retain(|node| is_field(&node.type_name, "id"));
    case.checkers.retain(|checker| match checker.on.split_once('.') {
        Some((type_name, field)) => is_field(type_name, field),
        None => schema.is_object(&checker.on),
    });
    let fragments = BTreeSet::new();
    let resolvers = case.resolvers.iter_mut().map(|resolver| (&resolver.coordinate, &mut resolver.requires));
    for (on, requires) in resolvers.chain(case.checkers.iter_mut().map(|checker| (&checker.on, &mut checker.requires)))
    {
        repair_selections(schema, &fragments, on.split('.').next().unwrap_or_default(), &mut requires.object);
        repair_selections(schema, &fragments, QUERY, &mut requires.query);
        let used = [&requires.object, &requires.query].into_iter().flat_map(|set| used_variables(set, &[]));
        let used: BTreeSet<_> = used.collect();
        requires.variables.retain(|variable| used.contains(&variable.name));
    }
    let mut data = std::mem::take(&mut case.data);
    data.retain(|data| {
        let type_name = &data.object.type_name;
        case.world.object(&data.object).is_some()
            && case.schema.field(type_name, &data.field).is_some()
            && !case.has_resolver(type_name, &data.field)
    });
    case.data = data;
}

fn repair_operation(case: &mut Case) {
    let Case { schema, operation: document, .. } = case;
    let names: BTreeSet<_> = document.fragments.iter().map(|fragment| fragment.name.clone()).collect();
    for operation in &mut document.operations {
        repair_selections(schema, &names, operation.kind.type_name(), &mut operation.selections);
    }
    for fragment in &mut document.fragments {
        repair_selections(schema, &names, &fragment.on, &mut fragment.selections);
    }
    document.fragments.retain(|fragment| schema.is_composite(&fragment.on) && !fragment.selections.is_empty());
    document.operations.retain(|operation| !operation.selections.is_empty());

    let mut spread = BTreeSet::new();
    let mut collect = |selections: &mut Vec<Selection>| {
        spread.extend(selections.iter().filter_map(|selection| match selection {
            Selection::Spread { fragment, .. } => Some(fragment.clone()),
            _ => None,
        }));
    };
    for_each_set(case, &mut collect);
    let document = &mut case.operation;
    document.fragments.retain(|fragment| spread.contains(&fragment.name));
    let mut defined = BTreeSet::new();
    for operation in &mut document.operations {
        let used = used_variables(&operation.selections, &document.fragments);
        operation.variables.retain(|variable| used.contains(&variable.name));
        defined.extend(operation.variables.iter().map(|variable| variable.name.clone()));
    }
    case.variables.retain(|name, _| defined.contains(name));
}
fn repair_selections(schema: &SchemaSpec, fragments: &BTreeSet<String>, parent: &str, selections: &mut Vec<Selection>) {
    selections.retain_mut(|selection| match selection {
        Selection::Field(field) if field.name == "__typename" => true,
        Selection::Field(field) => {
            let Some(definition) = schema.field(parent, &field.name) else { return false };
            field.arguments.retain(|(name, _)| definition.arguments.iter().any(|argument| argument.name == *name));
            repair_selections(schema, fragments, definition.ty.name(), &mut field.selections);
            !field.selections.is_empty() || !schema.is_composite(definition.ty.name())
        }
        Selection::Spread { fragment, .. } => fragments.contains(fragment),
        Selection::Inline { on, selections, .. } => {
            let on = on.as_deref().unwrap_or(parent);
            repair_selections(schema, fragments, on, selections);
            schema.is_composite(on) && !selections.is_empty()
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::GenConfig;

    /// Shrinks as `proptest` does.
    fn shrink(case: Case, fails: impl Fn(&Case) -> bool) -> Case {
        let mut shrinker = Shrinker::new(case);
        let mut goes_on = shrinker.simplify();
        while goes_on {
            goes_on = if fails(shrinker.current()) { shrinker.simplify() } else { shrinker.complicate() };
        }
        shrinker.best
    }

    #[test]
    fn shrinks_to_what_matters() {
        let config = GenConfig { schemas: vec!["star_wars", "mixed"], ..GenConfig::default() };
        let mut sizes = Vec::new();
        for seed in 0..300 {
            // A "bug" that needs a list of characters below a fragment.
            let fails = |case: &Case| {
                let document = case.operation.to_document();
                document.contains("allCharacters(") && document.contains("... on ") && !case.resolvers.is_empty()
            };
            let case = config.generate(seed);
            if !fails(&case) {
                continue;
            }
            let smallest = shrink(case, fails);
            assert!(fails(&smallest));
            validity::check(&smallest).unwrap();
            assert_eq!(1, smallest.resolvers.len());
            assert!(smallest.data.is_empty());
            // The type with the resolver and the way to the list.
            assert!(smallest.schema.types.len() <= 5, "{}", smallest.schema.to_sdl());
            sizes.push(smallest.operation.to_document().lines().count());
        }
        assert!(sizes.len() >= 5 && sizes.iter().all(|lines| *lines <= 12), "{sizes:?}");
    }

    #[test]
    fn every_step_is_valid_and_smaller() {
        for seed in 0..60 {
            let subscription_weight = if seed < 40 { 0.0 } else { 1.0 };
            let case = GenConfig { subscription_weight, ..GenConfig::default() }.generate(seed);
            let mut shrinker = Shrinker::new(case);
            let mut last = usize::MAX;
            let mut steps = 0;
            // Everything fails, so each step must go down until hardly anything is left.
            while shrinker.simplify() {
                validity::check(shrinker.current()).unwrap();
                let now = size(shrinker.current());
                assert!(now < last);
                last = now;
                steps += 1;
            }
            assert!(steps < 1000 && last < 800, "{steps} steps to {}", shrinker.current().to_json());
        }
    }
}
