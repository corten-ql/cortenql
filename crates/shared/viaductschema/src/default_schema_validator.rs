// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/DefaultSchemaValidator.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaValidationError;
use crate::schema_validator::SchemaValidator;
use crate::validation_rule::ValidationRule;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 9
pub struct DefaultSchemaValidator {
    pub strict_mode: bool,
    pub validate_scope_consistency: bool,
    module_partition_path_prefix: String,
    pub rules: Vec<ValidationRule>,
    validator: Inferred,
}

impl DefaultSchemaValidator {
    pub fn new(strict_mode: bool, validate_scope_consistency: bool) -> Self {
        Self { strict_mode, validate_scope_consistency, module_partition_path_prefix: "partition/".to_owned(), rules: todo!("translate CallExpression at Kotlin line 44"), validator: SchemaValidator::new(vec![self.rules]) }
    }

    pub fn create(&self) -> SchemaValidator { self.validator }

    pub fn validate(&self, schema: ViaductSchema) -> Vec<SchemaValidationError> { self.validator.validate(schema) }
}
