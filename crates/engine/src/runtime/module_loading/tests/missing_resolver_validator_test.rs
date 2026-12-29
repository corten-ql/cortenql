// Ported from MissingResolverValidatorTest.kt
use std::sync::Arc;

use cortenql_errors::error::Error;

use super::{assert_contains, schema, TestResolver};
use crate::api::coordinate::Coordinate;
use crate::runtime::module_loading::missing_resolver_validator::{
    validate_no_missing_resolvers, MissingResolversException,
};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::resolvers::loaders::{FieldResolverDispatcher, NodeResolverDispatcher};
use crate::runtime::tests::failure;

const SCHEMA: &str = "extend type Query { zebra: String @resolver, alpha: String @resolver }
    type User @resolver { id: ID!, plain: Int }";

/// Validates with resolvers for these fields of `Query`, and for these nodes.
fn validate(fields: &[&str], nodes: &[&str]) -> Result<(), Error> {
    validate_schema(SCHEMA, fields, nodes)
}
fn validate_schema(sdl: &str, fields: &[&str], nodes: &[&str]) -> Result<(), Error> {
    let mut registry = DispatcherRegistry::default();
    for field in fields {
        let dispatcher = FieldResolverDispatcher::new(Arc::new(TestResolver::new(field))).unwrap();
        registry.field_resolvers.insert(Coordinate::new("Query", *field), Arc::new(dispatcher));
    }
    for node in nodes {
        let dispatcher = NodeResolverDispatcher::new(Arc::new(TestResolver::new(node)));
        registry.node_resolvers.insert(node.to_string(), Arc::new(dispatcher));
    }
    // The defaults add `Query.node` and `Query.nodes`, which have resolvers of their own.
    validate_no_missing_resolvers(&schema(sdl), &registry)
}

fn missing(fields: &[&str], nodes: &[&str]) -> (Vec<String>, Vec<String>, Error) {
    let error = failure::<MissingResolversException>(validate(fields, nodes));
    let MissingResolversException { fields, nodes, .. } = error.downcast_ref().cloned().unwrap();
    (fields, nodes, error)
}

#[test]
fn nothing_is_missing() {
    validate(&["zebra", "alpha"], &["User"]).unwrap();
}

#[test]
fn missing_resolvers() {
    let (fields, nodes, _) = missing(&["alpha"], &["User"]);
    assert_eq!((vec!["Query.zebra".to_owned()], vec![]), (fields, nodes));
    let (fields, nodes, _) = missing(&["alpha", "zebra"], &[]);
    assert_eq!((vec![], vec!["User".to_owned()]), (fields, nodes));
    let (_, _, error) = missing(&[], &[]);
    let expected = "Fields without resolvers: Query.alpha, Query.zebra. Types without node resolvers: User.";
    assert_contains(&error, &[expected]);
}

/// No object above them could have the value.
#[test]
fn fields_that_would_always_be_null() {
    let sdl =
        "extend type Query { plain: Int, given: Int, shop: Shop } extend type Mutation { remove: Item, shop: Shops }
        type Shop @namespaceType { open: Boolean, item: Item @resolver, up: Query @parent } type Shops @namespaceType { close: Boolean! }
        type Item { name: String }";
    let error = failure::<MissingResolversException>(validate_schema(sdl, &["given"], &[]));
    let fields =
        "always be null, because nothing gives them a value: Mutation.remove, Query.plain, Shop.open, Shops.close.";
    assert_contains(&error, &["Fields without resolvers: Shop.item.", fields]);
}
