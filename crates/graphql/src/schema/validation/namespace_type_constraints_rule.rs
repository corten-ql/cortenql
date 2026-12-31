//! Rules for types with `@namespaceType`, which group fields below a root type.
use super::{SchemaLocation, ValidationContext, ValidationRule};
use crate::schema::cortenql_schema::{Definition, Field, TypeDef};

/// Exactly one field returns a namespace. That field is in a root type or another namespace, is
/// nullable, and has no list, arguments or resolver. A namespace is in no union, it is neither a
/// connection nor an edge, and it does not contain itself.
pub struct NamespaceTypeConstraintsRule;
/// Whether the type has `@namespaceType`.
fn is_namespace(def: TypeDef<'_>) -> bool {
    def.has_applied_directive("namespaceType")
}
impl ValidationRule for NamespaceTypeConstraintsRule {
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        let def = field.base_type();
        if !is_namespace(def) {
            return;
        }
        let parent = field.extension.def;
        let start = format!("Field {} has @namespaceType type '{}'", field.coordinate(), def.name());
        let mut report = |code, rest: &str| {
            context.report_error(code, format!("{start}{rest}"), SchemaLocation::of_field(field));
        };
        if field.has_args() {
            let rest = " but has arguments. Fields with @namespaceType types cannot take arguments.";
            report("NAMESPACE_TYPE_FIELD_HAS_ARGS", rest);
        }
        if field.data.field_type.is_list() {
            report("NAMESPACE_TYPE_FIELD_IS_LIST", " as a list. @namespaceType types cannot appear in lists.");
        }
        if !field.data.field_type.is_nullable() {
            report("NAMESPACE_TYPE_FIELD_IS_NON_NULL", " but is non-null. Namespace fields must be nullable.");
        }
        let schema = parent.schema;
        let is_root = [schema.query_type(), schema.mutation_type()].contains(&Some(parent));
        if !is_root && !is_namespace(parent) {
            let rest =
                format!(", but '{}' is not the root query/mutation type nor a @namespaceType type.", parent.name());
            report("NAMESPACE_TYPE_INVALID_PARENT", &rest);
        }
        if field.has_applied_directive("resolver") {
            let rest =
                " but also carries directive(s) that conflict with synthetic namespace resolution: @resolver. Remove \
                 the conflicting directive(s) — fields returning a namespace type are resolved by an \
                 engine-registered synthetic namespace resolver. Apply these directives to a concrete child field \
                 instead.";
            report("NAMESPACE_TYPE_FIELD_HAS_CONFLICTING_RESOLVER", rest);
        }
    }
    fn visit_union<'s>(&self, context: &mut ValidationContext<'s>, union: TypeDef<'s>) {
        for member in union.possible_object_types().into_iter().filter(|it| is_namespace(*it)) {
            let message = format!(
                "@namespaceType type '{}' is a member of union '{}'. @namespaceType types cannot appear in unions.",
                member.name(),
                union.name()
            );
            context.report_error("NAMESPACE_TYPE_IN_UNION", message, SchemaLocation::of_type(union));
        }
    }
    fn visit_object<'s>(&self, context: &mut ValidationContext<'s>, object: TypeDef<'s>) {
        if !is_namespace(object) {
            return;
        }
        let name = object.name();
        for directive in ["connection", "edge"].into_iter().filter(|it| object.has_applied_directive(it)) {
            let message = format!(
                "@namespaceType type '{name}' also has @{directive}. A namespace container cannot also be a Relay \
                 connection or edge type — remove one of the two directives."
            );
            let location = SchemaLocation::of_type(object);
            context.report_error("NAMESPACE_TYPE_HAS_CONFLICTING_DIRECTIVE", message, location);
        }
        let fields_by_type = context.fields_by_type.clone();
        let users_of = |def: TypeDef<'s>| fields_by_type.get(def.name()).map_or(&[][..], Vec::as_slice);
        let users = users_of(object);
        if users.len() != 1 {
            let start = format!("@namespaceType type '{name}' must be referenced by exactly one field, but is");
            let message = if users.is_empty() {
                format!("{start} not referenced by any field.")
            } else {
                let all: Vec<_> = users.iter().map(|field| field.coordinate()).collect();
                format!("{start} referenced by {}: {}.", users.len(), all.join(", "))
            };
            context.report_error("NAMESPACE_TYPE_PARENT_COUNT_NOT_ONE", message, SchemaLocation::of_type(object));
        }
        // Up through the only parent of each namespace. Where one does not have a single parent is reported there.
        let (mut current, mut path) = (object, vec![]);
        while let [field] = users_of(current) {
            current = field.extension.def;
            path.push(field.coordinate());
            if current == object {
                path.reverse();
                let message = format!(
                    "@namespaceType type '{name}' contains itself, through {}, so no root type leads to it.",
                    path.join(", ")
                );
                context.report_error("NAMESPACE_TYPE_CONTAINS_ITSELF", message, SchemaLocation::of_type(object));
                break;
            }
            // Another namespace that contains itself is reported for that one.
            if !is_namespace(current) || path.len() > context.schema.types().count() {
                break;
            }
        }
    }
}
