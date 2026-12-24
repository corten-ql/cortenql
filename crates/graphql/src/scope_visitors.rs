//! The schema walk behind scope filtering, and the visitors that run on it.
//!
//! [`traverse`] visits the types of a schema and lets each [`SchemaVisitor`] record in a
//! [`SchemaTransformations`] which members a type keeps and which types go. `scoped_schema_builder` picks the
//! visitors for a view, and `transformations_visitor` applies the recorded changes to the definitions.
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use apollo_compiler::ast::InputValueDefinition;
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::Throwable;

use crate::graphql_schema::{get_children_for_type, ChildKey, GraphQLSchema, SchemaChild};
use crate::schema_scope_validation_error::SchemaScopeValidationError;
use crate::scope_directive_parser::{is_inaccessible_child, ElementScopeMetadata, ScopeDirectiveParser};

/// What the visitors decided: the members each type keeps, and the types to drop entirely.
#[derive(Debug, Clone, Default)]
pub struct SchemaTransformations {
    /// For each type that has members, the members it keeps. Visitors replace the entry of a type they filter.
    pub element_children: HashMap<Name, Vec<SchemaChild>>,
    /// The types that are dropped, along with every member elsewhere that refers to them.
    pub types_to_remove: HashSet<Name>,
}

impl SchemaTransformations {
    /// Starts with every type keeping all of its members.
    pub fn unchanged(schema: &GraphQLSchema) -> Self {
        let children = schema.types.iter().filter_map(|(name, ty)| Some((name.clone(), get_children_for_type(ty)?)));
        Self { element_children: children.collect(), types_to_remove: HashSet::new() }
    }
}

/// A type reached by the walk. Scalars are never visited, as they cannot have a scope.
pub struct VisitedType<'a> {
    /// The name of the type.
    pub name: &'a Name,
    /// The definition of the type in the schema, with its extensions folded in.
    pub ty: &'a ExtendedType,
    /// Whether the walk got here through a directive definition.
    pub retained_by_directive: bool,
}

/// A step of scope filtering or validation, run on every type that [`traverse`] reaches.
///
/// An `Err` from either method stops the walk.
pub trait SchemaVisitor {
    /// Called the first time the walk reaches a type, before the types it refers to.
    fn enter(&mut self, visited: &VisitedType, result: &mut SchemaTransformations) -> Result<(), Throwable>;

    /// Called once everything first reached through this type has been visited.
    fn leave(&mut self, _visited: &VisitedType, _result: &mut SchemaTransformations) -> Result<(), Throwable> {
        Ok(())
    }
}

/// Visits every type once, depth first, running the visitors in order on each.
///
/// [`TypeRemovalVisitor`] gives different answers for different orders, so this follows
/// graphql-java's `Traverser`. That one pushes groups of children on a stack, which means the
/// last group comes first: directive definitions, then all types by name, then the root types,
/// and within a type interfaces before fields and arguments before the field type.
pub fn traverse(
    schema: &GraphQLSchema,
    result: &mut SchemaTransformations,
    visitors: &mut [&mut dyn SchemaVisitor],
) -> Result<(), Throwable> {
    enum Step<'a> {
        Enter(&'a Name, bool),
        Leave(&'a Name, bool),
    }
    let roots = &schema.schema_definition;
    let roots = [&roots.subscription, &roots.mutation, &roots.query];
    let root_types: Vec<&Name> = roots.into_iter().flatten().map(|c| &c.name).collect();
    let mut other_types: Vec<&Name> = schema
        .types
        .iter()
        .filter(|(name, ty)| !ty.is_built_in() && !root_types.contains(name))
        .map(|(name, _)| name)
        .collect();
    other_types.sort();

    // Directives applied to types need no step of their own: directive definitions come first.
    let directive_types = schema.directive_definitions.values().flat_map(|d| argument_types(&d.arguments));
    let mut stack: Vec<Step> = directive_types
        .map(|name| Step::Enter(name, true))
        .chain(other_types.into_iter().chain(root_types).map(|name| Step::Enter(name, false)))
        .collect();
    stack.reverse();

    let mut seen: HashSet<&Name> = HashSet::new();
    while let Some(step) = stack.pop() {
        let (name, retained_by_directive, entering) = match step {
            Step::Enter(name, retained) => (name, retained, true),
            Step::Leave(name, retained) => (name, retained, false),
        };
        let Some(ty) = schema.types.get(name).filter(|ty| !ty.is_scalar()) else { continue };
        let visited = VisitedType { name, ty, retained_by_directive };
        if !entering {
            visitors.iter_mut().try_for_each(|v| v.leave(&visited, result))?;
        } else if seen.insert(name) {
            visitors.iter_mut().try_for_each(|v| v.enter(&visited, result))?;
            stack.push(Step::Leave(name, retained_by_directive));
            stack.extend(referenced_types(ty).into_iter().rev().map(|name| Step::Enter(name, retained_by_directive)));
        }
    }
    Ok(())
}

/// The named types of the arguments, without list and non-null wrappers.
fn argument_types(arguments: &[Node<InputValueDefinition>]) -> impl Iterator<Item = &Name> {
    arguments.iter().map(|a| a.ty.inner_named_type())
}

/// The types a type refers to, in visiting order: interfaces first, then for each field its argument
/// types and its own type. Unions list their members, input objects the types of their fields.
fn referenced_types(ty: &ExtendedType) -> Vec<&Name> {
    let (interfaces, fields) = match ty {
        ExtendedType::Object(t) => (&t.implements_interfaces, &t.fields),
        ExtendedType::Interface(t) => (&t.implements_interfaces, &t.fields),
        ExtendedType::Union(t) => return t.members.iter().map(|m| &m.name).collect(),
        ExtendedType::InputObject(t) => return t.fields.values().map(|f| f.ty.inner_named_type()).collect(),
        ExtendedType::Scalar(_) | ExtendedType::Enum(_) => return Vec::new(),
    };
    let mut types: Vec<&Name> = interfaces.iter().map(|i| &i.name).collect();
    for field in fields.values() {
        types.extend(argument_types(&field.arguments));
        types.push(field.ty.inner_named_type());
    }
    types
}

/// Looks up the scopes of a type. Normally [`ScopeDirectiveParser::metadata_for_type`].
pub type MetadataLookup<'a> = dyn Fn(&str) -> Result<Option<Rc<ElementScopeMetadata>>, Throwable> + 'a;

/// Keeps only the members that belong to one of the applied scopes.
pub struct FilterChildrenVisitor<'a> {
    /// The scopes of the view being built.
    pub applied_scopes: &'a BTreeSet<String>,
    /// Where to get the scopes of a type. A type without metadata is left unchanged.
    pub metadata: &'a MetadataLookup<'a>,
    /// Whether inaccessible members of the applied scopes are kept as well.
    pub include_inaccessible_fields: bool,
}

impl SchemaVisitor for FilterChildrenVisitor<'_> {
    fn enter(&mut self, visited: &VisitedType, result: &mut SchemaTransformations) -> Result<(), Throwable> {
        let Some(metadata) = (self.metadata)(visited.name)? else { return Ok(()) };
        let mut in_scope: HashSet<&ChildKey> = HashSet::new();
        for scope in self.applied_scopes {
            in_scope.extend(metadata.elements_for_scopes.get(scope).into_iter().flatten());
            if self.include_inaccessible_fields {
                in_scope.extend(metadata.inaccessible_elements_for_scopes.get(scope).into_iter().flatten());
            }
        }
        let mut children = get_children_for_type(visited.ty).unwrap_or_default();
        children.retain(|child| in_scope.contains(&child.key()));
        result.element_children.insert(visited.name.clone(), children);
        Ok(())
    }
}

/// Drops inaccessible fields, whatever the scopes.
pub struct FilterInaccessibleFieldsVisitor;
impl SchemaVisitor for FilterInaccessibleFieldsVisitor {
    fn enter(&mut self, visited: &VisitedType, result: &mut SchemaTransformations) -> Result<(), Throwable> {
        let mut children = get_children_for_type(visited.ty).unwrap_or_default();
        children.retain(|child| !is_inaccessible_child(child));
        result.element_children.insert(visited.name.clone(), children);
        Ok(())
    }
}

/// Marks types for removal once nothing useful is left in them.
pub struct TypeRemovalVisitor;
impl SchemaVisitor for TypeRemovalVisitor {
    fn enter(&mut self, visited: &VisitedType, result: &mut SchemaTransformations) -> Result<(), Throwable> {
        maybe_remove(visited.name, result);
        Ok(())
    }
    /// Checks again, because types further down may have been removed since.
    fn leave(&mut self, visited: &VisitedType, result: &mut SchemaTransformations) -> Result<(), Throwable> {
        maybe_remove(visited.name, result);
        Ok(())
    }
}

/// Marks `name` for removal when it has no entry in `element_children`, or when every member it keeps is
/// useless: it refers to a removed type or to the type itself. Enum values are never useless, so an enum is
/// removed only when it keeps no values.
fn maybe_remove(name: &Name, result: &mut SchemaTransformations) {
    let removed = &result.types_to_remove;
    let is_useless = |child: &SchemaChild| match child {
        SchemaChild::EnumValue(_) => false,
        SchemaChild::UnionMember(member) => removed.contains(member),
        // A type that only refers to itself is useless too.
        _ => child.referenced_type().is_some_and(|t| t == name || removed.contains(t)),
    };
    if result.element_children.get(name).is_none_or(|children| children.iter().all(is_useless)) {
        result.types_to_remove.insert(name.clone());
    }
}

/// The root types must declare their scopes. Used for the full view, which is not filtered.
pub struct ValidateRequiredScopesVisitor<'a>(pub &'a ScopeDirectiveParser<'a>);
impl SchemaVisitor for ValidateRequiredScopesVisitor<'_> {
    fn enter(&mut self, visited: &VisitedType, _: &mut SchemaTransformations) -> Result<(), Throwable> {
        if visited.ty.is_object() && ["Query", "Mutation", "Subscription"].contains(&visited.name.as_str()) {
            self.0.metadata_for_type(visited.name)?;
        }
        Ok(())
    }
}

/// Types used by directives are never filtered, so they have to be in every scope.
pub struct ValidateScopesVisitor<'a> {
    /// The schema being checked, used to locate the offending type.
    pub schema: &'a GraphQLSchema,
    /// Every valid scope. A type used by a directive must be in exactly these.
    pub valid_scopes: &'a BTreeSet<String>,
    /// Reads the scopes of the visited type.
    pub scope_directive_parser: &'a ScopeDirectiveParser<'a>,
}
impl SchemaVisitor for ValidateScopesVisitor<'_> {
    fn enter(&mut self, visited: &VisitedType, _: &mut SchemaTransformations) -> Result<(), Throwable> {
        if !visited.retained_by_directive {
            return Ok(());
        }
        let Some(metadata) = self.scope_directive_parser.metadata_for_type(visited.name)? else { return Ok(()) };
        if metadata.elements_for_scopes.keys().eq(self.valid_scopes) {
            return Ok(());
        }
        let registry = self.schema.registry();
        let location = registry.source_location(registry.get_type(visited.name).and_then(|d| d.location()));
        Err(SchemaScopeValidationError::directive_retained_type(visited.name, location).into())
    }
}
