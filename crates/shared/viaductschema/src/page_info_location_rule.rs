// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/PageInfoLocationRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 9
pub struct PageInfoLocationRule {
    module_path_prefix: String,
}

impl PageInfoLocationRule {
    pub fn new(module_path_prefix: String) -> Self {
        Self { module_path_prefix }
    }

    pub fn visit_object(&self, ctx: ValidationContext, obj: Object) {
        if obj.name != PAGE_INFO_TYPE_NAME { return };
        let base_extension = obj.extensions.todo!("translate CallExpression at Kotlin line 29").unwrap_or_else(|| return);
        let module_name = tenant_from_location(base_extension.source_location, self.module_path_prefix).unwrap_or_else(|| return);
        ctx.report_error(ValidationErrorCodes::page_info_defined_in_module, format!("PageInfo must not be defined in a module partition (found in module '{}'). ", module_name) + "Define it in src/main/viaduct/schemabase/ instead, or omit it entirely ".to_owned() + "and Viaduct will generate the standard Relay definition automatically.".to_owned(), SchemaLocation::of_type(PAGE_INFO_TYPE_NAME)::with_source_location(base_extension.source_location));
    }
}

pub struct PageInfoLocationRule_Companion {
    page_info_type_name: String,
}

impl PageInfoLocationRule_Companion {
    pub fn new() -> Self {
        Self { page_info_type_name: "PageInfo".to_owned() }
    }
}
