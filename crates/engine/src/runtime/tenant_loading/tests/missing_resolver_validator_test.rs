// Ported from MissingResolverValidatorTest.kt
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;

use super::{assert_contains, schema, TestResolver};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::resolvers::loaders::{FieldResolverDispatcherImpl, NodeResolverDispatcherImpl};
use crate::runtime::tenant_loading::missing_resolver_validator::{
    MissingResolverValidationCtx, MissingResolverValidator, MissingResolversException,
};
use crate::runtime::tenant_loading::validator::Validator;
use crate::runtime::tests::failure;

const SCHEMA: &str = "extend type Query { zebra: String @resolver, alpha: String @resolver, plain: Int, user: User }
    type User @resolver { id: ID! }";

/// Validates with resolvers for these fields of `Query`, and for these nodes.
fn validate(fields: &[&str], nodes: &[&str]) -> Result<(), Throwable> {
    let mut registry = DispatcherRegistry::default();
    for field in fields {
        let dispatcher = FieldResolverDispatcherImpl::new(Arc::new(TestResolver::new(field))).unwrap();
        registry.field_resolvers.insert(("Query".into(), field.to_string()), Arc::new(dispatcher));
    }
    for node in nodes {
        let dispatcher = NodeResolverDispatcherImpl::new(Arc::new(TestResolver::new(node)));
        registry.node_resolvers.insert(node.to_string(), Arc::new(dispatcher));
    }
    let context = MissingResolverValidationCtx { dispatcher_registry: Arc::new(registry) };
    // The defaults add `Query.node` and `Query.nodes`, which have resolvers of their own.
    MissingResolverValidator::new(schema(SCHEMA)).validate(&context)
}

fn missing(fields: &[&str], nodes: &[&str]) -> (Vec<String>, Vec<String>, Throwable) {
    let error = failure::<MissingResolversException>(validate(fields, nodes));
    let MissingResolversException { fields, nodes } = error.downcast_ref().cloned().unwrap();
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
