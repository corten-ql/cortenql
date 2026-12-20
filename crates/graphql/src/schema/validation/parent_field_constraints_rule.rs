//! Rules for fields with `@parent`, which return the object that the current one is below.
use std::collections::BTreeMap;

use super::namespace_type_constraints_rule::conflicting_directives;
use super::{SchemaLocation, ValidationContext, ValidationRule};
use crate::schema::cortenql_reverse_schema::CortenQLReverseSchema;
use crate::schema::cortenql_schema::{Definition, Field, TypeDef};

/// The field is in an object, not from an interface, and returns a composite type without a list. It
/// has neither arguments nor a resolver. All fields that lead to the object have to be in types that
/// fit, and a selective resolver must not make the parent, since it may leave out fields of it.
pub struct ParentFieldConstraintsRule {
    /// The directives that would give the field another resolver than that of the engine.
    pub conflicting_field_directives: Vec<String>,
}
impl Default for ParentFieldConstraintsRule {
    fn default() -> Self {
        Self { conflicting_field_directives: vec!["resolver".into()] }
    }
}
impl ValidationRule for ParentFieldConstraintsRule {
    fn id(&self) -> &'static str {
        "ParentFieldConstraints"
    }
    fn description(&self) -> &'static str {
        "@parent fields must be declared on object types and be no-arg, non-list composite fields without resolver \
         directives, selective parent producers, or incompatible parent producers"
    }
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        if !field.has_applied_directive("parent") {
            return;
        }
        let child = field.containing_def();
        let target = field.base_type();
        let target_name = target.name();
        let start = format!("Field {} is marked @parent", field.coordinate());
        let reverse = context.reverse_schema();
        let mut report = |code, rest: &str| {
            context.report_error(code, format!("{start}{rest}"), SchemaLocation::of_field(field));
        };
        if !child.kind().is_output() {
            let rest = ", but parent fields can only be declared on object types.";
            report("PARENT_FIELD_ON_NON_OUTPUT_TYPE", rest);
        }
        if child.is_interface() {
            let rest = ", but parent fields cannot be declared on interfaces. Remove the field from the interface \
                        contract and declare it only on object types.";
            report("PARENT_FIELD_ON_INTERFACE", rest);
        }
        if field.is_override() {
            let rest = " but implements an interface field. @parent is not allowed on fields inherited from \
                        interfaces.";
            report("PARENT_FIELD_IMPLEMENTED_INTERFACE_FIELD", rest);
        }
        if !target.kind().is_composite() {
            let rest = format!(
                " but returns '{target_name}'. @parent fields must return an object, interface, or union type."
            );
            report("PARENT_FIELD_TYPE_NOT_COMPOSITE", &rest);
        }
        if field.has_args() {
            report("PARENT_FIELD_HAS_ARGS", " but has arguments. @parent fields cannot take arguments.");
        }
        if field.ty().is_list() {
            report("PARENT_FIELD_IS_LIST", " but returns a list. @parent fields cannot return lists.");
        }
        if let Some(names) = conflicting_directives(field, &self.conflicting_field_directives) {
            let rest = format!(
                " but also carries directive(s) that override field resolution: {names}. Remove the explicit \
                 resolver directive — @parent fields are resolved by the engine."
            );
            report("PARENT_FIELD_HAS_CONFLICTING_RESOLVER", &rest);
        }
        if let Some(resolver) = nearest_selective_resolver(&reverse, target) {
            let rest = format!(
                " and returns '{target_name}', but the nearest resolver that can produce that parent type is \
                 selective: {resolver}. @parent fields cannot target parent objects produced by selective resolvers."
            );
            report("PARENT_FIELD_TARGET_HAS_SELECTIVE_RESOLVER", &rest);
        }
        if !child.kind().is_output_record() || !target.kind().is_composite() {
            return;
        }
        let producers: BTreeMap<_, _> = with_possible_objects(child)
            .into_iter()
            .flat_map(|def| producers_of(&reverse, def))
            .map(|field| (field.coordinate(), field))
            .collect();
        let targets = target.possible_object_types();
        let fits = |def: TypeDef<'_>| def.possible_object_types().iter().all(|it| targets.contains(it));
        if producers.is_empty() || !producers.values().all(|producer| fits(producer.containing_def())) {
            let names = match producers.is_empty() {
                true => "<none>".to_owned(),
                false => producers.keys().cloned().collect::<Vec<_>>().join(", "),
            };
            let rest = format!(
                " and returns '{target_name}', but '{}' must have at least one non-@parent producer field, and \
                 every producer's containing type must be compatible with '{target_name}'. Producer field(s): \
                 {names}.",
                child.name()
            );
            report("PARENT_FIELD_CHILD_HAS_AMBIGUOUS_PARENT", &rest);
        }
    }
}

/// The type itself, followed by the objects it can be if it is an interface or union.
fn with_possible_objects(def: TypeDef<'_>) -> Vec<TypeDef<'_>> {
    let others = def.possible_object_types().into_iter().filter(|it| *it != def);
    std::iter::once(def).chain(others).collect()
}
/// The output fields without `@parent` that return the type.
fn producers_of<'s>(reverse: &CortenQLReverseSchema<'s>, def: TypeDef<'s>) -> Vec<Field<'s>> {
    let mut fields = reverse.inbound_fields(def).expect("the type is in this schema");
    fields.retain(|it| !it.has_applied_directive("parent") && it.containing_def().kind().is_output_record());
    fields
}

/// The type or field whose selective resolver makes the type, if there is one.
fn nearest_selective_resolver<'s>(reverse: &CortenQLReverseSchema<'s>, target: TypeDef<'s>) -> Option<String> {
    if !target.kind().is_composite() {
        return None;
    }
    with_possible_objects(target).into_iter().find_map(|def| {
        if is_selective(def) {
            return Some(def.name().to_owned());
        }
        nearest_selective_field(reverse, def, &mut vec![def])
    })
}
/// `visited` has the types that were seen before. Going through one of them again finds nothing new.
fn nearest_selective_field<'s>(
    reverse: &CortenQLReverseSchema<'s>,
    def: TypeDef<'s>,
    visited: &mut Vec<TypeDef<'s>>,
) -> Option<String> {
    producers_of(reverse, def).into_iter().find_map(|field| {
        if field.has_applied_directive("resolver") {
            return is_selective(field).then(|| field.coordinate());
        }
        let parent = field.containing_def();
        if visited.contains(&parent) {
            return None;
        }
        visited.push(parent);
        nearest_selective_field(reverse, parent, visited)
    })
}
/// Whether the part has `@resolver(isSelective: true)`.
fn is_selective<'s>(part: impl Definition<'s>) -> bool {
    part.applied_directive("resolver").is_some_and(|resolver| {
        let is_true = |name| resolver.arguments.get(name).and_then(|value| value.as_bool()) == Some(true);
        ["isSelective", "selective"].into_iter().any(is_true)
    })
}
