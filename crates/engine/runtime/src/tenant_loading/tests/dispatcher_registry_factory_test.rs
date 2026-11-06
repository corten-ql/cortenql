// Ported from DispatcherRegistryTest.kt, ExecutorValidatorTest.kt and ExecutionRegistryBootstrapperCycleTest.kt
use std::collections::HashMap;
use std::sync::Arc;

use serde_json::json;
use vd_engine_api::checker_executor::{CheckerExecutor, CheckerExecutorFactory};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::exceptions::TenantModuleException;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_api::proxy_resolver_factory::ProxyResolverFactory;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::viaduct_resolver_instrumentation::DefaultResolverInstrumentation;
use vd_service_api::input_stream_source::InputStreamSource;
use vd_service_api::tenant_module_injector_factory::SharedTenantModuleInjectorFactory;
use vd_shared_bootstrap::execution_registry::{ExecutionRegistryConfigFile, FieldEntryConfig, NodeEntryConfig};
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};

use super::{assert_contains, field_entry, node_entry, schema, TestChecker, TestResolver};
use crate::dispatcher::{DispatcherRegistry, RequiredSelectionSetRegistry};
use crate::tenant_loading::checker_validators::{
    CheckerOnParentFieldException, ParentFieldInCheckerSelectionSetException,
};
use crate::tenant_loading::dispatcher_registry_factory::DispatcherRegistryFactory;
use crate::tenant_loading::executor_validator::ExecutorValidator;
use crate::tenant_loading::missing_resolver_validator::{MissingResolverValidator, MissingResolversException};
use crate::tenant_loading::module_config_bootstrapper::CodeRegistry;
use crate::tenant_loading::module_resolvers::ModuleResolvers;
use crate::tenant_loading::required_selection_set_graph::RequiredSelectionsCycleException;
use crate::tenant_loading::required_selections_validators::RequiredSelectionsAreInvalid;
use crate::tenant_loading::resolver_validators::SelectiveResolverOnMutationException;
use crate::tenant_loading::validator::{Invalid, Unvalidated};
use crate::tests::failure;

/// The resolvers of a module by their ID, which is `Type.field` or `Type`.
#[derive(Default, Clone)]
struct Executors(HashMap<String, TestResolver>);
/// The ID of a resolver that can not be created, because of a mistake in the engine.
const BROKEN: &str = "Query.broken";
impl Executors {
    fn find(&self, id: &str) -> Result<Arc<TestResolver>, Throwable> {
        match self.0.get(id) {
            Some(resolver) => Ok(Arc::new(resolver.clone())),
            None if id == BROKEN => Err(IllegalArgumentException("Test exception".into()).into()),
            None => Err(TenantModuleException::new("Test exception", None).into()),
        }
    }
}
impl ExecutorFactory for Executors {
    fn create_field_resolver_executor(
        &self,
        entry: &FieldEntryConfig,
        _: &EngineSchema,
    ) -> Result<Arc<dyn FieldResolverExecutor>, Throwable> {
        Ok(self.find(&entry.attribution)?)
    }
    fn create_node_resolver_executor(
        &self,
        entry: &NodeEntryConfig,
        _: &EngineSchema,
    ) -> Result<Arc<dyn NodeResolverExecutor>, Throwable> {
        Ok(self.find(&entry.attribution)?)
    }
}

fn config(tenant: &str, ids: &[&str]) -> ExecutionRegistryConfigFile {
    let (fields, nodes): (Vec<&str>, Vec<&str>) = ids.iter().partition(|id| id.contains('.'));
    let field = |id: &str| {
        let (type_name, field_name) = id.split_once('.').unwrap();
        field_entry(type_name, field_name, "")
    };
    ExecutionRegistryConfigFile {
        tenant_name: Some(tenant.into()),
        api_name: Some("kotlin".into()),
        fields: fields.into_iter().map(field).collect(),
        nodes: nodes.into_iter().map(|id| node_entry(id, "")).collect(),
        ..ExecutionRegistryConfigFile::new("Executors")
    }
}
fn module(tenant: &str, resolvers: Vec<TestResolver>) -> ModuleResolvers {
    let ids: Vec<&str> = resolvers.iter().map(|resolver| resolver.id.as_str()).collect();
    let config = Arc::new(config(tenant, &ids));
    let executors = Executors(resolvers.into_iter().map(|resolver| (resolver.id.clone(), resolver)).collect());
    ModuleResolvers::new(config, Arc::new(executors))
}
fn resolvers(ids: &[&str]) -> Vec<TestResolver> {
    ids.iter().map(|id| TestResolver::new(id)).collect()
}

#[derive(Default)]
struct Checkers(HashMap<&'static str, Arc<TestChecker>>);
impl Checkers {
    fn one(coordinate: &'static str, checker: TestChecker) -> Arc<Self> {
        Arc::new(Self(HashMap::from([(coordinate, Arc::new(checker))])))
    }
    fn find(&self, coordinate: &str) -> Option<Arc<dyn CheckerExecutor>> {
        self.0.get(coordinate).map(|checker| checker.clone() as Arc<dyn CheckerExecutor>)
    }
}
impl CheckerExecutorFactory for Checkers {
    fn checker_executor_for_field(
        &self,
        _: &EngineSchema,
        type_name: &str,
        field_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Throwable> {
        assert!(!type_name.starts_with("__") && !field_name.starts_with("__"), "{type_name}.{field_name}");
        Ok(self.find(&format!("{type_name}.{field_name}")))
    }
    fn checker_executor_for_type(
        &self,
        _: &EngineSchema,
        type_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Throwable> {
        Ok(self.find(type_name))
    }
}

const SCHEMA: &str = "type Foo implements Node { id: ID!, a: Int, b: Int }
    extend type Query { foo: Foo }";

fn factory(schema: &EngineSchema) -> DispatcherRegistryFactory {
    DispatcherRegistryFactory::new(schema, Arc::new(DefaultResolverInstrumentation))
}
fn create(modules: &[ModuleResolvers]) -> Result<Arc<DispatcherRegistry>, Throwable> {
    let schema = schema(SCHEMA);
    factory(&schema).create(&schema, modules, &[])
}

#[test]
fn registers_resolvers_and_checkers() {
    let schema = schema(SCHEMA);
    let mut batching = TestResolver::new("Foo");
    batching.is_batching = true;
    let first = module("first", vec![TestResolver::new("Foo.a"), batching]);
    // Coordinates that the schema does not have are left out, also if they are there twice.
    let second = module("second", resolvers(&["Foo.b", "Other.x", "Other"]));
    let third = module("third", resolvers(&["Other.x", "Other"]));
    let checkers = HashMap::from([
        ("Foo.a", Arc::new(TestChecker::requiring(&[("key", "Foo", "b")]))),
        ("Foo", Arc::new(TestChecker::requiring(&[("key", "Foo", "id")]))),
        ("Other", Arc::default()),
        ("Other.x", Arc::default()),
    ]);
    let checker_executor_factory = Arc::new(Checkers(checkers));
    let factory = DispatcherRegistryFactory { checker_executor_factory, ..factory(&schema) };
    let registry = factory.create(&schema, &[first, second, third, module("empty", vec![])], &[]).unwrap();

    assert_eq!(2, registry.field_resolvers.len());
    assert_eq!("Foo.a", registry.field_resolver("Foo", "a").unwrap().resolver_metadata().name);
    assert!(registry.field_resolver("Foo", "b").is_some());
    assert_eq!(1, registry.node_resolvers.len());
    assert!(registry.node_resolver("Foo").unwrap().is_batching());
    assert_eq!((1, 1), (registry.field_checkers.len(), registry.type_checkers.len()));
    assert_eq!(1, registry.for_field("Foo", "a").len());
    assert_contains(registry.for_type_checker("Foo")[0].selections(), &["id"]);
    assert!(registry.for_field("Missing", "missing").is_empty());
}

#[test]
fn modules_that_can_not_be_loaded_are_skipped() {
    let broken = ModuleResolvers::new(Arc::new(config("broken", &["Foo.a"])), Arc::new(Executors::default()));
    let registry = create(&[broken, module("working", resolvers(&["Foo.b"]))]).unwrap();
    assert!(registry.field_resolver("Foo", "a").is_none());
    assert!(registry.field_resolver("Foo", "b").is_some());

    let schema = schema("extend type Query { broken: Int }");
    let broken = ModuleResolvers::new(Arc::new(config("broken", &[BROKEN])), Arc::new(Executors::default()));
    failure::<IllegalArgumentException>(factory(&schema).create(&schema, &[broken], &[]));
}

#[test]
fn two_resolvers_for_the_same_coordinate() {
    let modules = |id: &str| [module("test/one", resolvers(&[id])), module("test/two", resolvers(&[id]))];
    let error = failure::<IllegalArgumentException>(create(&modules("Foo.a")));
    let origins = ["tenant=test/one", "tenant=test/two", "[Foo.a]"];
    assert_contains(&error, &["Duplicate field resolver for Foo.a: registrations from ModuleResolvers("]);
    assert_contains(&error, &origins);
    let error = failure::<IllegalArgumentException>(create(&modules("Foo")));
    assert_contains(&error, &["Duplicate node resolver for Foo"]);

    let schema = schema(SCHEMA);
    let [tenant, builtin] = modules("Foo.a");
    let error = failure::<IllegalArgumentException>(factory(&schema).create(&schema, &[tenant], &[builtin]));
    assert_contains(&error, &["Cannot replace built-in field resolver for Foo.a: registration from ModuleResolvers("]);
}

#[test]
fn proxies_replace_executors() {
    struct Proxies;
    impl Proxies {
        fn proxy(metadata: &ResolverMetadata) -> TestResolver {
            TestResolver::new(&format!("proxied:{}", metadata.name))
        }
    }
    impl ProxyResolverFactory for Proxies {
        fn proxy_field(&self, executor: &Arc<dyn FieldResolverExecutor>) -> Option<Arc<dyn FieldResolverExecutor>> {
            (executor.resolver_id() == "Foo.a").then(|| Arc::new(Self::proxy(executor.metadata())) as _)
        }
        fn proxy_node(&self, executor: &Arc<dyn NodeResolverExecutor>) -> Option<Arc<dyn NodeResolverExecutor>> {
            Some(Arc::new(Self::proxy(executor.metadata())))
        }
    }
    let schema = schema(SCHEMA);
    let factory = DispatcherRegistryFactory { proxy_resolver_factory: Arc::new(Proxies), ..factory(&schema) };
    // The original is invalid, but only the proxy counts.
    let resolvers = vec![TestResolver::requiring("Foo.a", "a"), TestResolver::new("Foo.b"), TestResolver::new("Foo")];
    let module = module("test", resolvers);
    let registry = factory.create(&schema, &[module], &[]).unwrap();
    assert_eq!("proxied:Foo.a", registry.field_resolver("Foo", "a").unwrap().resolver_metadata().name);
    assert_eq!("Foo.b", registry.field_resolver("Foo", "b").unwrap().resolver_metadata().name);
    assert_eq!("proxied:Foo", registry.node_resolver("Foo").unwrap().resolver_metadata().name);
}

#[test]
fn every_kind_of_validator_runs() {
    let schema = schema(SCHEMA);
    let unvalidated = || ExecutorValidator {
        node_resolvers: Arc::new(Unvalidated),
        field_resolvers: Arc::new(Unvalidated),
        required_selections: Arc::new(Unvalidated),
        checkers: Arc::new(Unvalidated),
    };
    let check = |validator: ExecutorValidator, ids: &[TestResolver], checkers: Arc<Checkers>| {
        let validator = Arc::new(validator);
        let factory =
            DispatcherRegistryFactory { validator, checker_executor_factory: checkers, ..factory(&schema) };
        factory.create(&schema, &[module("test", ids.to_vec())], &[])
    };
    let none = || Arc::new(Checkers::default());
    let requiring = || TestChecker::requiring(&[("key", "Foo", "b")]);
    let plain = [TestResolver::new("Foo.a"), TestResolver::new("Foo")];
    let required = [TestResolver::requiring("Foo.a", "b")];
    let valid = [required[0].clone(), TestResolver::new("Foo")];
    check(unvalidated(), &valid, Checkers::one("Foo", requiring())).unwrap();

    let nodes = || ExecutorValidator { node_resolvers: Arc::new(Invalid), ..unvalidated() };
    let fields = || ExecutorValidator { field_resolvers: Arc::new(Invalid), ..unvalidated() };
    let selections = || ExecutorValidator { required_selections: Arc::new(Invalid), ..unvalidated() };
    let checkers = || ExecutorValidator { checkers: Arc::new(Invalid), ..unvalidated() };
    for (result, what) in [
        (check(nodes(), &plain, none()), "node resolver"),
        (check(fields(), &plain, none()), "field resolver"),
        (check(selections(), &required, none()), "selections of a resolver"),
        (check(selections(), &[], Checkers::one("Foo.a", requiring())), "selections of a field checker"),
        (check(selections(), &[], Checkers::one("Foo", requiring())), "selections of a type checker"),
        (check(checkers(), &[], Checkers::one("Foo.a", TestChecker::default())), "field checker"),
        (check(checkers(), &[], Checkers::one("Foo", TestChecker::default())), "type checker"),
    ] {
        assert!(result.is_err(), "{what}");
    }
    // Nothing to validate.
    check(selections(), &plain, Checkers::one("Foo", TestChecker::default())).unwrap();
}

#[test]
fn default_validation_of_resolvers() {
    let sdl = "directive @defer(if: Boolean = true) on INLINE_FRAGMENT | FRAGMENT_SPREAD
        type Foo { a: Int, b: Int }
        extend type Mutation { stayFoo: StayFooMutations }
        type StayFooMutations @namespaceType { doThing(id: ID!): String }";
    let schema = schema(sdl);
    let check = |resolvers| factory(&schema).create(&schema, &[module("test", resolvers)], &[]);
    let defer = check(vec![TestResolver::requiring("Foo.a", "... on Foo @defer { b }")]);
    assert_contains(&failure::<IllegalArgumentException>(defer), &["@defer", "Foo.a"]);
    let selective = TestResolver { is_selective: true, ..TestResolver::new("StayFooMutations.doThing") };
    failure::<SelectiveResolverOnMutationException>(check(vec![selective]));
    let cycle = check(vec![TestResolver::requiring("Foo.a", "b"), TestResolver::requiring("Foo.b", "a")]);
    failure::<RequiredSelectionsCycleException>(cycle);
}

#[test]
fn default_validation_of_checkers() {
    let schema = schema(
        "type User { id: ID, name: String, friend: User, parent: Company @parent } type Company { name: String }",
    );
    let check = |coordinate, checker| {
        let checker_executor_factory = Checkers::one(coordinate, checker);
        let factory = DispatcherRegistryFactory { checker_executor_factory, ..factory(&schema) };
        factory.create(&schema, &[], &[])
    };
    for (coordinate, description) in [("User.id", "Field checker for User.id"), ("User", "Type checker for User")] {
        check(coordinate, TestChecker::default()).unwrap();
        let parent = check(coordinate, TestChecker::requiring(&[("rss", "User", "parent { name }")]));
        let expected = format!("{description} selects @parent fields (rss: [User.parent])");
        assert_contains(&failure::<ParentFieldInCheckerSelectionSetException>(parent), &[&expected]);
    }
    failure::<CheckerOnParentFieldException>(check("User.parent", TestChecker::default()));
    for malformed in [
        "nmae",
        "... on Nope { parent { name } }",
        "fragment Main on User { ...F } fragment F on User { friend { ...F } }",
    ] {
        let checker = TestChecker::requiring(&[("rss", "User", malformed)]);
        failure::<RequiredSelectionsAreInvalid>(check("User", checker));
    }
}

#[test]
fn missing_resolvers() {
    let schema = schema("type Foo { a: Int @resolver }");
    let missing_resolver_validator = Arc::new(MissingResolverValidator::new(schema.clone()));
    let factory = DispatcherRegistryFactory { missing_resolver_validator, ..factory(&schema) };
    failure::<MissingResolversException>(factory.create(&schema, &[], &[]));
    factory.create(&schema, &[module("test", resolvers(&["Foo.a"]))], &[]).unwrap();
}

#[tokio::test]
async fn loads_modules_from_configs() {
    let schema = schema(SCHEMA);
    let source = |tenant: &str, ids: &[&str]| {
        let text = json!(config(tenant, ids)).to_string();
        ModuleConfigSource::from(InputStreamSource::from_string(text, tenant)).unwrap()
    };
    let executors = Executors(["Foo.a", "Foo.b", "Foo"].map(|id| (id.to_owned(), TestResolver::new(id))).into());
    let code = CodeRegistry::default()
        .with_executor_factory("Executors", move |_, _| Ok(Arc::new(executors.clone()) as Arc<dyn ExecutorFactory>));
    let (tenant, builtin) = ([source("test/one", &["Foo.a", "Foo"])], [module("builtin", resolvers(&["Foo.b"]))]);
    let injectors = SharedTenantModuleInjectorFactory::naive();
    let registry = factory(&schema).create_from_configs(&schema, &tenant, &builtin, Some(&injectors), &code).await;
    let registry = registry.unwrap();
    assert_eq!((2, 1), (registry.field_resolvers.len(), registry.node_resolvers.len()));
    // The built-in modules do not need an injector factory.
    let factory = factory(&schema);
    failure::<IllegalArgumentException>(factory.create_from_configs(&schema, &tenant, &builtin, None, &code).await);
    factory.create_from_configs(&schema, &[], &builtin, None, &code).await.unwrap();
}
