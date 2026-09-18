// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/ValidationRule.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub struct ValidationRule {
    pub id: String,
    pub description: String,
}

impl ValidationRule {
    pub fn new(id: String, description: String) -> Self {
        Self { id, description }
    }

    pub fn visit_schema(&self, ctx: ValidationContext) {

    }

    pub fn visit_directive(&self, ctx: ValidationContext, directive: Directive) {

    }

    pub fn visit_directive_arg(&self, ctx: ValidationContext, arg: DirectiveArg) {

    }

    pub fn visit_type_def(&self, ctx: ValidationContext, type_def: TypeDef) {

    }

    pub fn visit_scalar(&self, ctx: ValidationContext, scalar: Scalar) {

    }

    pub fn visit_enum(&self, ctx: ValidationContext, enum_: Enum) {

    }

    pub fn visit_enum_value(&self, ctx: ValidationContext, value: EnumValue) {

    }

    pub fn visit_union(&self, ctx: ValidationContext, union: Union) {

    }

    pub fn visit_input(&self, ctx: ValidationContext, input: Input) {

    }

    pub fn visit_interface(&self, ctx: ValidationContext, iface: Interface) {

    }

    pub fn visit_object(&self, ctx: ValidationContext, obj: Object) {

    }

    pub fn visit_field(&self, ctx: ValidationContext, field: Field) {

    }

    pub fn visit_field_arg(&self, ctx: ValidationContext, arg: FieldArg) {

    }
}
