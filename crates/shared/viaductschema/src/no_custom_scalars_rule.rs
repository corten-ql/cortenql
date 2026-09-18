// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/NoCustomScalarsRule.kt
use std::collections::{HashMap, HashSet};
use crate::schema_provenance::SchemaProvenance;
use crate::viaduct_schema::ViaductSchema;
use crate::graph_ql_built_ins::GraphQLBuiltIns;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 11
pub struct NoCustomScalarsRule {
    built_in_scalars: HashSet<String>,
    built_in_scalar_names_lower: HashSet<String>,
}

impl NoCustomScalarsRule {
    pub fn new(built_in_scalars: HashSet<String>) -> Self {
        Self { built_in_scalars, built_in_scalar_names_lower: built_in_scalars.todo!("translate CallExpression at Kotlin line 17").to_set() }
    }

    pub fn visit_scalar(&self, ctx: ValidationContext, scalar: Scalar) {
        if todo!("translate BinaryExpression at Kotlin line 23") && !SchemaProvenance::is_plugin_scalar(scalar) {
            ctx.report_error(ValidationErrorCodes::custom_scalar_not_allowed, todo!("translate StringTemplateExpression at Kotlin line 26") + todo!("translate StringTemplateExpression at Kotlin line 27"), SchemaLocation::of_type(scalar.name)::with_source_location(scalar.source_location));
        };
    }
}
