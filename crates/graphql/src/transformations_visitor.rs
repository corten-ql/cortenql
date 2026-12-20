//! Applies [`SchemaTransformations`] to a schema.
//!
//! This is the last step of building a schema view: the visitors of `scope_visitors` decide what stays, and
//! the functions here rewrite the `TypeDefinitionRegistry` accordingly. `scoped_schema_builder` then assembles
//! the result into a schema.
use std::collections::HashSet;

use apollo_compiler::ast::{Definition, InputValueDefinition};
use apollo_compiler::{Name, Node};

use crate::graphql_schema::{ChildKey, SchemaChild};
use crate::scope_directive_parser::members;
use crate::scope_visitors::SchemaTransformations;
use crate::type_definition_registry::TypeDefinitionRegistry;

/// Rebuilds the schema from its filtered definitions. Each member stays in the definition or
/// extension that declared it. Members that nothing declared go to the definition.
#[cfg(test)]
pub(crate) fn transform_schema(
    schema: &crate::graphql_schema::GraphQLSchema,
    transformations: &SchemaTransformations,
) -> Result<crate::graphql_schema::GraphQLSchema, cortenql_errors::throwable::Throwable> {
    let registry = transform_registry(schema.registry(), transformations);
    crate::graphql_schema::GraphQLSchema::make_unexecutable_schema(registry)
}

/// A copy of `registry` with the transformations applied.
///
/// Removed types go, with their extensions, their wiring as root types, and the arguments of directives
/// and fields that have their type. Each remaining type keeps the members listed for it, except those that
/// refer to a removed type. A member stays in the definition or extension that declared it, a listed
/// member that nothing declared goes to the base definition, and an extension left with neither members
/// nor directives is dropped. Types without changes are not touched.
pub(crate) fn transform_registry(
    registry: &TypeDefinitionRegistry,
    transformations: &SchemaTransformations,
) -> TypeDefinitionRegistry {
    let removed = &transformations.types_to_remove;
    let mut registry = registry.clone();
    registry.types_mut().retain(|name, _| !removed.contains(name));
    registry.extensions_mut().retain(|name, _| !removed.contains(name));
    registry.retain_root_types(|name| !removed.contains(name));
    for directive in registry.directive_definitions_mut() {
        if uses_removed_type(&directive.arguments, removed) {
            retain_arguments(&mut directive.make_mut().arguments, removed);
        }
    }
    for (name, children) in &transformations.element_children {
        let Some(definition) = registry.types_mut().get(name).cloned() else { continue };
        let extensions = registry.type_extensions(name).to_vec();
        let retained: HashSet<ChildKey> = children
            .iter()
            .filter(|child| child.referenced_type().is_none_or(|t| !removed.contains(t)))
            .map(SchemaChild::key)
            .collect();
        let declared: Vec<SchemaChild> = std::iter::once(&definition).chain(&extensions).flat_map(members).collect();
        let declared_keys: HashSet<ChildKey> = declared.iter().map(SchemaChild::key).collect();

        let arguments_change = declared
            .iter()
            .any(|child| matches!(child, SchemaChild::Field(field) if uses_removed_type(&field.arguments, removed)));
        if declared_keys == retained && !arguments_change {
            continue;
        }
        let keep = |definition: &Definition| {
            let mut kept = members(definition);
            kept.retain(|child| retained.contains(&child.key()));
            kept
        };
        let mut base = keep(&definition);
        let is_generated = |key: &ChildKey| retained.contains(key) && !declared_keys.contains(key);
        base.extend(children.iter().filter(|child| is_generated(&child.key())).cloned());
        registry.types_mut().insert(name.clone(), with_members(definition, base, removed));

        let extensions: Vec<Definition> = extensions
            .into_iter()
            .filter_map(|extension| {
                let kept = keep(&extension);
                let is_empty = kept.is_empty() && extension.directives().is_empty();
                (!is_empty).then(|| with_members(extension, kept, removed))
            })
            .collect();
        if extensions.is_empty() {
            registry.extensions_mut().shift_remove(name);
        } else {
            registry.extensions_mut().insert(name.clone(), extensions);
        }
    }
    registry
}

/// Whether any of `arguments` has a removed type.
fn uses_removed_type(arguments: &[Node<InputValueDefinition>], removed: &HashSet<Name>) -> bool {
    arguments.iter().any(|a| removed.contains(a.ty.inner_named_type()))
}

/// Drops the arguments that have a removed type.
fn retain_arguments(arguments: &mut Vec<Node<InputValueDefinition>>, removed: &HashSet<Name>) {
    arguments.retain(|a| !removed.contains(a.ty.inner_named_type()));
}

/// `definition` with its members replaced by `children`. Field arguments of a removed type are dropped.
/// Children of a kind that the definition cannot hold are ignored.
fn with_members(mut definition: Definition, children: Vec<SchemaChild>, removed: &HashSet<Name>) -> Definition {
    let (mut fields, mut input_fields, mut values, mut types) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for child in children {
        match child {
            SchemaChild::Field(mut field) => {
                if uses_removed_type(&field.arguments, removed) {
                    retain_arguments(&mut field.make_mut().arguments, removed);
                }
                fields.push(field);
            }
            SchemaChild::InputField(field) => input_fields.push(field),
            SchemaChild::EnumValue(value) => values.push(value),
            SchemaChild::Interface(name) | SchemaChild::UnionMember(name) => types.push(name),
        }
    }
    macro_rules! implementing {
        ($node:expr) => {{
            let node = $node.make_mut();
            node.fields = fields;
            node.implements_interfaces = types;
        }};
    }
    match &mut definition {
        Definition::ObjectTypeDefinition(node) => implementing!(node),
        Definition::ObjectTypeExtension(node) => implementing!(node),
        Definition::InterfaceTypeDefinition(node) => implementing!(node),
        Definition::InterfaceTypeExtension(node) => implementing!(node),
        Definition::InputObjectTypeDefinition(node) => node.make_mut().fields = input_fields,
        Definition::InputObjectTypeExtension(node) => node.make_mut().fields = input_fields,
        Definition::EnumTypeDefinition(node) => node.make_mut().values = values,
        Definition::EnumTypeExtension(node) => node.make_mut().values = values,
        Definition::UnionTypeDefinition(node) => node.make_mut().members = types,
        Definition::UnionTypeExtension(node) => node.make_mut().members = types,
        _ => {}
    }
    definition
}
