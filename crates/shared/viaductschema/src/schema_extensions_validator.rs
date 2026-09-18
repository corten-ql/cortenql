// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/SchemaExtensionsValidator.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::graph_ql_built_ins::GraphQLBuiltIns;
use crate::schema_validation_error::SchemaValidationError;
use crate::schema_validator::SchemaValidator;

// Kotlin line 8
pub struct SchemaExtensionsValidator {
    allowed_scalar_names: Inferred,
    validator: Inferred,
}

impl SchemaExtensionsValidator {
    pub fn new() -> Self {
        Self { allowed_scalar_names: GraphQLBuiltIns::scalars + GraphQLBuiltIns::viaduct_scalars, validator: SchemaValidator::new(vec![vec![NoSubscriptionsRule::new(), NoCustomScalarsRule::new(self.allowed_scalar_names), PluginScalarReferencesRule::new(), BackingDataFieldsRule::new(), IdOfTypeValidationRule::new(), NamespaceTypeConstraintsRule::new(), FieldArgumentsRequireResolverRule::new(), ConnectionTypeStructureRule::new(), ConnectionEdgeStructureRule::new(), ConnectionPageInfoRule::new(), StrictConnectionPageInfoRule::new(), ConnectionArgumentsNullabilityRule::new(), StructuralDirectivesOnBaseTypeRule::new(), NoResolverOnInterfaceFieldsRule::new(), NoTypeResolverOnNonNodeObjectsRule::new(), NodeInterfaceIdConsistencyRule::new()]]) }
    }

    pub fn validate(&self, schema: ViaductSchema) -> Vec<SchemaValidationError> { self.validator.validate(schema) }
}
