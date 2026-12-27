//! Rules for types with `@connection` and `@edge`, after the Relay Connection specification.
use super::{SchemaLocation, ValidationContext, ValidationRule};
use crate::schema::cortenql_schema::{Arg, Definition, Field, TypeDef, TypeExpr};
use crate::schema::literal::Literal;

/// Whether the type has `@connection`.
fn is_connection(def: TypeDef<'_>) -> bool {
    def.is_object() && def.has_applied_directive("connection")
}
/// The type of `pageInfo`, if it is an object. That it is missing is for another rule to report.
fn page_info_of(connection: TypeDef<'_>) -> Option<TypeDef<'_>> {
    let field = connection.field("pageInfo").filter(|_| is_connection(connection))?;
    Some(field.base_type()).filter(|def| def.is_object())
}
/// Whether a part with this type is a text in Rust, as cursors are. With `@idOf` it is the ID of a node.
fn is_text<'s>(part: impl Definition<'s>, ty: &TypeExpr) -> bool {
    !ty.is_list() && ["String", "ID"].contains(&ty.base_type.as_str()) && !part.has_applied_directive("idOf")
}
/// The names in single quotes, separated by commas.
fn quoted<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    names.into_iter().map(|name| format!("'{name}'")).collect::<Vec<_>>().join(", ")
}

/// A `@connection` type needs `edges`, a list of an `@edge` type, and a non-null `pageInfo`.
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
                if edges.ty().list_nullable.len() != 1 {
                    let message = format!(
                        "@connection type '{name}' must have a list of edges, such as edges: [{}].",
                        edge.name()
                    );
                    context.report_error("CONNECTION_EDGES_NOT_A_LIST", message, SchemaLocation::of_field(edges));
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
            Some(page_info) if page_info.ty().is_list() || !page_info.base_type().is_object() => {
                let message = format!(
                    "@connection type '{name}' must have a 'pageInfo' field that is one object, such as \
                     pageInfo: PageInfo!."
                );
                let location = SchemaLocation::of_field(page_info);
                context.report_error("CONNECTION_PAGE_INFO_NOT_AN_OBJECT", message, location);
            }
            Some(page_info) if page_info.base_type().name() != "PageInfo" => {
                let message = format!(
                    "@connection type '{name}' must have 'pageInfo: PageInfo!', but it has the type '{}'. The builder \
                     of a connection makes a 'PageInfo'.",
                    page_info.base_type().name()
                );
                let location = SchemaLocation::of_field(page_info);
                context.report_error("CONNECTION_PAGE_INFO_OF_OTHER_TYPE", message, location);
            }
            Some(_) => {}
        }
    }
}

/// An `@edge` type needs a `node` that clients can see, and a `cursor` that is a text.
pub struct ConnectionEdgeStructureRule;
impl ValidationRule for ConnectionEdgeStructureRule {
    fn id(&self) -> &'static str {
        "ConnectionEdgeStructure"
    }
    fn description(&self) -> &'static str {
        "@edge types must have a 'node' field and a 'cursor' field of type String"
    }
    fn visit_object<'s>(&self, context: &mut ValidationContext<'s>, object: TypeDef<'s>) {
        if !object.has_applied_directive("edge") {
            return;
        }
        let name = object.name();
        match object.field("node") {
            None => {
                let message = format!("@edge type '{name}' must have a 'node' field.");
                context.report_error("EDGE_MISSING_NODE_FIELD", message, SchemaLocation::of_type(object));
            }
            Some(node) if node.base_type().name() == "BackingData" => {
                let message = format!(
                    "The 'node' field of @edge type '{name}' cannot be BackingData, which clients and other modules \
                     do not see."
                );
                context.report_error("EDGE_NODE_IS_BACKING_DATA", message, SchemaLocation::of_field(node));
            }
            Some(_) => {}
        }
        match object.field("cursor") {
            None => {
                let message = format!("@edge type '{name}' must have a 'cursor' field, such as cursor: String!.");
                context.report_error("EDGE_MISSING_CURSOR_FIELD", message, SchemaLocation::of_type(object));
            }
            Some(cursor) if !is_text(cursor, cursor.ty()) => {
                let message =
                    format!("@edge type '{name}' must have a 'cursor' field of type String or ID, without @idOf.");
                context.report_error("EDGE_CURSOR_NOT_A_STRING", message, SchemaLocation::of_field(cursor));
            }
            Some(_) => {}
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
        let of_type = || SchemaLocation::of_type(page_info);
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
            } else if is_cursor && !is_text(field, field.ty()) {
                let message = format!("PageInfo type '{name}'.{field_name} must be a String or an ID without @idOf.");
                context.report_error("PAGE_INFO_CURSOR_NOT_A_STRING", message, location);
            } else if !is_cursor
                && (field.ty().is_nullable() || field.ty().is_list() || field.base_type().name() != "Boolean")
            {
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
            // `PageInfo` itself can be from CortenQL. The mistake is in what makes it implement the interface.
            let file = page_info.extensions().find(|it| it.supers().next().is_some()).and_then(|it| it.source_name());
            let location = SchemaLocation::new(&[page_info.name()]).in_file(file);
            context.report_error("PAGE_INFO_IMPLEMENTS_INTERFACE", message, location);
        }
        let unions: Vec<_> = page_info.unions().collect();
        if let Some(union) = unions.first() {
            let names = quoted(unions.iter().map(|union| union.name()));
            let message = format!("{start} must not be a member of any union, but is a member of: {names}.");
            context.report_error("PAGE_INFO_IN_UNION", message, SchemaLocation::of_type(*union));
        }
    }
}

/// The pagination arguments of a field that returns a connection are nullable, and of the usual types. If a client can
/// page in both directions, neither has a default value, since a client cannot ask for both at once.
pub struct ConnectionArgumentsRule;
impl ValidationRule for ConnectionArgumentsRule {
    fn id(&self) -> &'static str {
        "ConnectionArguments"
    }
    fn description(&self) -> &'static str {
        "Pagination arguments on @connection-returning fields must be nullable, first and last of type Int, after \
         and before of type String. With both directions they have no default value"
    }
    fn visit_field_arg<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>, arg: Arg<'s>) {
        let ty = arg.ty();
        let (expected, fits) = match arg.name() {
            "first" | "last" => ("Int", !ty.is_list() && ty.base_type == "Int"),
            "after" | "before" => ("String, or ID without @idOf", is_text(arg, ty)),
            _ => return,
        };
        if !is_connection(field.base_type()) {
            return;
        }
        let start = format!("Connection argument '{}' on field '{}' must be", arg.name(), field.coordinate());
        let location = || SchemaLocation::of_field_arg(field, arg);
        if !ty.is_nullable() {
            let message = format!(
                "{start} nullable to satisfy the ConnectionArguments interface, but it is declared as non-null."
            );
            context.report_error("CONNECTION_ARG_MUST_BE_NULLABLE", message, location());
        }
        if !fits {
            let message = format!("{start} of type {expected}.");
            context.report_error("CONNECTION_ARG_HAS_WRONG_TYPE", message, location());
        }
        let others = match arg.name() {
            "first" | "after" => ["last", "before"],
            _ => ["first", "after"],
        };
        let has_default = arg.default_value().is_some_and(|value| *value != Literal::Null);
        if let Some(other) = field.args().map(|arg| arg.name()).find(|name| has_default && others.contains(name)) {
            let message = format!(
                "{start} without a default value, because the field also has '{other}'. A client cannot page in both \
                 directions at once, so every request with '{other}' would fail."
            );
            context.report_error("CONNECTION_ARG_HAS_DEFAULT", message, location());
        }
    }
}
