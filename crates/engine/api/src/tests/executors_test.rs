use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use futures_util::future::{ready, BoxFuture, FutureExt};
use serde_json::json;
use vd_shared_errors::throwable::Throwable;

use super::map;
use super::stubs::selections;
use crate::coordinate::Coordinate;
use crate::engine_execution_context::EngineExecutionContext;
use crate::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector, SyncValueGetter};
use crate::field_selectivity_provider::FieldSelectivityProvider;
use crate::node_resolver_executor::NodeSelector;
use crate::proxy_resolver_factory::{NoOpProxyResolverFactory, ProxyResolverFactory};
use crate::required_selection_set::RequiredSelectionSet;
use crate::resolver_metadata::{ResolverMetadata, ResolverType, TenantModuleMetadata};
use crate::variable_definitions::{VariableFromArgumentDefinitions, VariableFromFieldDefinitions};
use crate::viaduct_resolver_instrumentation::ResolverInstrumentationContext;

fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}
fn getter() -> SyncValueGetter {
    Arc::new(|| unimplemented!())
}
fn field(argument: i32, fields: &'static str, object_getter: &SyncValueGetter) -> FieldSelector {
    FieldSelector {
        arguments: map(json!({ "argument": argument })),
        selections: Some(selections(fields)),
        sync_object_value_getter: object_getter.clone(),
        sync_query_value_getter: getter(),
    }
}

#[test]
fn field_selectors_compare_arguments_selections_and_item() {
    let item = getter();
    assert!(field(1, "id", &item) == field(1, "id", &item));
    assert!(field(1, "id", &item) != field(2, "id", &item));
    assert!(field(1, "id", &item) != field(1, "id", &getter()));
}
#[test]
fn field_selectors_do_not_hash_selections() {
    let item = getter();
    let (first, second) = (field(1, "id", &item), field(1, "name", &item));
    assert!(first != second);
    assert_eq!(hash(&first), hash(&second));
    assert_eq!(2, HashMap::from([(first, "first"), (second, "second")]).len());
}
#[test]
fn node_selectors_do_not_hash_selections() {
    let node = |id: &str, fields| NodeSelector { id: id.into(), selections: selections(fields) };
    assert_eq!(hash(&node("node", "id")), hash(&node("node", "name")));
    let results = HashMap::from([(node("node", "id"), 1), (node("node", "name"), 2), (node("other", "id"), 3)]);
    assert_eq!(1, results[&node("node", "id")]);
    assert_eq!(2, results[&node("node", "name")]);
    assert_eq!(3, results[&node("other", "id")]);
}

struct TestExecutor(ResolverMetadata);
impl FieldResolverExecutor for TestExecutor {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn is_selective(&self) -> bool {
        false
    }
    fn resolver_id(&self) -> &str {
        "test-resolver"
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.0
    }
    fn is_batching(&self) -> bool {
        false
    }
    fn batch_resolve<'a>(
        &'a self,
        _: &'a [Arc<FieldSelector>],
        _: &'a Arc<dyn EngineExecutionContext>,
        _: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<FieldResults, Throwable>> {
        ready(Ok(FieldResults::default())).boxed()
    }
}
#[test]
fn field_executors_have_no_variables_by_default() {
    let executor: Arc<dyn FieldResolverExecutor> =
        Arc::new(TestExecutor(ResolverMetadata::for_mock("test-resolver")));
    assert_eq!(0, executor.argument_variables().variable_names().count());
    assert_eq!(0, executor.object_field_variables().variable_names().count());
    assert_eq!(0, executor.query_field_variables().variable_names().count());
    assert!(executor.variables_from_function_provider().is_none());
    assert!(!executor.has_required_selection_sets());
    assert!(NoOpProxyResolverFactory.proxy_field(&executor).is_none());
}
#[test]
fn variable_definitions_have_names() {
    let variables = IndexMap::from_iter([("variable".to_owned(), "input.id".to_owned())]);
    let from_argument = VariableFromArgumentDefinitions { variables: variables.clone() };
    assert_eq!(["variable"], *from_argument.variable_names().collect::<Vec<_>>());
    let from_field = VariableFromFieldDefinitions { variables };
    assert_eq!(["variable"], *from_field.variable_names().collect::<Vec<_>>());
}

#[test]
fn selectivity() {
    let is_selective = |provider: Arc<dyn FieldSelectivityProvider>| provider.is_selective(&("T".into(), "x".into()));
    let never = <dyn FieldSelectivityProvider>::never;
    let always = <dyn FieldSelectivityProvider>::always;
    assert!(!is_selective(never()));
    assert!(is_selective(always()));
    assert!(is_selective(always().or(never())));
    assert!(is_selective(never().or(always())));
    assert!(is_selective(always().or(always())));
    assert!(!is_selective(never().or(never())));
    assert!(is_selective(never().or(Arc::new(|coordinate: &Coordinate| coordinate.1 == "x"))));
}

#[test]
fn resolver_metadata() {
    let modern = ResolverMetadata::for_modern("User.name", ResolverType::Field, None);
    assert_eq!("modern:User.name", modern.to_tag_string());
    assert!(!modern.is_remote);
    assert_eq!("mock:test", ResolverMetadata::for_mock("test").to_tag_string());
}
#[test]
fn tenant_module_metadata() {
    let from = |key: &str| TenantModuleMetadata::from_map(&HashMap::from([(key.to_owned(), "wishlist".to_owned())]));
    assert_eq!(Some("wishlist"), from("name").name.as_deref());
    assert_eq!(TenantModuleMetadata::default(), from("other"));
}
