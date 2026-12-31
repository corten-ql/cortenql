//! What the directives of the schema mean for the generated code.
use std::collections::HashSet;

use apollo_compiler::ast::{DirectiveList, FieldDefinition};
use apollo_compiler::schema::{ComponentName, ExtendedType, ObjectType};
use apollo_compiler::Name;
use cortenql_graphql::default_schema_factory::DefaultDirective;
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::ids::id_of_directive;

/// Whether a type with these interfaces implements the one called `name`.
pub fn implements<'a>(interfaces: impl IntoIterator<Item = &'a ComponentName>, name: &str) -> bool {
    interfaces.into_iter().any(|interface| interface.name == name)
}

/// Whether this is `Node` or a type that implements it.
pub fn is_node(type_definition: &ExtendedType) -> bool {
    match type_definition {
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
pub fn global_id_target<'a>(parent: &'a ExtendedType, field: &'a FieldDefinition) -> Option<&'a str> {
    if field.name == "id" && is_node(parent) {
        return Some(parent.name());
    }
    id_of(&field.directives)
}
/// The node type that `@idOf` names, or `None` without the directive.
pub fn id_of(directives: &DirectiveList) -> Option<&str> {
    let type_name = id_of_directive(directives)?.specified_argument_by_name("type")?;
    type_name.as_str()
}

/// The names of the fields that lead from the query type to this one, through types with
/// `@namespaceType`. `None` if the type cannot be reached that way.
pub fn path_from_query_root(schema: &GraphQLSchema, object: &ObjectType) -> Option<Vec<Name>> {
    let query = schema.schema_definition.query.as_ref()?;
    let mut path = vec![];
    let mut current = object;
    while current.name != query.name {
        if !has_directive(current, DefaultDirective::NamespaceType) {
            return None;
        }
        let (parent, field) = field_with_type(schema, &current.name);
        path.push(field.name.clone());
        current = parent;
    }
    path.reverse();
    Some(path)
}

/// The field that gives the namespace type `name`, with the type that the field is in. The rules for schemas allow only
/// one.
fn field_with_type<'a>(schema: &'a GraphQLSchema, name: &Name) -> (&'a ObjectType, &'a FieldDefinition) {
    for object in schema.types.values().filter_map(ExtendedType::as_object) {
        for field in object.fields.values() {
            if field.ty.inner_named_type() == name {
                return (object, field);
            }
        }
    }
    panic!("the rules for schemas require a field with the namespace type {name}")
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
