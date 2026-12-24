//! Rules for types with `@namespaceType`, which group fields below a root type.
use super::{SchemaLocation, ValidationContext, ValidationRule};
use crate::schema::cortenql_schema::{Definition, Field, TypeDef};

/// The names of those directives on the field that are in the list, each once, like `@a, @b`.
pub(super) fn conflicting_directives(field: Field<'_>, conflicting: &[String]) -> Option<String> {
    let mut names: Vec<String> = vec![];
    for applied in field.applied_directives() {
        let name = format!("@{}", applied.name);
        if conflicting.contains(&applied.name) && !names.contains(&name) {
            names.push(name);
        }
    }
    (!names.is_empty()).then(|| names.join(", "))
}

/// Exactly one field returns a namespace. That field is in a root type or another namespace, is
/// nullable, and has no list, arguments or resolver. A namespace is in no union, it is neither a
/// connection nor an edge, and it does not contain itself.
pub struct NamespaceTypeConstraintsRule {
    /// The directives that would give the field another resolver than that of the engine.
    pub conflicting_field_directives: Vec<String>,
}
impl Default for NamespaceTypeConstraintsRule {
    fn default() -> Self {
        Self { conflicting_field_directives: vec!["resolver".into()] }
    }
}
/// Whether the type has `@namespaceType`.
fn is_namespace(def: TypeDef<'_>) -> bool {
    def.has_applied_directive("namespaceType")
}
impl ValidationRule for NamespaceTypeConstraintsRule {
    fn id(&self) -> &'static str {
        "NamespaceTypeConstraints"
    }
    fn description(&self) -> &'static str {
        "@namespaceType types must have no-arg, non-list, nullable fields, a single namespace/root parent, no \
         conflicting resolver directives, and must not also be @connection or @edge types"
    }
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        let def = field.base_type();
        if !is_namespace(def) {
            return;
        }
        let parent = field.containing_def();
        let start = format!("Field {} has @namespaceType type '{}'", field.coordinate(), def.name());
        let mut report = |code, rest: &str| {
            context.report_error(code, format!("{start}{rest}"), SchemaLocation::of_field(field));
        };
        if field.has_args() {
            let rest = " but has arguments. Fields with @namespaceType types cannot take arguments.";
            report("NAMESPACE_TYPE_FIELD_HAS_ARGS", rest);
        }
        if field.ty().is_list() {
            report("NAMESPACE_TYPE_FIELD_IS_LIST", " as a list. @namespaceType types cannot appear in lists.");
        }
        if !field.ty().is_nullable() {
            report("NAMESPACE_TYPE_FIELD_IS_NON_NULL", " but is non-null. Namespace fields must be nullable.");
        }
        let schema = parent.schema();
        let is_root = [schema.query_type(), schema.mutation_type()].contains(&Some(parent));
        if !is_root && !is_namespace(parent) {
            let rest =
                format!(", but '{}' is not the root query/mutation type nor a @namespaceType type.", parent.name());
            report("NAMESPACE_TYPE_INVALID_PARENT", &rest);
        }
        if let Some(names) = conflicting_directives(field, &self.conflicting_field_directives) {
            let rest = format!(
                " but also carries directive(s) that conflict with synthetic namespace resolution: {names}. Remove \
                 the conflicting directive(s) — fields returning a namespace type are resolved by an \
                 engine-registered synthetic namespace resolver. Apply these directives to a concrete child field \
                 instead."
            );
            report("NAMESPACE_TYPE_FIELD_HAS_CONFLICTING_RESOLVER", &rest);
        }
    }
    fn visit_union<'s>(&self, context: &mut ValidationContext<'s>, union: TypeDef<'s>) {
        for member in union.possible_object_types().into_iter().filter(|it| is_namespace(*it)) {
            let message = format!(
                "@namespaceType type '{}' is a member of union '{}'. @namespaceType types cannot appear in unions.",
                member.name(),
                union.name()
            );
            context.report_error("NAMESPACE_TYPE_IN_UNION", message, SchemaLocation::new(&[union.name()]));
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
        let users = context.reverse_schema().inbound_fields(object).expect("the type is in this schema");
        if users.len() != 1 {
            let start = format!("@namespaceType type '{name}' must be referenced by exactly one field, but is");
            let message = if users.is_empty() {
                format!("{start} not referenced by any field.")
            } else {
                let all: Vec<_> = users.iter().map(|field| field.coordinate()).collect();
                format!("{start} referenced by {}: {}.", users.len(), all.join(", "))
            };
            context.report_error("NAMESPACE_TYPE_PARENT_COUNT_NOT_ONE", message, SchemaLocation::new(&[name]));
        }
        // Up through the only parent of each namespace. Where one does not have a single parent is reported there.
        let (mut current, mut path) = (object, vec![]);
        while let [field] = context.reverse_schema().inbound_fields(current).expect("the type is in this schema")[..] {
            current = field.containing_def();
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
            if !is_namespace(current) || path.len() > context.schema().types().count() {
                break;
            }
        }
    }
}
