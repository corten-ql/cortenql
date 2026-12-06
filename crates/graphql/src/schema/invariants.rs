//! Checks what should be true for every schema.
use std::collections::HashSet;
use std::fmt;

use crate::schema::viaduct_schema::{Definition, TypeDef, TypeDefKind, ViaductSchema};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SchemaInvariantOptions {
    /// Whether objects, interfaces, inputs and unions may have no members.
    pub allow_empty_types: bool,
}

/// Upstream also checks that the parts of a schema refer to each other consistently. Here they cannot
/// do otherwise: a [`ViaductSchema`] with dangling names does not exist, and it derives the rest.
pub fn check_viaduct_schema_invariants(
    schema: &ViaductSchema,
    check: &mut Violations,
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

fn check_type(def: TypeDef<'_>, check: &mut Violations, options: SchemaInvariantOptions) {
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

/// Collects failed checks instead of stopping at the first one.
#[derive(Debug, Default)]
pub struct Violations {
    context: Vec<String>,
    failures: Vec<Violation>,
}
impl Violations {
    pub fn is_empty(&self) -> bool {
        self.failures.is_empty()
    }
    pub fn iter(&self) -> std::slice::Iter<'_, Violation> {
        self.failures.iter()
    }
    pub fn to_multiline_string(&self, dst: &mut String) {
        self.failures.iter().for_each(|failure| failure.to_multiline_string(dst));
    }
    /// Panics with every failure, one per line.
    #[cfg(test)]
    #[track_caller]
    pub(crate) fn assert_empty(&self) {
        let all: Vec<String> = self.failures.iter().map(ToString::to_string).collect();
        assert!(all.is_empty(), "{}", all.join("\n"));
    }

    fn with_context(&mut self, context: &str, body: impl FnOnce(&mut Self)) {
        self.context.push(context.to_owned());
        body(self);
        self.context.pop();
    }
    fn check(&mut self, passed: bool, details: impl FnOnce() -> Option<String>, label: &str) {
        if !passed {
            let context = self.context.join(".");
            self.failures.push(Violation { context, label: label.to_owned(), details: details() });
        }
    }
    fn is_false(&mut self, actual: bool, label: &str) {
        self.check(!actual, || None, label);
    }
    fn is_equal_to(&mut self, expected: &str, actual: &str, label: &str) {
        let details = || Some(format!("{expected} (expected) is not equal to {actual} (actual)"));
        self.check(expected == actual, details, label);
    }
    fn contains_no_duplicates(&mut self, actual: &[&str], label: &str) {
        let mut found = HashSet::new();
        let duplicates: Vec<&str> = actual.iter().copied().filter(|it| !found.insert(*it)).collect();
        let details = || Some(format!("Duplicate elements: {}", duplicates.join(", ")));
        self.check(duplicates.is_empty(), details, label);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub context: String,
    pub label: String,
    pub details: Option<String>,
}
impl Violation {
    fn to_multiline_string(&self, dst: &mut String) {
        dst.push_str(&self.label);
        if !self.context.is_empty() {
            dst.push_str("\n    Context: ");
            dst.push_str(&self.context);
        }
        if let Some(details) = &self.details {
            dst.push_str("\n    ");
            dst.push_str(&details.replace('\n', "\n    "));
        }
        dst.push('\n');
    }
}
impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.context.is_empty() {
            write!(f, "{}: ", self.context)?;
        }
        f.write_str(&self.label)?;
        self.details.iter().try_for_each(|details| write!(f, " ({details})"))
    }
}
