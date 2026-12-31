//! Decides what clients see of a schema: which members each type keeps, and which types go.
//!
//! [`members_for_everybody`] and [`members_in_scopes`] pick the members, and [`VisibleSchema::new`] removes the types
//! that have nothing useful left. `scoped_schema_builder` calls them, and `definition_filter` applies the result
//! to the definitions.
use std::collections::{BTreeSet, HashMap, HashSet};

use apollo_compiler::schema::ExtendedType;
use apollo_compiler::Name;
use cortenql_errors::error::Error;

use crate::graphql_schema::{children_of_type, ChildKey, GraphQLSchema, SchemaChild};
use crate::schema_scope_validation_error::SchemaScopeValidationError;
use crate::scope_directive_parser::{is_inaccessible_child, ScopeDirectiveParser};

/// The fields, values and other members of each type. Scalars have none and are left out.
pub(crate) type Members = HashMap<Name, Vec<SchemaChild>>;

/// What clients see of a schema.
#[derive(Debug, Clone)]
pub(crate) struct VisibleSchema {
    /// The members that each type keeps. Those that refer to a removed type go too.
    pub(crate) members: Members,
    /// The types that are removed, with every member elsewhere that refers to them.
    pub(crate) removed_types: HashSet<Name>,
}

impl VisibleSchema {
    /// Removes the types that have nothing useful left.
    ///
    /// Without a type, others can have nothing left either. So this looks at all types again until none is removed,
    /// and the result does not depend on the order of the types.
    pub(crate) fn new(members: Members) -> Self {
        let mut removed_types = HashSet::new();
        loop {
            let removed_before = removed_types.len();
            for (name, members) in &members {
                if !members.iter().any(|member| is_useful(member, name, &removed_types)) {
                    removed_types.insert(name.clone());
                }
            }
            if removed_types.len() == removed_before {
                return Self { members, removed_types };
            }
        }
    }
}

/// Whether a member of the type `owner` leads to something: not to a removed type, and not only back to `owner`.
fn is_useful(member: &SchemaChild, owner: &Name, removed_types: &HashSet<Name>) -> bool {
    member.referenced_type().is_none_or(|type_name| type_name != owner && !removed_types.contains(type_name))
}

/// All members of the types of a schema, without the types that GraphQL itself defines.
pub(crate) fn all_members(schema: &GraphQLSchema) -> Members {
    let types = schema.types.iter().filter(|(_, type_definition)| !type_definition.is_built_in());
    types.filter_map(|(name, type_definition)| Some((name.clone(), children_of_type(type_definition)?))).collect()
}

/// All members except the inaccessible fields.
pub(crate) fn members_for_everybody(schema: &GraphQLSchema) -> Members {
    let mut members = all_members(schema);
    for members in members.values_mut() {
        members.retain(|member| !is_inaccessible_child(member));
    }
    members
}

/// The members that are in at least one of `scopes`. Inaccessible fields are in none.
///
/// Fails if a `@scope` of any type is wrong. `scopes_of` reads them.
pub(crate) fn members_in_scopes(
    schema: &GraphQLSchema,
    scopes: &BTreeSet<String>,
    scopes_of: &ScopeDirectiveParser,
) -> Result<Members, Error> {
    let mut visible = Members::new();
    for (name, type_definition) in schema.types.iter().filter(|(_, type_definition)| !type_definition.is_built_in()) {
        let Some(metadata) = scopes_of.metadata_for_type(name)? else { continue };
        let mut in_scope: HashSet<&ChildKey> = HashSet::new();
        for scope in scopes {
            in_scope.extend(metadata.elements_for_scopes.get(scope).into_iter().flatten());
        }
        let mut members = children_of_type(type_definition).unwrap_or_default();
        members.retain(|member| in_scope.contains(&member.key()));
        visible.insert(name.clone(), members);
    }
    Ok(visible)
}

/// Fails if a type that a directive needs is not in all of `valid_scopes`. Every client sees all directives, so nobody
/// may miss the types of their arguments, nor the types that these refer to.
pub(crate) fn check_types_of_directives(
    schema: &GraphQLSchema,
    valid_scopes: &BTreeSet<String>,
    scopes_of: &ScopeDirectiveParser,
) -> Result<(), Error> {
    let arguments = schema.directive_definitions.values().flat_map(|directive| &directive.arguments);
    let mut pending: Vec<Name> = arguments.map(|argument| argument.ty.inner_named_type().clone()).collect();
    let mut checked = HashSet::new();
    while let Some(name) = pending.pop() {
        if !checked.insert(name.clone()) {
            continue;
        }
        let Some(metadata) = scopes_of.metadata_for_type(&name)? else { continue };
        if !metadata.elements_for_scopes.keys().eq(valid_scopes) {
            let registry = schema.registry();
            let location = registry.source_location(registry.get_type(&name).and_then(|d| d.location()));
            return Err(SchemaScopeValidationError::directive_retained_type(&name, location).into());
        }
        pending.extend(types_below(&schema.types[&name]));
    }
    Ok(())
}

/// The types that the members of a type refer to.
fn types_below(type_definition: &ExtendedType) -> Vec<Name> {
    let members = children_of_type(type_definition).unwrap_or_default();
    members.iter().filter_map(SchemaChild::referenced_type).cloned().collect()
}
