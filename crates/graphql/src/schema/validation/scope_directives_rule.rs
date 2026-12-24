//! Rules for `@scope` and `@inaccessible`.
use std::collections::BTreeSet;

use super::{SchemaLocation, ValidationContext, ValidationRule};
use crate::schema::cortenql_schema::{AppliedDirective, Definition, Extension, Field, TypeDef, TypeDefKind};

/// The suffix of the private version of a scope.
const PRIVATE_SUFFIX: &str = ":private";
/// The scope that stands for all scopes.
const WILDCARD: &str = "*";

/// A field with `@inaccessible` is in an object, not from an interface, and returns a scalar.
///
/// With `validate_scope_consistency`, also: extensions do not add scopes to a type, the extension of a
/// union has exactly the scopes that the union shares with the new member, and an object or interface
/// has fields in all of its scopes, and all fields of its interfaces in the scopes it implements them.
pub struct ScopeDirectivesRule {
    /// Whether to check the scopes of extensions, unions, fields and interfaces against each other as well.
    pub validate_scope_consistency: bool,
}
impl ValidationRule for ScopeDirectivesRule {
    fn id(&self) -> &'static str {
        "ScopeDirectives"
    }
    fn description(&self) -> &'static str {
        "Validates @scope and @inaccessible directives and scoped schema membership consistency"
    }
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        if !field.has_applied_directive("inaccessible") {
            return;
        }
        let start = format!("Field {} has @inaccessible but", field.coordinate());
        let mut report = |code, rest: &str| {
            context.report_error(code, format!("{start} {rest}"), SchemaLocation::of_field(field));
        };
        if field.containing_def().is_interface() {
            let rest = "is declared on an interface. @inaccessible is not allowed on interface fields.";
            report("INACCESSIBLE_INTERFACE_FIELD", rest);
        }
        if field.is_override() {
            let rest =
                "implements an interface field. @inaccessible is not allowed on fields inherited from interfaces.";
            report("INACCESSIBLE_IMPLEMENTED_INTERFACE_FIELD", rest);
        }
        if field.base_type().kind() != TypeDefKind::Scalar {
            let rest = format!(
                "returns non-scalar type {}. @inaccessible fields may only return scalar or BackingData types.",
                field.base_type().name()
            );
            report("INACCESSIBLE_FIELD_TYPE_NOT_SCALAR", &rest);
        }
    }
    fn visit_type_def<'s>(&self, context: &mut ValidationContext<'s>, def: TypeDef<'s>) {
        if !self.validate_scope_consistency || def.name().starts_with("__") {
            return;
        }
        check_extensions_add_no_scope(context, def);
        match def.kind() {
            TypeDefKind::Union => check_union(context, def),
            TypeDefKind::Object | TypeDefKind::Interface => check_output_record(context, def),
            _ => {}
        }
    }
}

/// Reports each extension whose `@scope` names a scope that the definition of the type does not have.
fn check_extensions_add_no_scope<'s>(context: &mut ValidationContext<'s>, def: TypeDef<'s>) {
    let allowed = expanded_scopes(def.base());
    if allowed.contains(WILDCARD) {
        return;
    }
    for extension in def.extensions().skip(1) {
        let scopes = scopes(extension).unwrap_or_default();
        if !scopes.iter().all(|scope| allowed.contains(*scope)) {
            let message = format!(
                "Extension definition on type {} cannot expand scope from {} to {}",
                def.name(),
                show_scopes(def.base()),
                show(&scopes)
            );
            context.report_error("SCOPE_EXTENSION_EXPANDS_BASE", message, location_of(extension));
        }
    }
}

/// Reports each union extension whose scopes are not exactly those the union shares with the member it adds.
fn check_union<'s>(context: &mut ValidationContext<'s>, union: TypeDef<'s>) {
    let union_scopes = expanded_scopes(union.base());
    for extension in union.extensions().skip(1) {
        let extension_scopes = expanded_scopes(extension);
        for member in extension.union_members() {
            let shared: BTreeSet<_> = union_scopes.intersection(&expanded_scopes(member.base())).cloned().collect();
            if shared != extension_scopes {
                let message = format!(
                    "Extension definition on union type {union} has scopes {} that is not the intersection of \
                     {union} scopes {} and {} scopes {}",
                    show_scopes(extension),
                    show_scopes(union.base()),
                    member.name(),
                    show_scopes(member.base()),
                    union = union.name()
                );
                let location = location_of(extension);
                context.report_error("UNION_EXTENSION_SCOPE_INTERSECTION_MISMATCH", message, location);
            }
        }
    }
}

/// Checks an object or interface: each scope of its definition has a field, an extension without `@scope`
/// adds nothing that needs one, and an extension that implements an interface stays within the scopes the
/// type shares with that interface.
fn check_output_record<'s>(context: &mut ValidationContext<'s>, def: TypeDef<'s>) {
    let name = def.name();
    let keyword = if def.is_interface() { "interface" } else { "type" };
    let def_scopes = expanded_scopes(def.base());

    let mut seen = vec![];
    for scope in scopes(def.base()).unwrap_or_default() {
        if scope == WILDCARD || seen.contains(&scope) {
            continue;
        }
        seen.push(scope);
        let is_declared_in_scope = |field: Field<'_>| {
            !is_inaccessible(field) && includes_scope(field.containing_extension().applied_directives(), scope)
        };
        if !def.fields().any(is_declared_in_scope) {
            let message = format!("{keyword} {name} declares scope {scope} but has no fields in that scope");
            context.report_error("OBJECT_OR_INTERFACE_SCOPE_WITHOUT_FIELDS", message, location_of(def.base()));
        }
    }

    for extension in def.extensions().skip(1) {
        if !extension.has_applied_directive("scope") {
            check_needs_no_scope(context, extension, keyword);
        }
        let extension_scopes = scopes(extension).unwrap_or_default();
        for parent in extension.supers() {
            let parent_scopes = expanded_scopes(parent.base());
            let is_shared = |scope: &&str| def_scopes.contains(*scope) && parent_scopes.contains(*scope);
            if !extension_scopes.iter().all(is_shared) {
                let message = format!(
                    "Extension definition on {name} that implements interface {parent} has scopes {} that is not a \
                     subset of the intersection of {name} scopes {} and {parent} scopes {}",
                    show(&extension_scopes),
                    show_scopes(def.base()),
                    show_scopes(parent.base()),
                    parent = parent.name()
                );
                let location = location_of(extension);
                context.report_error("IMPLEMENTED_INTERFACE_EXTENSION_SCOPE_MISMATCH", message, location);
            }
            check_interface_fields_are_in_scope(context, def, parent, &extension_scopes);
        }
    }
}

/// An extension without `@scope` may only add fields that are in no scope at all.
fn check_needs_no_scope(context: &mut ValidationContext<'_>, extension: Extension<'_>, keyword: &str) {
    let fields: Vec<_> = extension.fields().filter(|field| !is_inaccessible(*field)).map(Field::name).collect();
    let interfaces: Vec<_> = extension.supers().map(TypeDef::name).collect();
    let mut added = vec![];
    if !fields.is_empty() {
        added.push(format!("accessible field(s): [{}]", fields.join(", ")));
    }
    if !interfaces.is_empty() {
        added.push(format!("implemented interface(s): [{}]", interfaces.join(", ")));
    }
    if !added.is_empty() {
        let message = format!(
            "Extension definition on {keyword} {} must declare @scope because it adds {}.",
            extension.def().name(),
            added.join(" and ")
        );
        let location = location_of(extension);
        context.report_error("OBJECT_OR_INTERFACE_EXTENSION_SCOPE_DIRECTIVE_MISSING", message, location);
    }
}

fn check_interface_fields_are_in_scope(
    context: &mut ValidationContext<'_>,
    def: TypeDef<'_>,
    interface: TypeDef<'_>,
    scopes: &[&str],
) {
    for declared in interface.fields().filter(|field| !is_inaccessible(*field)) {
        let Some(field) = def.field(declared.name()) else { continue };
        for scope in scopes {
            let base_type = field.base_type();
            let is_in_scope = !is_inaccessible(field)
                && includes_scope(field.containing_extension().applied_directives(), scope)
                && (base_type.kind() == TypeDefKind::Scalar || includes_scope(base_type.applied_directives(), scope));
            if !is_in_scope {
                let message = format!(
                    "{} is required to implement {}, but is not in scope {scope}",
                    field.coordinate(),
                    interface.name()
                );
                let location = SchemaLocation::of_field(field);
                context.report_error("IMPLEMENTED_INTERFACE_FIELD_SCOPE_MISSING", message, location);
            }
        }
    }
}

/// The location of the type, in the file of this extension.
fn location_of(extension: Extension<'_>) -> SchemaLocation {
    SchemaLocation::new(&[extension.def().name()]).in_file(extension.source_name())
}

/// Whether the field is never in a scoped schema.
fn is_inaccessible(field: Field<'_>) -> bool {
    field.has_applied_directive("inaccessible")
        || field.has_applied_directive("parent")
        || field.base_type().name() == "BackingData"
}

fn scopes_in(applied: &AppliedDirective) -> impl Iterator<Item = &str> {
    let to = applied.arguments.get("to").and_then(|to| to.as_list()).filter(|_| applied.name == "scope");
    to.unwrap_or_default().iter().filter_map(|scope| scope.as_str())
}
/// What is in a scope is in its private version as well.
fn includes_scope<'a>(directives: impl IntoIterator<Item = &'a AppliedDirective>, scope: &str) -> bool {
    let public = scope.strip_suffix(PRIVATE_SUFFIX).unwrap_or(scope);
    directives.into_iter().flat_map(scopes_in).any(|it| it == scope || it == public || it == WILDCARD)
}
/// `None` without `@scope`.
fn scopes(extension: Extension<'_>) -> Option<Vec<&str>> {
    let is_scoped = extension.has_applied_directive("scope");
    is_scoped.then(|| extension.applied_directives().iter().flat_map(scopes_in).collect())
}
/// The scopes and their private versions.
fn expanded_scopes(extension: Extension<'_>) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for scope in scopes(extension).unwrap_or_default() {
        all.insert(scope.to_owned());
        if !scope.ends_with(PRIVATE_SUFFIX) {
            all.insert(format!("{}{PRIVATE_SUFFIX}", scope.split(':').next().unwrap_or_default()));
        }
    }
    all
}
fn show(scopes: &[&str]) -> String {
    format!("[{}]", scopes.join(", "))
}
fn show_scopes(extension: Extension<'_>) -> String {
    scopes(extension).map_or("null".into(), |scopes| show(&scopes))
}
