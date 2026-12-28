//! What the directives of the schema mean for the generated code.
use std::collections::HashSet;

use apollo_compiler::ast::{DirectiveList, FieldDefinition, InputValueDefinition};
use apollo_compiler::schema::{ComponentName, ExtendedType, ObjectType};
use apollo_compiler::Name;
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use cortenql_graphql::default_schema_factory::DefaultDirective;
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::ids::{global_id_type_input, id_of_directive};

/// The error for a schema that code cannot be generated for.
pub fn invalid(message: String) -> Throwable {
    IllegalArgumentException(message).into()
}

/// Whether a type with these interfaces implements the one called `name`.
pub fn implements<'a>(interfaces: impl IntoIterator<Item = &'a ComponentName>, name: &str) -> bool {
    interfaces.into_iter().any(|interface| interface.name == name)
}

/// Whether this is `Node` or a type that implements it.
pub fn is_node(ty: &ExtendedType) -> bool {
    match ty {
        ExtendedType::Object(object) => implements(&object.implements_interfaces, "Node"),
        ExtendedType::Interface(interface) => {
            interface.name == "Node" || implements(&interface.implements_interfaces, "Node")
        }
        _ => false,
    }
}

/// The arguments of `@resolver`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolverConfig {
    /// The resolver gives only the fields that it is asked for.
    pub is_selective: bool,
    /// The resolver gets all objects of a request at once.
    pub is_batching: bool,
}
impl ResolverConfig {
    /// `None` if `@resolver` is not among the directives.
    pub fn of<D: AsRef<apollo_compiler::ast::Directive>>(directives: impl IntoIterator<Item = D>) -> Option<Self> {
        let is_resolver = |directive: &D| directive.as_ref().name == DefaultDirective::Resolver.directive_name();
        let directive = directives.into_iter().find(is_resolver)?;
        let is_true = |name| {
            directive.as_ref().specified_argument_by_name(name).and_then(|value| value.to_bool()).unwrap_or(false)
        };
        Some(Self { is_selective: is_true("isSelective"), is_batching: is_true("isBatching") })
    }
}

fn has_directive(object: &ObjectType, directive: DefaultDirective) -> bool {
    object.directives.has(directive.directive_name())
}
/// Whether the type has `@connection`: a page of a list.
pub fn is_connection(object: &ObjectType) -> bool {
    has_directive(object, DefaultDirective::Connection)
}
/// Whether the type has `@edge`: an item of a page, with its cursor.
pub fn is_edge(object: &ObjectType) -> bool {
    has_directive(object, DefaultDirective::Edge)
}

/// The type of the nodes whose IDs an output field has, or `None` if it has no global IDs.
pub fn global_id_target(
    schema: &GraphQLSchema,
    parent: &ExtendedType,
    field: &FieldDefinition,
) -> Result<Option<Name>, Throwable> {
    if field.name == "id" && is_node(parent) {
        return Ok(Some(parent.name().clone()));
    }
    id_of(schema, &field.directives)
}
/// Like [`global_id_target`], for an argument or a field of an input type.
pub fn global_id_target_of_input(
    schema: &GraphQLSchema,
    field: &InputValueDefinition,
) -> Result<Option<Name>, Throwable> {
    if id_of_directive(&field.directives).is_none() {
        return Ok(None);
    }
    node_type(schema, &global_id_type_input(field)).map(Some)
}
/// The node type that `@idOf` names. Fails if it names no type, or one that is not a node.
fn id_of(schema: &GraphQLSchema, directives: &DirectiveList) -> Result<Option<Name>, Throwable> {
    let Some(directive) = id_of_directive(directives) else { return Ok(None) };
    let name = directive.specified_argument_by_name("type").and_then(|name| name.as_str()).unwrap_or_default();
    node_type(schema, name).map(Some)
}
/// Checks that `name` is a type of the schema that implements `Node`.
fn node_type(schema: &GraphQLSchema, name: &str) -> Result<Name, Throwable> {
    let Some(ty) = schema.types.get(name) else {
        return Err(invalid(format!("@idOf(type: \"{name}\") references undefined type `{name}`")));
    };
    if !is_node(ty) {
        let message = format!("@idOf(type: \"{name}\") references type `{name}` which does not implement Node.");
        return Err(invalid(message));
    }
    Ok(ty.name().clone())
}

/// The names of the fields that lead from the query type to this one, through types with
/// `@namespaceType`. `None` if the type cannot be reached that way.
pub fn path_from_query_root(schema: &GraphQLSchema, object: &ObjectType) -> Result<Option<Vec<Name>>, Throwable> {
    let Some(query) = &schema.schema_definition.query else { return Ok(None) };
    let mut path = vec![];
    let mut current = object;
    while current.name != query.name {
        if !has_directive(current, DefaultDirective::NamespaceType) {
            return Ok(None);
        }
        let (parent, field) = only_field_with_type(schema, &current.name)?;
        path.push(field.name.clone());
        current = parent;
    }
    path.reverse();
    Ok(Some(path))
}

/// The field that gives the namespace type `name`, with the type that the field is in. Fails unless there is exactly one,
/// because the path to the namespace would not be clear.
fn only_field_with_type<'a>(
    schema: &'a GraphQLSchema,
    name: &Name,
) -> Result<(&'a ObjectType, &'a FieldDefinition), Throwable> {
    let mut found = vec![];
    for object in schema.types.values().filter_map(ExtendedType::as_object) {
        for field in object.fields.values() {
            if field.ty.inner_named_type() == name {
                found.push((object, &***field));
            }
        }
    }
    let [field] = found[..] else {
        let count = found.len();
        let message = format!("Expected exactly one inbound field for namespace type '{name}', found {count}");
        return Err(IllegalStateException(message).into());
    };
    Ok(field)
}

/// The mutation type and the types with `@namespaceType` within it, whose fields run as mutations.
pub fn mutation_types(schema: &GraphQLSchema) -> HashSet<Name> {
    let mut found = HashSet::new();
    let mut to_visit: Vec<_> = schema.schema_definition.mutation.iter().map(|root| root.name.clone()).collect();
    while let Some(name) = to_visit.pop() {
        let Some(object) = schema.get_object(&name) else { continue };
        if !found.insert(name) {
            continue;
        }
        for field in object.fields.values() {
            let name = field.ty.inner_named_type();
            if schema.get_object(name).is_some_and(|object| has_directive(object, DefaultDirective::NamespaceType)) {
                to_visit.push(name.clone());
            }
        }
    }
    found
}
