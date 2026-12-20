//! Sections 6.1 and 6.8 of `docs/test-system-design.md`: the coercion of variables as a function. `tests/spec.rs` has it
//! within a request, but leaves out what a finding excludes, and can only see what a resolver gets.
use std::collections::BTreeSet;

use apollo_compiler::ast::{Document, Type};
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::Schema;
use cortenql_conformance::adapter;
use cortenql_conformance::property::check_by;
use cortenql_conformance_model::case::{Case, TypeKind};
use cortenql_conformance_model::gen::{self, Draw, GenConfig};
use cortenql_conformance_model::reference::coercion;
use cortenql_conformance_model::scalars::canonical;
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::scalars::{java_string, scalar_type};
use cortenql_graphql::values_resolver::coerce_variable_values;
use serde_json::Value as JsonValue;

/// What `LegacyInputInterceptor` of upstream does. The engine has the same, but not for others to use.
fn interceptor(schema: &Schema, ty: &Type, value: &JsonValue) -> Result<JsonValue, Throwable> {
    let (Type::Named(name) | Type::NonNullNamed(name)) = ty else { return Ok(value.clone()) };
    match (schema.types.get(name), name.as_str()) {
        (Some(ExtendedType::Enum(_)), _) | (_, "Long") => Ok(java_string(value).into()),
        (_, "DateTime") => scalar_type(name).serialize(value),
        (Some(ExtendedType::Scalar(_)), _) => Ok(scalar_type(name).migrate_legacy_value(value)),
        _ => Ok(value.clone()),
    }
}

fn judge(case: &Case, number: u64) -> Result<BTreeSet<&'static str>, String> {
    let schema = adapter::schema(case).map_err(|error| error.to_string())?;
    let document = Document::parse(case.operation.to_document(), "document").expect("the case is valid");
    let (mut features, mut draw) = (BTreeSet::new(), Draw::new(number));
    let operations = document.definitions.iter().filter_map(|definition| definition.as_operation_definition());
    for (index, operation) in operations.enumerate() {
        let definitions = &case.operation.operations[index].variables;
        if definitions.is_empty() {
            continue;
        }
        for round in 0..10 {
            let weight = if round % 2 == 0 { 0.1 } else { 0.0 };
            let config = GenConfig { wrong_variable_weight: weight, ..GenConfig::default() };
            let given = gen::variables(&config, &case.schema, definitions, &mut draw);
            let expected = coercion::coerce_variable_values(&case.schema, definitions, &given);
            let variables = operation.variables.iter().map(|variable| &**variable);
            let actual = coerce_variable_values(schema.schema(), variables, &given, Some(interceptor));
            let form = |values| canonical(&JsonValue::Object(values));
            let (expected, actual) = (expected.map(form).ok(), actual.map(form));
            if expected.as_ref() != actual.as_ref().ok() {
                let given = JsonValue::Object(given);
                return Err(format!("{given} becomes {actual:?}, but should be {expected:?}"));
            }
            features.insert(if expected.is_some() { "accepted" } else { "rejected" });
        }
        let kinds = definitions.iter().map(|definition| match case.schema.get(definition.ty.name()) {
            Some(TypeKind::Input { one_of: true, .. }) => "one_of",
            Some(TypeKind::Input { .. }) => "input_object",
            Some(TypeKind::Enum { .. }) => "enum",
            _ => "scalar",
        });
        features.extend(kinds);
    }
    Ok(features)
}

#[test]
fn variables() {
    let config = GenConfig { variable_weight: 0.6, ..GenConfig::default() };
    let required =
        [("accepted", 60), ("rejected", 20), ("one_of", 2), ("input_object", 5), ("enum", 5), ("scalar", 30)];
    check_by("variables", config, &required, judge, |_| String::new());
}
