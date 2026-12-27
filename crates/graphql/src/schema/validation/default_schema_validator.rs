//! The rules that CortenQL checks schemas with.
use std::sync::LazyLock;

use cortenql_errors::throwable::Throwable;

use super::connection_rules::{
    ConnectionArgumentsRule, ConnectionEdgeStructureRule, ConnectionPageInfoRule, ConnectionTypeStructureRule,
    StrictConnectionPageInfoRule,
};
use super::inaccessible_fields_rule::InaccessibleFieldsRule;
use super::namespace_type_constraints_rule::NamespaceTypeConstraintsRule;
use super::parent_field_constraints_rule::ParentFieldConstraintsRule;
use super::type_rules::{
    BackingDataFieldsRule, FieldArgumentsRequireResolverRule, IdOfConsistencyRule, IdOfTypeValidationRule,
    NoCustomScalarsRule, NoResolverOnInterfaceFieldsRule, NoTypeResolverOnNonNodeObjectsRule,
    NodeInterfaceIdConsistencyRule, NodesRequireResolverRule, SelectiveResolverNeedsSubfieldsRule,
    StructuralDirectivesOnBaseTypeRule, SubscriptionFieldsRule,
};
use super::{SchemaValidationError, SchemaValidator};
use crate::default_schema_factory::DEFAULT_SCALARS;
use crate::graphql_schema::{GraphQLSchema, SchemaProblem};
use crate::schema::cortenql_schema::CortenQLSchema;
use crate::type_definition_registry::GRAPHQL_SPECIFICATION_SCALARS;

/// The rule that allows the scalars of the specification and CortenQL's own.
fn allowed_scalars() -> NoCustomScalarsRule {
    NoCustomScalarsRule::new(GRAPHQL_SPECIFICATION_SCALARS.into_iter().chain(DEFAULT_SCALARS))
}

/// The validator behind [`validate_schema_extensions`], built once.
static SCHEMA_EXTENSIONS_VALIDATOR: LazyLock<SchemaValidator> = LazyLock::new(|| {
    SchemaValidator::new(vec![vec![
        Box::new(SubscriptionFieldsRule),
        Box::new(allowed_scalars()),
        Box::new(BackingDataFieldsRule),
        Box::new(IdOfTypeValidationRule),
        Box::new(IdOfConsistencyRule),
        Box::new(NamespaceTypeConstraintsRule::default()),
        Box::new(ParentFieldConstraintsRule::default()),
        Box::new(FieldArgumentsRequireResolverRule),
        Box::new(ConnectionTypeStructureRule),
        Box::new(ConnectionEdgeStructureRule),
        Box::new(ConnectionPageInfoRule),
        Box::new(StrictConnectionPageInfoRule),
        Box::new(ConnectionArgumentsRule),
        Box::new(StructuralDirectivesOnBaseTypeRule),
        Box::new(NoResolverOnInterfaceFieldsRule),
        Box::new(NoTypeResolverOnNonNodeObjectsRule),
        Box::new(NodesRequireResolverRule),
        Box::new(SelectiveResolverNeedsSubfieldsRule),
        Box::new(InaccessibleFieldsRule),
        Box::new(NodeInterfaceIdConsistencyRule),
    ]])
});

/// For the schema that an application adds to CortenQL's own.
pub fn validate_schema_extensions(schema: &CortenQLSchema) -> Vec<SchemaValidationError> {
    SCHEMA_EXTENSIONS_VALIDATOR.validate(schema)
}

/// Fails if a schema breaks one of the rules that schemas have to follow beyond those of GraphQL, such as that a field
/// with arguments has `@resolver`. The error names all mistakes, with their places.
///
/// Code generation checks each module like this, and a service checks the schema of all modules when it starts. So the
/// engine does not have to expect a schema that breaks a rule.
pub fn check_schema(schema: &GraphQLSchema) -> Result<(), Throwable> {
    let model = CortenQLSchema::from_type_definition_registry(schema.registry())?;
    let problems = validate_schema_extensions(&model);
    if problems.is_empty() {
        return Ok(());
    }
    let problems: Vec<_> = problems.iter().map(|it| format!("{}: {}", it.location, it.message)).collect();
    Err(SchemaProblem::new(problems.join("\n")).into())
}
