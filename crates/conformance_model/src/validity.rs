//! Whether a case makes sense: its schema and document are valid, and its data conforms to the schema. The
//! generator must only make such cases, and the shrinker drops the others.
//!
//! `apollo-compiler` judges the schema and the document. It does not know `@oneOf`, so that rule is here.
use std::collections::BTreeSet;

use apollo_compiler::{ExecutableDocument, Schema};

use crate::case::{Behaviour, Case, InputSpec, InputValue, SchemaSpec, Selection, TypeKind, TypeRef, WorldValue};
use crate::case::{ObjectId, OperationDefinition, MUTATION, QUERY};

/// Says what is wrong with the case.
pub fn check(case: &Case) -> Result<(), String> {
    let sdl = case.schema.to_sdl() + "directive @oneOf on INPUT_OBJECT\n";
    let schema = Schema::parse_and_validate(&sdl, "schema.graphqls").map_err(|e| format!("{}\n{sdl}", e.errors))?;
    let document = case.operation.to_document();
    ExecutableDocument::parse_and_validate(&schema, &document, "operation.graphql")
        .map_err(|e| format!("{}\n{document}", e.errors))?;
    if case.operation.selected().is_none() {
        return Err("no operation is selected".into());
    }
    for operation in &case.operation.operations {
        check_one_of_literals(case, operation)?;
    }
    check_world(case)?;
    check_behaviours(case)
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
    let roots = [QUERY, MUTATION].into_iter().filter(|root| case.schema.get(root).is_some());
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
            ("Int", _) => value.as_i64().is_some_and(|value| i32::try_from(value).is_ok()),
            ("Float", _) => value.is_number(),
            ("String" | "ID", _) => value.is_string(),
            ("Boolean", _) => value.is_boolean(),
            (_, Some(TypeKind::Enum { values })) => values.iter().any(|name| value.as_str() == Some(name)),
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
        let is_text = matches!(field.ty.nullable(), TypeRef::Named(name) if name == "String" || name == "ID");
        if resolver.result == Behaviour::Digest && !is_text {
            return Err(format!("{} cannot have a digest", resolver.coordinate));
        }
    }
    let mut seen = BTreeSet::new();
    for data in &case.data {
        let type_name = &data.object.type_name;
        let is_known = case.world.object(&data.object).is_some() && case.schema.field(type_name, &data.field).is_some();
        let is_plain = !case.has_resolver(type_name, &data.field) && data.result != Behaviour::Digest;
        if !is_known || !is_plain || !seen.insert((&data.object, &data.field)) {
            return Err(format!("{}.{} is not plain data", data.object, data.field));
        }
    }
    Ok(())
}

/// A literal for a `@oneOf` input has exactly one field, which is not null, and neither is its variable.
fn check_one_of_literals(case: &Case, operation: &OperationDefinition) -> Result<(), String> {
    struct Walk<'a> {
        case: &'a Case,
        operation: &'a OperationDefinition,
        visited: BTreeSet<&'a str>,
    }
    impl<'a> Walk<'a> {
        fn selections(&mut self, parent: &str, selections: &'a [Selection]) -> Result<(), String> {
            for selection in selections {
                match selection {
                    Selection::Field(field) => {
                        let Some(definition) = self.case.schema.field(parent, &field.name) else { continue };
                        self.inputs(&definition.arguments, &field.arguments)?;
                        self.selections(definition.ty.name(), &field.selections)?;
                    }
                    Selection::Inline { on, selections, .. } => {
                        self.selections(on.as_deref().unwrap_or(parent), selections)?;
                    }
                    Selection::Spread { fragment, .. } => {
                        let case = self.case;
                        let Some(fragment) = case.operation.fragment(fragment) else { continue };
                        if self.visited.insert(&fragment.name) {
                            self.selections(&fragment.on, &fragment.selections)?;
                        }
                    }
                }
            }
            Ok(())
        }
        fn inputs(&self, definitions: &[InputSpec], given: &[(String, InputValue)]) -> Result<(), String> {
            given.iter().try_for_each(|(name, value)| {
                let definition = definitions.iter().find(|definition| definition.name == *name);
                definition.map_or(Ok(()), |definition| self.value(&definition.ty, value))
            })
        }
        fn value(&self, ty: &TypeRef, value: &InputValue) -> Result<(), String> {
            match (ty.nullable(), value) {
                (TypeRef::List(item), InputValue::List(items)) => {
                    items.iter().try_for_each(|value| self.value(item, value))
                }
                (TypeRef::List(item), single) => self.value(item, single),
                (ty, InputValue::Object(given)) => {
                    let Some(TypeKind::Input { one_of, fields }) = self.case.schema.get(ty.name()) else {
                        return Ok(());
                    };
                    let is_one = match &given[..] {
                        [(_, InputValue::Null)] => false,
                        [(_, InputValue::Variable(name))] => {
                            let mut variables = self.operation.variables.iter();
                            variables.any(|variable| variable.name == *name && variable.ty.is_non_null())
                        }
                        given => given.len() == 1,
                    };
                    if *one_of && !is_one {
                        return Err(format!("{value} does not have exactly one field"));
                    }
                    self.inputs(fields, given)
                }
                _ => Ok(()),
            }
        }
    }
    let mut walk = Walk { case, operation, visited: BTreeSet::new() };
    walk.selections(operation.kind.type_name(), &operation.selections)
}

/// Whether an object of the one type can also be of the other.
pub fn overlap(schema: &SchemaSpec, a: &str, b: &str) -> bool {
    schema.possible_types(a).into_iter().any(|object| schema.is_possible(b, object))
}
