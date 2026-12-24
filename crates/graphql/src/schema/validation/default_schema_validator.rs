//! The sets of rules that CortenQL checks schemas with.
use std::sync::LazyLock;

use super::connection_rules::{
    ConnectionArgumentsNullabilityRule, ConnectionEdgeStructureRule, ConnectionPageInfoRule,
    ConnectionTypeStructureRule, StrictConnectionPageInfoRule,
};
use super::module_rules::{
    ApplicationOnlyDefinitionsRule, CrossModuleExtensionFieldsResolverRule, NoCrossModuleInputExtensionsRule,
    PageInfoLocationRule, MODULE_PATH_PREFIX,
};
use super::namespace_type_constraints_rule::NamespaceTypeConstraintsRule;
use super::parent_field_constraints_rule::ParentFieldConstraintsRule;
use super::scope_directives_rule::ScopeDirectivesRule;
use super::type_rules::{
    BackingDataFieldsRule, FieldArgumentsRequireResolverRule, IdOfTypeValidationRule, NoCustomScalarsRule,
    NoResolverOnInterfaceFieldsRule, NoTypeResolverOnNonNodeObjectsRule, NodeInterfaceIdConsistencyRule,
    PluginScalarReferencesRule, StructuralDirectivesOnBaseTypeRule, SubscriptionFieldsRule,
};
use super::{SchemaValidationError, SchemaValidator, ValidationRule};
use crate::default_schema_factory::DEFAULT_SCALARS;
use crate::schema::cortenql_schema::CortenQLSchema;
use crate::type_definition_registry::GRAPHQL_SPECIFICATION_SCALARS;

/// The rule that allows the scalars of the specification and CortenQL's own.
fn allowed_scalars() -> NoCustomScalarsRule {
    NoCustomScalarsRule::new(GRAPHQL_SPECIFICATION_SCALARS.into_iter().chain(DEFAULT_SCALARS))
}

/// A validator with all rules for a whole schema.
///
/// Only in strict mode does it check that `PageInfo` implements nothing and is in no union. Checks of
/// `@scope` across the schema need `validate_scope_consistency`.
pub fn default_schema_validator(is_strict: bool, validate_scope_consistency: bool) -> SchemaValidator {
    let module_path_prefix = || MODULE_PATH_PREFIX.to_owned();
    let mut rules: Vec<Box<dyn ValidationRule>> = vec![
        Box::new(SubscriptionFieldsRule),
        Box::new(allowed_scalars()),
        Box::new(PluginScalarReferencesRule),
        Box::new(ApplicationOnlyDefinitionsRule { module_path_prefix: module_path_prefix() }),
        Box::new(BackingDataFieldsRule),
        Box::new(IdOfTypeValidationRule),
        Box::new(NamespaceTypeConstraintsRule::default()),
        Box::new(ParentFieldConstraintsRule::default()),
        Box::new(FieldArgumentsRequireResolverRule),
        Box::new(ConnectionTypeStructureRule),
        Box::new(ConnectionEdgeStructureRule),
        Box::new(ConnectionPageInfoRule),
    ];
    if is_strict {
        rules.push(Box::new(StrictConnectionPageInfoRule));
    }
    let more: [Box<dyn ValidationRule>; 9] = [
        Box::new(ConnectionArgumentsNullabilityRule),
        Box::new(NoCrossModuleInputExtensionsRule { module_path_prefix: module_path_prefix() }),
        Box::new(StructuralDirectivesOnBaseTypeRule),
        Box::new(CrossModuleExtensionFieldsResolverRule { module_path_prefix: module_path_prefix() }),
        Box::new(NoResolverOnInterfaceFieldsRule),
        Box::new(NoTypeResolverOnNonNodeObjectsRule),
        Box::new(PageInfoLocationRule { module_path_prefix: module_path_prefix() }),
        Box::new(ScopeDirectivesRule { validate_scope_consistency }),
        Box::new(NodeInterfaceIdConsistencyRule),
    ];
    rules.extend(more);
    SchemaValidator::new(vec![rules])
}

/// The validator behind [`validate_schema_extensions`], built once.
static SCHEMA_EXTENSIONS_VALIDATOR: LazyLock<SchemaValidator> = LazyLock::new(|| {
    SchemaValidator::new(vec![vec![
        Box::new(SubscriptionFieldsRule),
        Box::new(allowed_scalars()),
        Box::new(PluginScalarReferencesRule),
        Box::new(BackingDataFieldsRule),
        Box::new(IdOfTypeValidationRule),
        Box::new(NamespaceTypeConstraintsRule::default()),
        Box::new(FieldArgumentsRequireResolverRule),
        Box::new(ConnectionTypeStructureRule),
        Box::new(ConnectionEdgeStructureRule),
        Box::new(ConnectionPageInfoRule),
        Box::new(StrictConnectionPageInfoRule),
        Box::new(ConnectionArgumentsNullabilityRule),
        Box::new(StructuralDirectivesOnBaseTypeRule),
        Box::new(NoResolverOnInterfaceFieldsRule),
        Box::new(NoTypeResolverOnNonNodeObjectsRule),
        Box::new(NodeInterfaceIdConsistencyRule),
    ]])
});

/// For the schema that an application adds to CortenQL's own. Does not look at modules.
pub fn validate_schema_extensions(schema: &CortenQLSchema) -> Vec<SchemaValidationError> {
    SCHEMA_EXTENSIONS_VALIDATOR.validate(schema)
}
