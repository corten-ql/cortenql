// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/NodeInterfaceIdConsistencyRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::utils::is_node;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 10
pub trait NodeInterfaceIdConsistencyRule {
    fn visit_object(&self, ctx: ValidationContext, obj: Object) -> Inferred { check_output_record(ctx, obj) }
    fn visit_interface(&self, ctx: ValidationContext, iface: Interface) -> Inferred { check_output_record(ctx, iface) }
    fn check_output_record(&self, ctx: ValidationContext, output_record: OutputRecord) {
        if !output_record.is_node { return };
        output_record.supers.todo!("translate CallExpression at Kotlin line 40").todo!("translate CallExpression at Kotlin line 41");
    }
}
