// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/ConnectionRules.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::schema_validation_error::SchemaLocation;
use crate::validation_context::ValidationContext;
use crate::validation_error_codes::ValidationErrorCodes;
use crate::validation_rule::ValidationRule;

// Kotlin line 9
pub const CONNECTION_DIRECTIVE: &'static str = "connection";

// Kotlin line 10
pub const EDGE_DIRECTIVE: &'static str = "edge";

// Kotlin line 12
pub fn has_connection_directive() -> bool { todo!("property initialization at Kotlin line 12") }

// Kotlin line 15
pub fn has_edge_directive() -> bool { todo!("property initialization at Kotlin line 15") }

// Kotlin line 18
pub struct ConnectionTypeStructureRule {

}

impl ConnectionTypeStructureRule {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn visit_object(&self, ctx: ValidationContext, obj: Object) {
        if !obj.has_connection_directive { return };
        let type_name = obj.name;
        let edges_field = obj.field("edges".to_owned());
        if edges_field == None {
            ctx.report_error(ValidationErrorCodes::connection_missing_edges_field, format!("@connection type '{}' must have an 'edges' field.", type_name), SchemaLocation::of_type(type_name)::with_source_location(obj.source_location));
        } else {
            let edges_base_type = edges_field.type_.base_type_def;
            if !edges_base_type.has_edge_directive {
                ctx.report_error(ValidationErrorCodes::connection_edges_type_not_edge, format!("@connection type '{}' has an 'edges' field, but its base type ", type_name) + todo!("translate StringTemplateExpression at Kotlin line 51"), SchemaLocation::of_field(type_name, "edges".to_owned())::with_source_location(edges_field.source_location));
            };
        };
        let page_info_field = obj.field("pageInfo".to_owned());
        if page_info_field == None {
            ctx.report_error(ValidationErrorCodes::connection_missing_page_info_field, format!("@connection type '{}' must have a 'pageInfo' field.", type_name), SchemaLocation::of_type(type_name)::with_source_location(obj.source_location));
        } else { if page_info_field.type_.is_nullable {
            ctx.report_error(ValidationErrorCodes::connection_page_info_must_be_non_null, format!("@connection type '{}' must have a non-null 'pageInfo' field ", type_name) + "(e.g., pageInfo: PageInfo!), but it is declared as nullable.".to_owned(), SchemaLocation::of_field(type_name, "pageInfo".to_owned())::with_source_location(page_info_field.source_location));
        } };
    }
}

// Kotlin line 75
pub struct ConnectionEdgeStructureRule {

}

impl ConnectionEdgeStructureRule {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn visit_object(&self, ctx: ValidationContext, obj: Object) {
        if !obj.has_edge_directive { return };
        let type_name = obj.name;
        if obj.field("node".to_owned()) == None {
            ctx.report_error(ValidationErrorCodes::edge_missing_node_field, format!("@edge type '{}' must have a 'node' field.", type_name), SchemaLocation::of_type(type_name)::with_source_location(obj.source_location));
        };
    }
}

// Kotlin line 102
pub struct ConnectionPageInfoRule {

}

impl ConnectionPageInfoRule {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn visit_object(&self, ctx: ValidationContext, obj: Object) {
        if !obj.has_connection_directive { return };
        let page_info_field = obj.field("pageInfo".to_owned()).unwrap_or_else(|| return);
        let page_info_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 127").unwrap_or_else(|| return);
        let connection_type_name = obj.name;
        let page_info_type_name = page_info_type.name;
        validate_non_null_boolean_field(ctx, page_info_type, "hasNextPage".to_owned(), connection_type_name, page_info_type_name);
        validate_non_null_boolean_field(ctx, page_info_type, "hasPreviousPage".to_owned(), connection_type_name, page_info_type_name);
        validate_nullable_cursor_field(ctx, page_info_type, "startCursor".to_owned(), connection_type_name, page_info_type_name);
        validate_nullable_cursor_field(ctx, page_info_type, "endCursor".to_owned(), connection_type_name, page_info_type_name);
        validate_no_extra_fields(ctx, page_info_type, connection_type_name, page_info_type_name);
        validate_no_field_arguments(ctx, page_info_type, connection_type_name, page_info_type_name);
    }

    fn validate_non_null_boolean_field(&self, ctx: ValidationContext, page_info_type: Object, field_name: String, connection_type_name: String, page_info_type_name: String) {
        let field = page_info_type.field(field_name);
        if field == None {
            ctx.report_error(ValidationErrorCodes::page_info_missing_required_field, format!("PageInfo type '{}' (referenced by @connection type '{}') ", page_info_type_name, connection_type_name) + format!("must have a '{}' field.", field_name), SchemaLocation::of_type(page_info_type_name));
            return;
        };
        if field.type_.is_nullable || field.type_.base_type_def.name != "Boolean".to_owned() {
            ctx.report_error(ValidationErrorCodes::page_info_boolean_field_must_be_non_null_boolean, format!("PageInfo type '{}'.{} must be 'Boolean!' (non-null Boolean), ", page_info_type_name, field_name) + "as required by the Relay Connection spec.".to_owned(), SchemaLocation::of_field(page_info_type_name, field_name)::with_source_location(field.source_location));
        };
    }

    fn validate_nullable_cursor_field(&self, ctx: ValidationContext, page_info_type: Object, field_name: String, connection_type_name: String, page_info_type_name: String) {
        let field = page_info_type.field(field_name);
        if field == None {
            ctx.report_error(ValidationErrorCodes::page_info_missing_required_field, format!("PageInfo type '{}' (referenced by @connection type '{}') ", page_info_type_name, connection_type_name) + format!("must have a '{}' field.", field_name), SchemaLocation::of_type(page_info_type_name));
            return;
        };
        if !field.type_.is_nullable {
            ctx.report_error(ValidationErrorCodes::page_info_cursor_must_be_nullable, format!("PageInfo type '{}'.{} must be nullable ", page_info_type_name, field_name) + "(e.g., String instead of String!). An empty connection has no edges, so ".to_owned() + "startCursor and endCursor must be null per the Relay Connection spec.".to_owned(), SchemaLocation::of_field(page_info_type_name, field_name)::with_source_location(field.source_location));
        };
    }

    fn validate_no_extra_fields(&self, ctx: ValidationContext, page_info_type: Object, connection_type_name: String, page_info_type_name: String) {
        let extra_fields = page_info_type.fields.todo!("translate CallExpression at Kotlin line 202").todo!("translate CallExpression at Kotlin line 203");
        if extra_fields.is_not_empty() {
            ctx.report_error(ValidationErrorCodes::page_info_extra_fields, format!("PageInfo type '{}' (referenced by @connection type '{}') ", page_info_type_name, connection_type_name) + "must not have custom fields. ".to_owned() + todo!("translate StringTemplateExpression at Kotlin line 209") + "Only the four standard Relay fields are allowed: ".to_owned() + todo!("translate StringTemplateExpression at Kotlin line 211"), SchemaLocation::of_type(page_info_type_name));
        };
    }

    fn validate_no_field_arguments(&self, ctx: ValidationContext, page_info_type: Object, connection_type_name: String, page_info_type_name: String) {
        page_info_type.fields.todo!("translate CallExpression at Kotlin line 223").todo!("translate CallExpression at Kotlin line 223");
    }
}

pub struct ConnectionPageInfoRule_Companion {
    standard_page_info_fields: Inferred,
}

impl ConnectionPageInfoRule_Companion {
    pub fn new() -> Self {
        Self { standard_page_info_fields: set_of("hasNextPage".to_owned(), "hasPreviousPage".to_owned(), "startCursor".to_owned(), "endCursor".to_owned()) }
    }
}

// Kotlin line 239
pub struct StrictConnectionPageInfoRule {

}

impl StrictConnectionPageInfoRule {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn visit_object(&self, ctx: ValidationContext, obj: Object) {
        if !obj.has_connection_directive { return };
        let page_info_field = obj.field("pageInfo".to_owned()).unwrap_or_else(|| return);
        let page_info_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 259").unwrap_or_else(|| return);
        let connection_type_name = obj.name;
        let page_info_type_name = page_info_type.name;
        if page_info_type.supers.is_not_empty() {
            let iface_names = page_info_type.supers.todo!("translate CallExpression at Kotlin line 265");
            ctx.report_error(ValidationErrorCodes::page_info_implements_interface, format!("PageInfo type '{}' ", page_info_type_name) + format!("(referenced by @connection type '{}') ", connection_type_name) + format!("must not implement any interfaces, but implements: {}.", iface_names), SchemaLocation::of_type(page_info_type_name));
        };
        if page_info_type.unions.is_not_empty() {
            let union_names = page_info_type.unions.todo!("translate CallExpression at Kotlin line 276");
            ctx.report_error(ValidationErrorCodes::page_info_in_union, format!("PageInfo type '{}' ", page_info_type_name) + format!("(referenced by @connection type '{}') ", connection_type_name) + format!("must not be a member of any union, but is a member of: {}.", union_names), SchemaLocation::of_type(page_info_type_name));
        };
    }
}

// Kotlin line 288
pub trait ConnectionArgumentsNullabilityRule {
    fn visit_field_arg(&self, ctx: ValidationContext, arg: FieldArg) {
        if todo!("translate BinaryExpression at Kotlin line 304") { return };
        let field = arg.containing_def;
        if !field.type_.base_type_def.has_connection_directive { return };
        if !arg.type_.is_nullable {
            let type_name = field.containing_def.name;
            let field_name = field.name;
            ctx.report_error(ValidationErrorCodes::connection_arg_must_be_nullable, todo!("translate StringTemplateExpression at Kotlin line 314") + "to satisfy the ConnectionArguments interface, but it is declared as non-null.".to_owned(), SchemaLocation::new(vec![type_name, field_name, arg.name])::with_source_location(arg.source_location));
        };
    }
}

pub struct ConnectionArgumentsNullabilityRule_Companion {
    connection_arg_names: Inferred,
}

impl ConnectionArgumentsNullabilityRule_Companion {
    pub fn new() -> Self {
        Self { connection_arg_names: set_of("first".to_owned(), "after".to_owned(), "last".to_owned(), "before".to_owned()) }
    }
}
