//! Rules for types with `@connection` and `@edge`, after the Relay Connection specification.
use super::{SchemaLocation, ValidationContext, ValidationRule};
use crate::schema::cortenql_schema::{Arg, Definition, Field, TypeDef};

/// Whether the type has `@connection`.
fn is_connection(def: TypeDef<'_>) -> bool {
    def.is_object() && def.has_applied_directive("connection")
}
/// The type of `pageInfo`, if it is an object. That it is missing is for another rule to report.
fn page_info_of(connection: TypeDef<'_>) -> Option<TypeDef<'_>> {
    let field = connection.field("pageInfo").filter(|_| is_connection(connection))?;
    Some(field.base_type()).filter(|def| def.is_object())
}
/// The names in single quotes, separated by commas.
fn quoted<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    names.into_iter().map(|name| format!("'{name}'")).collect::<Vec<_>>().join(", ")
}

/// A `@connection` type needs `edges` of an `@edge` type and a non-null `pageInfo`.
pub struct ConnectionTypeStructureRule;
impl ValidationRule for ConnectionTypeStructureRule {
    fn id(&self) -> &'static str {
        "ConnectionTypeStructure"
    }
    fn description(&self) -> &'static str {
        "@connection types must have a valid 'edges' field and a non-null 'pageInfo' field"
    }
    fn visit_object<'s>(&self, context: &mut ValidationContext<'s>, object: TypeDef<'s>) {
        if !is_connection(object) {
            return;
        }
        let name = object.name();
        match object.field("edges") {
            None => context.report_error(
                "CONNECTION_MISSING_EDGES_FIELD",
                format!("@connection type '{name}' must have an 'edges' field."),
                SchemaLocation::of_type(object),
            ),
            Some(edges) => {
                let edge = edges.base_type();
                if !edge.is_object() || !edge.has_applied_directive("edge") {
                    let message = format!(
                        "@connection type '{name}' has an 'edges' field, but its base type '{}' does not have the \
                         @edge directive.",
                        edge.name()
                    );
                    context.report_error("CONNECTION_EDGES_TYPE_NOT_EDGE", message, SchemaLocation::of_field(edges));
                }
            }
        }
        match object.field("pageInfo") {
            None => context.report_error(
                "CONNECTION_MISSING_PAGE_INFO_FIELD",
                format!("@connection type '{name}' must have a 'pageInfo' field."),
                SchemaLocation::of_type(object),
            ),
            Some(page_info) if page_info.ty().is_nullable() => {
                let message = format!(
                    "@connection type '{name}' must have a non-null 'pageInfo' field (e.g., pageInfo: PageInfo!), \
                     but it is declared as nullable."
                );
                let location = SchemaLocation::of_field(page_info);
                context.report_error("CONNECTION_PAGE_INFO_MUST_BE_NON_NULL", message, location);
            }
            Some(_) => {}
        }
    }
}

/// An `@edge` type needs a `node`.
pub struct ConnectionEdgeStructureRule;
impl ValidationRule for ConnectionEdgeStructureRule {
    fn id(&self) -> &'static str {
        "ConnectionEdgeStructure"
    }
    fn description(&self) -> &'static str {
        "@edge types must have a 'node' field"
    }
    fn visit_object<'s>(&self, context: &mut ValidationContext<'s>, object: TypeDef<'s>) {
        if object.has_applied_directive("edge") && object.field("node").is_none() {
            context.report_error(
                "EDGE_MISSING_NODE_FIELD",
                format!("@edge type '{}' must have a 'node' field.", object.name()),
                SchemaLocation::of_type(object),
            );
        }
    }
}

/// The fields of `PageInfo` in the Relay Connection specification.
const PAGE_INFO_FIELDS: [&str; 4] = ["hasNextPage", "hasPreviousPage", "startCursor", "endCursor"];

/// The `pageInfo` of a connection needs exactly the fields of the specification. The cursors are
/// nullable, since an empty connection has none.
pub struct ConnectionPageInfoRule;
impl ValidationRule for ConnectionPageInfoRule {
    fn id(&self) -> &'static str {
        "ConnectionPageInfo"
    }
    fn description(&self) -> &'static str {
        "PageInfo types referenced by @connection types must conform to the Relay Connection spec"
    }
    fn visit_object<'s>(&self, context: &mut ValidationContext<'s>, object: TypeDef<'s>) {
        let Some(page_info) = page_info_of(object) else { return };
        let name = page_info.name();
        let referrer = format!("(referenced by @connection type '{}')", object.name());
        let of_type = || SchemaLocation::new(&[name]);
        for field_name in PAGE_INFO_FIELDS {
            let Some(field) = page_info.field(field_name) else {
                let message = format!("PageInfo type '{name}' {referrer} must have a '{field_name}' field.");
                context.report_error("PAGE_INFO_MISSING_REQUIRED_FIELD", message, of_type());
                continue;
            };
            let location = SchemaLocation::of_field(field);
            let is_cursor = field_name.ends_with("Cursor");
            if is_cursor && !field.ty().is_nullable() {
                let message = format!(
                    "PageInfo type '{name}'.{field_name} must be nullable (e.g., String instead of String!). An \
                     empty connection has no edges, so startCursor and endCursor must be null per the Relay \
                     Connection spec."
                );
                context.report_error("PAGE_INFO_CURSOR_MUST_BE_NULLABLE", message, location);
            } else if !is_cursor && (field.ty().is_nullable() || field.base_type().name() != "Boolean") {
                let message = format!(
                    "PageInfo type '{name}'.{field_name} must be 'Boolean!' (non-null Boolean), as required by the \
                     Relay Connection spec."
                );
                context.report_error("PAGE_INFO_BOOLEAN_FIELD_MUST_BE_NON_NULL_BOOLEAN", message, location);
            }
        }
        let extra: Vec<_> = page_info.fields().map(Field::name).filter(|it| !PAGE_INFO_FIELDS.contains(it)).collect();
        if !extra.is_empty() {
            let message = format!(
                "PageInfo type '{name}' {referrer} must not have custom fields. Found extra fields: {}. Only the \
                 four standard Relay fields are allowed: {}.",
                quoted(extra),
                quoted(PAGE_INFO_FIELDS)
            );
            context.report_error("PAGE_INFO_EXTRA_FIELDS", message, of_type());
        }
        for field in page_info.fields().filter(|field| field.has_args()) {
            let message = format!(
                "PageInfo type '{name}'.'{}' {referrer} must not have arguments. PageInfo fields must be plain \
                 scalar fields.",
                field.name()
            );
            context.report_error("PAGE_INFO_FIELD_HAS_ARGS", message, SchemaLocation::of_field(field));
        }
    }
}

/// `PageInfo` is not an interface's implementation and in no union. That would be valid GraphQL, so
/// this rule is only for strict validation.
pub struct StrictConnectionPageInfoRule;
impl ValidationRule for StrictConnectionPageInfoRule {
    fn id(&self) -> &'static str {
        "StrictConnectionPageInfo"
    }
    fn description(&self) -> &'static str {
        "PageInfo types must not implement interfaces or be union members"
    }
    fn visit_object<'s>(&self, context: &mut ValidationContext<'s>, object: TypeDef<'s>) {
        let Some(page_info) = page_info_of(object) else { return };
        let start =
            format!("PageInfo type '{}' (referenced by @connection type '{}')", page_info.name(), object.name());
        let interfaces: Vec<_> = page_info.supers().map(TypeDef::name).collect();
        if !interfaces.is_empty() {
            let names = quoted(interfaces);
            let message = format!("{start} must not implement any interfaces, but implements: {names}.");
            context.report_error("PAGE_INFO_IMPLEMENTS_INTERFACE", message, SchemaLocation::new(&[page_info.name()]));
        }
        let unions: Vec<_> = page_info.unions().map(TypeDef::name).collect();
        if !unions.is_empty() {
            let names = quoted(unions);
            let message = format!("{start} must not be a member of any union, but is a member of: {names}.");
            context.report_error("PAGE_INFO_IN_UNION", message, SchemaLocation::new(&[page_info.name()]));
        }
    }
}

/// The pagination arguments of a field that returns a connection are nullable.
pub struct ConnectionArgumentsNullabilityRule;
impl ValidationRule for ConnectionArgumentsNullabilityRule {
    fn id(&self) -> &'static str {
        "ConnectionArgumentsNullability"
    }
    fn description(&self) -> &'static str {
        "Pagination arguments (first, after, last, before) on @connection-returning fields must be nullable"
    }
    fn visit_field_arg<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>, arg: Arg<'s>) {
        let is_pagination = ["first", "after", "last", "before"].contains(&arg.name());
        if is_pagination && is_connection(field.base_type()) && !arg.ty().is_nullable() {
            let message = format!(
                "Connection argument '{}' on field '{}' must be nullable to satisfy the ConnectionArguments \
                 interface, but it is declared as non-null.",
                arg.name(),
                field.coordinate()
            );
            let location = SchemaLocation::of_field_arg(field, arg);
            context.report_error("CONNECTION_ARG_MUST_BE_NULLABLE", message, location);
        }
    }
}
