//! Whether a case makes sense: its schema and document are valid, and its data conforms to the schema. The
//! generator must only make such cases, and the shrinker drops the others.
//!
//! `apollo-compiler` judges the schema and the document. It does not know `@oneOf` or the scalars of CortenQL, so
//! the rules for their literals are here.
use std::collections::{BTreeMap, BTreeSet};

use apollo_compiler::ast::{self, Document};
use apollo_compiler::diagnostic::Diagnostic;
use apollo_compiler::validation::{DiagnosticData, DiagnosticList};
use apollo_compiler::{ExecutableDocument, Schema};

use crate::case::{is_root, ObjectId, OperationDefinition, OperationSpec, ResolverSpec, MUTATION, QUERY, SUBSCRIPTION};
use crate::case::{Behaviour, Case, InputSpec, InputValue, SchemaSpec, Selection, TypeKind, TypeRef, WorldValue};
use crate::case::{DataSpec, FieldSpec, RequiredVariable, Requirement, VariableSource};
use crate::gen::exclusion::{NULL_FOR_ONE_OF, SHAPE_OF_TYPENAME, VARIABLE_IN_LIST_OF_JSON};
use crate::scalars;

/// Says what is wrong with the case.
pub fn check(case: &Case) -> Result<(), String> {
    check_document(&case.schema, &case.operation.to_document())?;
    if case.operation.selected().is_none() {
        return Err("no operation is selected".into());
    }
    let info: Vec<_> = case.schema.fields("PageInfo").iter().map(|f| format!("{}: {}", f.name, f.ty)).collect();
    let relay = ["hasNextPage: Boolean!", "hasPreviousPage: Boolean!", "startCursor: String", "endCursor: String"];
    if case.schema.get("PageInfo").is_some() && (info.len() != 4 || !relay.iter().all(|f| info.iter().any(|i| i == f)))
    {
        return Err("the engine wants the PageInfo of Relay".into());
    }
    check_world(case)?;
    check_behaviours(case)?;
    check_events(case)?;
    check_nodes(case)?;
    let resolvers = case.resolvers.iter().map(|resolver| (&resolver.coordinate, &resolver.requires));
    let mut all = resolvers.chain(case.checkers.iter().map(|checker| (&checker.on, &checker.requires)));
    all.try_for_each(|(on, requires)| check_requirement(case, on, requires))?;
    check_cycles(case)
}

fn check_nodes(case: &Case) -> Result<(), String> {
    for node in &case.nodes {
        let is_id = |field: &FieldSpec| field.ty.to_string() == "ID!" && field.arguments.is_empty();
        let has_id = case.schema.field(&node.type_name, "id").is_some_and(is_id);
        if !case.schema.is_possible("Node", &node.type_name) || !has_id || case.has_resolver(&node.type_name, "id") {
            return Err(format!("{} cannot be a node", node.type_name));
        }
        for object in case.world.objects.iter().filter(|object| object.id.type_name == node.type_name) {
            if object.fields.get("id") != Some(&WorldValue::Scalar(object.id.id.as_str().into())) {
                return Err(format!("{} has another id", object.id));
            }
        }
    }
    let is_id = |data: &&DataSpec| data.field == "id" && case.node(&data.object.type_name).is_some();
    case.data.iter().find(is_id).map_or(Ok(()), |data| Err(format!("{} behaves differently", data.object)))
}

/// Fails if a field can require itself, through any of the types that an object can have.
fn check_cycles(case: &Case) -> Result<(), String> {
    fn add(schema: &SchemaSpec, parent: &str, selections: &[Selection], needs: &mut BTreeSet<String>) {
        for selection in selections {
            match selection {
                Selection::Field(field) => {
                    let possible = schema.possible_types(parent);
                    needs.extend(possible.iter().map(|object| format!("{object}.{}", field.name)));
                    if let Some(definition) = schema.field(parent, &field.name) {
                        add(schema, definition.ty.name(), &field.selections, needs);
                    }
                }
                Selection::Inline { on, selections, .. } => {
                    add(schema, on.as_deref().unwrap_or(parent), selections, needs);
                }
                Selection::Spread { .. } => {}
            }
        }
    }
    let resolvers = case.resolvers.iter().map(|resolver| (&resolver.coordinate, &resolver.requires));
    let checkers = case.checkers.iter().map(|checker| (&checker.on, &checker.requires));
    let mut open: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for (on, requires) in resolvers.chain(checkers) {
        let needs = open.entry(on).or_default();
        add(&case.schema, on.split('.').next().unwrap_or(on), &requires.object, needs);
        add(&case.schema, QUERY, &requires.query, needs);
    }
    // Takes away what needs nothing that is left, until nothing changes.
    loop {
        let left: BTreeSet<_> = open.keys().map(|on| (*on).to_owned()).collect();
        open.retain(|_, needs| !needs.is_disjoint(&left));
        if open.len() == left.len() {
            return match open.keys().next() {
                Some(on) => Err(format!("{on} is in a cycle of requirements")),
                None => Ok(()),
            };
        }
    }
}

/// Checks required selections as part of an operation.
fn check_requirement(case: &Case, on: &str, requires: &Requirement) -> Result<(), String> {
    if requires.is_empty() {
        return if requires.variables.is_empty() { Ok(()) } else { Err(format!("{on} has unused variables")) };
    }
    let (type_name, field) = on.split_once('.').unwrap_or((on, ""));
    if type_name == MUTATION && !requires.object.is_empty() {
        return Err("a mutation must not require anything of its object".into());
    }
    // Upstream: `QueryPlanFactory.buildFromSelections` does not support an empty subquery.
    let stays = |selection: &Selection| match selection {
        Selection::Field(field) => field.conditions.is_empty() && field.selections.is_empty(),
        _ => false,
    };
    if type_name == MUTATION && !requires.query.iter().any(stays) {
        return Err("a subquery must have a leaf that is never left out".into());
    }
    let arguments = case.schema.field(type_name, field).map_or(&[][..], |field| &field.arguments);
    for RequiredVariable { name, ty, from } in &requires.variables {
        let fits = |source: &TypeRef| source == ty || *source == ty.clone().non_null();
        let is_there = match from {
            VariableSource::Argument(name) => arguments.iter().any(|input| input.name == *name && fits(&input.ty)),
            VariableSource::Object(key) => requires.object.iter().any(|selection| match selection {
                Selection::Field(field) => {
                    let definition = case.schema.field(type_name, &field.name);
                    let has_type = definition.is_some_and(|definition| fits(&definition.ty));
                    field.key() == key && has_type && field.arguments.is_empty() && field.conditions.is_empty()
                }
                _ => false,
            }),
        };
        if !is_there {
            return Err(format!("${name} of {on} comes from nowhere"));
        }
    }
    let mut schema = case.schema.clone();
    for ty in &mut schema.types {
        if let (QUERY, TypeKind::Object { fields, .. }) = (ty.name.as_str(), &mut ty.kind) {
            for (name, ty) in [("the_object", type_name), ("the_query", QUERY)] {
                fields.push(FieldSpec { name: name.into(), arguments: Vec::new(), ty: TypeRef::named(ty) });
            }
        }
    }
    let variables: Vec<_> =
        requires.variables.iter().map(|variable| format!("${}: {}", variable.name, variable.ty)).collect();
    let variables = if variables.is_empty() { String::new() } else { format!("({})", variables.join(", ")) };
    let set = |name: &str, selections: &[Selection]| match selections {
        [] => String::new(),
        selections => format!("{name} {{\n{}}}\n", OperationSpec::print(selections)),
    };
    let sets = set("the_object", &requires.object) + &set("the_query", &requires.query);
    check_document(&schema, &format!("query{variables} {{\n{sets}}}"))
        .map_err(|problem| format!("{on} requires: {problem}"))
}

/// Says what is wrong with a document for the schema.
pub fn check_document(schema: &SchemaSpec, document: &str) -> Result<(), String> {
    let sdl = sdl_for_apollo(schema);
    let parsed =
        Schema::parse_and_validate(&sdl, "schema.graphqls").map_err(|e| format!("{}\n{sdl}", messages(&e.errors)))?;
    let judge = |document: &str| {
        ExecutableDocument::parse_and_validate(&parsed, document, "operation.graphql").map(|_| ()).map_err(|e| e.errors)
    };
    judge(document).map_err(|errors| {
        let is_typename = without_typename_keys(document).is_some_and(|document| judge(&document).is_ok());
        // The list can also be a `[JSON]`, which the message does not say.
        let is_in_json = errors
            .iter()
            .all(|error| error.to_json().message.ends_with("cannot be used for a list item of type `JSON`"));
        let feature = match (is_typename, is_in_json) {
            (true, _) => SHAPE_OF_TYPENAME,
            (false, true) => VARIABLE_IN_LIST_OF_JSON,
            (false, false) => "",
        };
        format!("{}\n{feature}\n{document}", messages(&errors))
    })?;
    // The document can be parsed, or it would not be valid.
    let document = Document::parse(document, "operation.graphql").map_err(|e| messages(&e.errors))?;
    let spec = OperationSpec::from_ast(&document);
    spec.operations.iter().try_for_each(|operation| check_literals(schema, &spec, operation))
}

/// The document with all `__typename` under their own name. If that makes it valid, only their keys were wrong.
fn without_typename_keys(document: &str) -> Option<String> {
    fn rename(selections: &mut [ast::Selection]) {
        for selection in selections {
            match selection {
                ast::Selection::Field(field) if field.name == "__typename" => field.make_mut().alias = None,
                ast::Selection::Field(field) => rename(&mut field.make_mut().selection_set),
                ast::Selection::InlineFragment(fragment) => rename(&mut fragment.make_mut().selection_set),
                ast::Selection::FragmentSpread(_) => {}
            }
        }
    }
    let mut document = Document::parse(document, "operation.graphql").ok()?;
    for definition in &mut document.definitions {
        match definition {
            ast::Definition::OperationDefinition(operation) => rename(&mut operation.make_mut().selection_set),
            ast::Definition::FragmentDefinition(fragment) => rename(&mut fragment.make_mut().selection_set),
            _ => {}
        }
    }
    Some(document.to_string())
}

/// The errors of `apollo-compiler`. Its own way to print them shows the source, and panics for some text that is not
/// ASCII.
pub fn messages(errors: &DiagnosticList) -> String {
    let message = |error: Diagnostic<'_, DiagnosticData>| {
        let error = error.to_json();
        let at = error.locations.first().map(|at| format!(" at {}:{}", at.line, at.column));
        error.message + &at.unwrap_or_default()
    };
    errors.iter().map(message).collect::<Vec<_>>().join("\n")
}

/// The schema with what `apollo-compiler` does not know, and the engine does.
pub fn sdl_for_apollo(schema: &SchemaSpec) -> String {
    let scalars: String = scalars::CORTENQL.iter().map(|name| format!("scalar {name}\n")).collect();
    schema.to_sdl() + "directive @oneOf on INPUT_OBJECT\n" + &scalars
}

fn check_world(case: &Case) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for object in &case.world.objects {
        let fields = case.schema.fields(&object.id.type_name);
        if !case.schema.is_object(&object.id.type_name) || !ids.insert(&object.id) {
            return Err(format!("{} is not one object of the schema", object.id));
        }
        if fields.len() != object.fields.len() {
            return Err(format!("{} does not have exactly the fields of its type", object.id));
        }
        for field in fields {
            let value = object.fields.get(&field.name);
            if !value.is_some_and(|value| conforms(case, &field.ty, value)) {
                return Err(format!("{}.{} is {value:?} and not a {}", object.id, field.name, field.ty));
            }
        }
    }
    let roots = case.schema.objects().filter(|name| is_root(name));
    match roots.map(ObjectId::root).find(|root| !ids.contains(root)) {
        Some(missing) => Err(format!("there is no {missing}")),
        None => Ok(()),
    }
}
fn conforms(case: &Case, ty: &TypeRef, value: &WorldValue) -> bool {
    match (ty.nullable(), value) {
        (_, WorldValue::Null) => !ty.is_non_null(),
        (TypeRef::List(item), WorldValue::List(items)) => items.iter().all(|value| conforms(case, item, value)),
        (TypeRef::Named(name), WorldValue::Object(id)) => {
            case.schema.is_possible(name, &id.type_name) && case.world.object(id).is_some()
        }
        (TypeRef::Named(name), WorldValue::Scalar(value)) => match (name.as_str(), case.schema.get(name)) {
            // `String` converts almost everything, but the world has the right kind.
            ("String" | "ID", _) => value.is_string(),
            ("Boolean", _) => value.is_boolean(),
            (_, Some(TypeKind::Enum { values })) => values.iter().any(|name| value.as_str() == Some(name)),
            (name, None) => scalars::to_response(name, value).is_some(),
            _ => false,
        },
        _ => false,
    }
}

fn check_behaviours(case: &Case) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for resolver in &case.resolvers {
        let field = resolver.coordinate.split_once('.').and_then(|(ty, field)| {
            let is_object = case.schema.is_object(ty);
            case.schema.field(ty, field).filter(|_| is_object)
        });
        let Some(field) = field.filter(|_| seen.insert(&resolver.coordinate)) else {
            return Err(format!("{} is not one field of the schema", resolver.coordinate));
        };
        let (type_name, field_name) = resolver.coordinate.split_once('.').expect("it is a field");
        check_raw(case, &resolver.result, type_name, field_name)?;
        let is_text = matches!(field.ty.nullable(), TypeRef::Named(name) if name == "String" || name == "ID");
        if resolver.result == Behaviour::Digest && !is_text {
            return Err(format!("{} cannot have a digest", resolver.coordinate));
        }
    }
    let mut seen = BTreeSet::new();
    for data in &case.data {
        let type_name = &data.object.type_name;
        let is_known = case.world.object(&data.object).is_some() && case.schema.field(type_name, &data.field).is_some();
        check_raw(case, &data.result, type_name, &data.field)?;
        let is_plain = !case.has_resolver(type_name, &data.field) && data.result != Behaviour::Digest;
        if !is_known || !is_plain || !seen.insert((&data.object, &data.field)) {
            return Err(format!("{}.{} is not plain data", data.object, data.field));
        }
    }
    Ok(())
}

/// The type has one field, which has a resolver without anything special. The events are like values of that field.
fn check_events(case: &Case) -> Result<(), String> {
    if case.schema.get(SUBSCRIPTION).is_none() && case.events.is_empty() {
        return Ok(());
    }
    let [field] = case.schema.fields(SUBSCRIPTION) else { return Err("a subscription has one field".into()) };
    let is_simple = |resolver: &ResolverSpec| {
        resolver.requires.is_empty() && !resolver.is_batching && !resolver.is_selective && {
            matches!(resolver.result, Behaviour::World | Behaviour::Fail(_))
        }
    };
    if !case.resolver(SUBSCRIPTION, &field.name).is_some_and(is_simple) {
        return Err(format!("the resolver of {} gives no events", field.name));
    }
    let checker = case.checker(&format!("{SUBSCRIPTION}.{}", field.name));
    if checker.is_some_and(|checker| !checker.requires.is_empty()) || case.checker(SUBSCRIPTION).is_some() {
        return Err("a subscription has a checker that requires something".into());
    }
    case.events.iter().try_for_each(|event| {
        if !conforms(case, &field.ty, &event.value) || event.result == Behaviour::Digest {
            return Err(format!("{event:?} is no event of a {}", field.ty));
        }
        check_raw(case, &event.result, SUBSCRIPTION, &field.name)
    })
}

/// Nothing says what happens to a wrong value for an object type, which is not checked, or how a list is printed
/// as a `String`.
fn check_raw(case: &Case, behaviour: &Behaviour, type_name: &str, field: &str) -> Result<(), String> {
    let (Behaviour::Raw { at, value }, Some(field)) = (behaviour, case.schema.field(type_name, field)) else {
        return Ok(());
    };
    let mut ty = field.ty.nullable();
    for _ in at {
        let TypeRef::List(item) = ty else { return Err(format!("{behaviour:?} is too deep")) };
        ty = item.nullable();
    }
    fn is_flat(value: &WorldValue) -> bool {
        matches!(value, WorldValue::Scalar(value) if !value.is_array() && !value.is_object() && !value.is_null())
    }
    let is_defined = match ty {
        TypeRef::Named(name) if case.schema.is_object(name) => false,
        TypeRef::Named(name) if !case.schema.is_composite(name) => is_flat(value),
        _ => is_flat(value) || matches!(value, WorldValue::Object(id) if case.world.object(id).is_some()),
    };
    if is_defined {
        Ok(())
    } else {
        Err(format!("nothing defines {behaviour:?}"))
    }
}

/// A literal for a `@oneOf` input has exactly one field, which is not null, and neither is its variable. One for a
/// scalar can be parsed. `apollo-compiler` judges the rest, but not for the defaults of the schema.
fn check_literals(
    schema: &SchemaSpec,
    document: &OperationSpec,
    operation: &OperationDefinition,
) -> Result<(), String> {
    struct Walk<'a> {
        schema: &'a SchemaSpec,
        document: &'a OperationSpec,
        operation: &'a OperationDefinition,
        visited: BTreeSet<&'a str>,
    }
    impl<'a> Walk<'a> {
        fn selections(&mut self, parent: &str, selections: &'a [Selection]) -> Result<(), String> {
            for selection in selections {
                match selection {
                    Selection::Field(field) => {
                        let Some(definition) = self.schema.field(parent, &field.name) else { continue };
                        self.inputs(&definition.arguments, &field.arguments)?;
                        self.selections(definition.ty.name(), &field.selections)?;
                    }
                    Selection::Inline { on, selections, .. } => {
                        self.selections(on.as_deref().unwrap_or(parent), selections)?;
                    }
                    Selection::Spread { fragment, .. } => {
                        let document = self.document;
                        let Some(fragment) = document.fragment(fragment) else { continue };
                        if self.visited.insert(&fragment.name) {
                            self.selections(&fragment.on, &fragment.selections)?;
                        }
                    }
                }
            }
            Ok(())
        }
        fn inputs(&self, definitions: &[InputSpec], given: &[(String, InputValue)]) -> Result<(), String> {
            let is_missing = |input: &&InputSpec| {
                input.ty.is_non_null() && input.default.is_none() && !given.iter().any(|(name, _)| *name == input.name)
            };
            if let Some(input) = definitions.iter().find(is_missing) {
                return Err(format!("{} has no value", input.name));
            }
            given.iter().try_for_each(|(name, value)| {
                let definition = definitions.iter().find(|definition| definition.name == *name);
                let definition = definition.ok_or_else(|| format!("there is no {name} to give {value} to"))?;
                self.value(&definition.ty, value)
            })
        }
        fn value(&self, ty: &TypeRef, value: &InputValue) -> Result<(), String> {
            match (ty.nullable(), value) {
                (TypeRef::List(item), InputValue::List(items)) => {
                    items.iter().try_for_each(|value| self.value(item, value))
                }
                (TypeRef::List(item), single) => self.value(item, single),
                (ty, InputValue::Object(given)) if !scalars::is_scalar(ty.name()) => {
                    let Some(TypeKind::Input { one_of, fields }) = self.schema.get(ty.name()) else {
                        return Ok(());
                    };
                    let is_nullable = |name: &str| {
                        let mut variables = self.operation.variables.iter();
                        variables.any(|variable| variable.name == name && !variable.ty.is_non_null())
                    };
                    match &given[..] {
                        _ if !one_of => {}
                        [(_, InputValue::Variable(name))] if is_nullable(name) => {
                            return Err(format!("{value}: {NULL_FOR_ONE_OF}"));
                        }
                        [(_, InputValue::Null)] => return Err(format!("{value}: {NULL_FOR_ONE_OF}")),
                        [_] => {}
                        _ => return Err(format!("{value} does not have exactly one field")),
                    }
                    self.inputs(fields, given)
                }
                (_, InputValue::Null | InputValue::Variable(_)) => Ok(()),
                (ty, value) if scalars::is_scalar(ty.name()) => {
                    // `apollo-compiler` does not look for variables in the objects and lists of a scalar.
                    let mut missing = None;
                    value.variables(&mut |name| {
                        if !self.operation.variables.iter().any(|variable| variable.name == name) {
                            missing = Some(name.to_owned());
                        }
                    });
                    if let Some(name) = missing {
                        return Err(format!("the variable {name} is not defined"));
                    }
                    let literal = scalars::from_literal(ty.name(), value, &Default::default());
                    literal.map(|_| ()).ok_or_else(|| format!("{value} is not a {ty}"))
                }
                (ty, value) => match (self.schema.get(ty.name()), value) {
                    (Some(TypeKind::Enum { values }), InputValue::Enum(name)) if !values.contains(name) => {
                        Err(format!("{ty} has no {name}"))
                    }
                    _ => Ok(()),
                },
            }
        }
        fn defaults(&self, definitions: &[InputSpec]) -> Result<(), String> {
            let with_default = definitions.iter().filter_map(|input| Some((&input.ty, input.default.as_ref()?)));
            with_default.into_iter().try_for_each(|(ty, default)| self.value(ty, default))
        }
    }
    let mut walk = Walk { schema, document, operation, visited: BTreeSet::new() };
    walk.defaults(&operation.variables)?;
    for ty in &schema.types {
        if let TypeKind::Input { fields, .. } = &ty.kind {
            walk.defaults(fields)?;
        }
        schema.fields(&ty.name).iter().try_for_each(|field| walk.defaults(&field.arguments))?;
    }
    walk.selections(operation.kind.type_name(), &operation.selections)
}

/// Whether an object of the one type can also be of the other.
pub fn overlap(schema: &SchemaSpec, a: &str, b: &str) -> bool {
    schema.possible_types(a).into_iter().any(|object| schema.is_possible(b, object))
}
