//! Checks what should be true for every schema.
use vd_shared_invariants::failure_collector::FailureCollector;

use crate::viaduct_schema::{Definition, TypeDef, TypeDefKind, ViaductSchema};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SchemaInvariantOptions {
    /// Whether objects, interfaces, inputs and unions may have no members.
    pub allow_empty_types: bool,
}

/// Upstream also checks that the parts of a schema refer to each other consistently. Here they cannot
/// do otherwise: a [`ViaductSchema`] with dangling names does not exist, and it derives the rest.
pub fn check_viaduct_schema_invariants(
    schema: &ViaductSchema,
    check: &mut FailureCollector,
    options: SchemaInvariantOptions,
) {
    for (name, def) in schema.data().types.iter().zip(schema.types()).map(|((name, _), def)| (name, def)) {
        check.with_context(name, |check| {
            check.is_equal_to(name.as_str(), def.name(), "NAMES_SET");
            check_type(def, check, options);
        });
    }
    for (name, directive) in schema.data().directives.iter().zip(schema.directives()).map(|((n, _), it)| (n, it)) {
        check.with_context(name, |check| {
            check.is_equal_to(name.as_str(), directive.name(), "DIRECTIVE_NAME");
            check.is_false(directive.allowed_locations().is_empty(), "DIRECTIVE_LOCATIONS_EMPTY");
        });
    }
}

fn check_type(def: TypeDef<'_>, check: &mut FailureCollector, options: SchemaInvariantOptions) {
    let members: Vec<_> = def.extensions().flat_map(|extension| extension.member_names()).collect();
    let supers: Vec<_> = def.supers().map(TypeDef::name).collect();
    check.contains_no_duplicates(&members, "EXTENSION_MEMBERS_NO_DUPLICATES");
    check.contains_no_duplicates(&supers, "EXTENSION_SUPERS_NO_DUPLICATES");
    for field in def.fields() {
        let args: Vec<_> = field.args().map(|arg| arg.name()).collect();
        check.with_context(field.name(), |check| {
            check.contains_no_duplicates(&args, "ARGS_NO_DUPLICATES");
        });
    }
    let label = match def.kind() {
        TypeDefKind::Scalar => return,
        TypeDefKind::Enum => "ENUM_VALUES_NOT_EMPTY",
        _ if options.allow_empty_types => return,
        TypeDefKind::Input => "INPUT_FIELDS_NOT_EMPTY",
        TypeDefKind::Interface => "INTERFACE_FIELDS_NOT_EMPTY",
        TypeDefKind::Object => "OBJECT_FIELDS_NOT_EMPTY",
        TypeDefKind::Union => "UNION_MEMBERS_NOT_EMPTY",
    };
    check.is_false(members.is_empty(), label);
}
