mod connection_rules_test;
mod cortenql_reverse_schema_test;
mod cortenql_schema_test;
mod default_schema_validator_test;
mod invariants_test;
mod literal_test;
mod module_rules_test;
mod namespace_type_constraints_rule_test;
mod parent_field_constraints_rule_test;
mod schema_definition_reconciler_test;
mod schema_filter_test;
mod schema_provenance_test;
mod scope_directives_rule_test;
mod to_document_test;
mod type_expr_test;
mod type_rules_test;
mod validation_test;

use crate::type_definition_registry::TypeDefinitionRegistry;
use cortenql_errors::throwable::Throwable;

use crate::schema::cortenql_schema::{CortenQLSchema, Definition, TypeDef};
use crate::schema::invariants::{check_cortenql_schema_invariants, SchemaInvariantOptions, Violations};
use crate::schema::validation::{SchemaValidationError, SchemaValidator, ValidationRule};

fn try_schema(sdl: &str) -> Result<CortenQLSchema, Throwable> {
    CortenQLSchema::from_type_definition_registry(&TypeDefinitionRegistry::parse(sdl, "schema.graphqls")?)
}
/// The schema, which has to satisfy the invariants.
fn schema(sdl: &str) -> CortenQLSchema {
    let schema = try_schema(sdl).unwrap();
    let mut check = Violations::default();
    check_cortenql_schema_invariants(&schema, &mut check, SchemaInvariantOptions::default());
    check.assert_empty();
    schema
}
/// The schema in files, each with its name and SDL.
fn schema_of_files(files: &[(&str, &str)]) -> CortenQLSchema {
    let mut registry = TypeDefinitionRegistry::new();
    files.iter().for_each(|(name, sdl)| registry.parse_more(sdl, name).unwrap());
    CortenQLSchema::from_type_definition_registry(&registry).unwrap()
}
fn get<'s>(schema: &'s CortenQLSchema, name: &str) -> TypeDef<'s> {
    schema.get_type(name).unwrap_or_else(|| panic!("no type {name}"))
}
fn names<'s, D: Definition<'s>>(defs: impl IntoIterator<Item = D>) -> Vec<&'s str> {
    defs.into_iter().map(D::name).collect()
}

fn validate(rule: impl ValidationRule + 'static, schema: &CortenQLSchema) -> Vec<SchemaValidationError> {
    SchemaValidator::new(vec![vec![Box::new(rule)]]).validate(schema)
}
/// An error that a test expects: its code, and what its message should contain.
type Expected<'a> = (&'a str, &'a [&'a str]);
fn assert_errors(errors: &[SchemaValidationError], expected: &[Expected<'_>], sdl: &str) {
    let codes: Vec<_> = errors.iter().map(|error| error.code).collect();
    let expected_codes: Vec<_> = expected.iter().map(|(code, _)| *code).collect();
    assert_eq!(codes, expected_codes, "{errors:#?} in {sdl}");
    for (error, (_, parts)) in errors.iter().zip(expected) {
        for part in *parts {
            assert!(error.message.contains(part), "no {part} in {:?} in {sdl}", error.message);
        }
    }
}
