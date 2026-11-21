mod connection_rules_test;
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
mod viaduct_reverse_schema_test;
mod viaduct_schema_test;

use vd_shared_errors::throwable::Throwable;
use vd_shared_graphql::type_definition_registry::TypeDefinitionRegistry;
use vd_shared_invariants::failure_collector::FailureCollector;

use crate::invariants::{check_viaduct_schema_invariants, SchemaInvariantOptions};
use crate::validation::{SchemaValidationError, SchemaValidator, ValidationRule};
use crate::viaduct_schema::{Definition, TypeDef, ViaductSchema};

fn try_schema(sdl: &str) -> Result<ViaductSchema, Throwable> {
    ViaductSchema::from_type_definition_registry(&TypeDefinitionRegistry::parse(sdl, "schema.graphqls")?)
}
/// The schema, which has to satisfy the invariants.
fn schema(sdl: &str) -> ViaductSchema {
    let schema = try_schema(sdl).unwrap();
    let mut check = FailureCollector::new();
    check_viaduct_schema_invariants(&schema, &mut check, SchemaInvariantOptions::default());
    check.assert_empty("\n");
    schema
}
/// The schema in files, each with its name and SDL.
fn schema_of_files(files: &[(&str, &str)]) -> ViaductSchema {
    let mut registry = TypeDefinitionRegistry::new();
    files.iter().for_each(|(name, sdl)| registry.parse_more(sdl, name).unwrap());
    ViaductSchema::from_type_definition_registry(&registry).unwrap()
}
fn get<'s>(schema: &'s ViaductSchema, name: &str) -> TypeDef<'s> {
    schema.get_type(name).unwrap_or_else(|| panic!("no type {name}"))
}
fn names<'s, D: Definition<'s>>(defs: impl IntoIterator<Item = D>) -> Vec<&'s str> {
    defs.into_iter().map(D::name).collect()
}

fn validate(rule: impl ValidationRule + 'static, schema: &ViaductSchema) -> Vec<SchemaValidationError> {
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
