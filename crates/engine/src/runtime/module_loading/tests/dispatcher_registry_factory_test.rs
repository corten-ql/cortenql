// Ported from DispatcherRegistryTest.kt, ExecutorValidatorTest.kt and ExecutionRegistryBootstrapperCycleTest.kt
use std::collections::HashMap;
use std::sync::Arc;

use cortenql_errors::error::{Error, InvalidArgumentError};

use super::{assert_contains, schema, TestChecker, TestResolver};
use crate::api::checker_executor::{CheckerExecutor, CheckerExecutorFactory};
use crate::api::engine_schema::EngineSchema;
use crate::api::errors::{GraphQLBuildError, ModuleError};
use crate::runtime::module_loading::dispatcher_registry_factory::DispatcherRegistryFactory;
use crate::runtime::module_loading::missing_resolver_validator::MissingResolversError;
use crate::runtime::module_loading::module_resolvers::ModuleResolvers;
use crate::runtime::module_loading::required_selections_validators::RequiredSelectionsAreInvalid;
use crate::runtime::resolvers::dispatcher::{DispatcherRegistry, RequiredSelectionSetRegistry};
use crate::runtime::tests::failure;

/// The resolvers of a module by their ID, which is `Type.field` or `Type`.
#[derive(Default, Clone)]
struct Executors(HashMap<String, TestResolver>);
/// The ID of a resolver that can not be created, because of a mistake in the engine.
const BROKEN: &str = "Query.broken";
impl Executors {
    fn find(&self, id: &str) -> Result<Arc<TestResolver>, Error> {
        match self.0.get(id) {
            Some(resolver) => Ok(Arc::new(resolver.clone())),
            None if id == BROKEN => Err(InvalidArgumentError("Test error".into()).into()),
            None => Err(ModuleError::new("Test error", None).into()),
        }
    }
}
/// A module of the resolvers with these IDs, which `executors` creates.
fn module_of(name: &str, ids: &[&str], executors: Executors) -> ModuleResolvers {
    let executors = Arc::new(executors);
    ids.iter().fold(ModuleResolvers::new(name), |module, id| {
        let (id, executors) = (id.to_string(), executors.clone());
        match id.split_once('.') {
            Some((type_name, field_name)) => {
                let (type_name, field_name) = (type_name.to_owned(), field_name.to_owned());
                module.with_field(type_name, field_name, Arc::new(move || Ok(executors.find(&id)? as _)))
            }
            None => module.with_node(id.clone(), Arc::new(move || Ok(executors.find(&id)? as _))),
        }
    })
}
fn module(name: &str, resolvers: Vec<TestResolver>) -> ModuleResolvers {
    let ids: Vec<&str> = resolvers.iter().map(|resolver| resolver.id.as_str()).collect();
    let executors = Executors(resolvers.iter().map(|resolver| (resolver.id.clone(), resolver.clone())).collect());
    module_of(name, &ids, executors)
}
fn resolvers(ids: &[&str]) -> Vec<TestResolver> {
    ids.iter().map(|id| TestResolver::new(id)).collect()
}

#[derive(Default)]
struct Checkers(HashMap<&'static str, Arc<TestChecker>>);
impl Checkers {
    fn one(coordinate: &'static str, checker: TestChecker) -> Vec<Arc<dyn CheckerExecutorFactory>> {
        vec![Arc::new(Self(HashMap::from([(coordinate, Arc::new(checker))])))]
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
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Error> {
        assert!(!type_name.starts_with("__") && !field_name.starts_with("__"), "{type_name}.{field_name}");
        Ok(self.find(&format!("{type_name}.{field_name}")))
    }
    fn checker_executor_for_type(
        &self,
        _: &EngineSchema,
        type_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Error> {
        Ok(self.find(type_name))
    }
}

const SCHEMA: &str = "type Foo implements Node { id: ID!, a: Int, b: Int }
    extend type Query { foo: Foo }";

fn create(modules: &[ModuleResolvers]) -> Result<Arc<DispatcherRegistry>, Error> {
    let schema = schema(SCHEMA);
    DispatcherRegistryFactory::default().create(&schema, modules, &[])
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
    let checker_factories = vec![Arc::new(Checkers(checkers)) as _];
    let factory = DispatcherRegistryFactory { checker_factories, ..Default::default() };
    let registry = factory.create(&schema, &[first, second, third, module("empty", vec![])], &[]).unwrap();

    assert_eq!(2, registry.field_resolvers.len());
    assert_eq!("Foo.a", registry.field_resolvers.get("Foo", "a").unwrap().resolver.metadata().name);
    assert!(registry.field_resolvers.get("Foo", "b").is_some());
    assert_eq!(1, registry.node_resolvers.len());
    assert!(registry.node_resolvers.get("Foo").unwrap().resolver.is_batching());
    assert_eq!((1, 1), (registry.field_checkers.len(), registry.type_checkers.len()));
    assert_eq!(1, registry.for_field("Foo", "a").len());
    assert_contains(&registry.for_type_checker("Foo")[0].selections, &["id"]);
    assert!(registry.for_field("Missing", "missing").is_empty());
}

#[test]
fn modules_that_can_not_be_loaded_are_skipped() {
    let broken = module_of("broken", &["Foo.a"], Executors::default());
    let registry = create(&[broken, module("working", resolvers(&["Foo.b"]))]).unwrap();
    assert!(registry.field_resolvers.get("Foo", "a").is_none());
    assert!(registry.field_resolvers.get("Foo", "b").is_some());

    let schema = schema("extend type Query { broken: Int }");
    let broken = module_of("broken", &[BROKEN], Executors::default());
    failure::<InvalidArgumentError>(DispatcherRegistryFactory::default().create(&schema, &[broken], &[]));
}

#[test]
fn two_resolvers_for_the_same_coordinate() {
    let modules = |id: &str| [module("test/one", resolvers(&[id])), module("test/two", resolvers(&[id]))];
    let error = failure::<InvalidArgumentError>(create(&modules("Foo.a")));
    let origins = ["module 'test/one' [Foo.a]", "module 'test/two' [Foo.a]"];
    assert_contains(&error, &["Duplicate field resolver for Foo.a: registrations from module "]);
    assert_contains(&error, &origins);
    let error = failure::<InvalidArgumentError>(create(&modules("Foo")));
    assert_contains(&error, &["Duplicate node resolver for Foo"]);

    let schema = schema(SCHEMA);
    let [module, builtin] = modules("Foo.a");
    let error =
        failure::<InvalidArgumentError>(DispatcherRegistryFactory::default().create(&schema, &[module], &[builtin]));
    assert_contains(&error, &["Cannot replace built-in field resolver for Foo.a: registration from module "]);
}

#[test]
fn default_validation_of_resolvers() {
    let sdl = "directive @defer(if: Boolean = true) on INLINE_FRAGMENT | FRAGMENT_SPREAD
        type Foo { a: Int, b: Int }
        extend type Mutation { stayFoo: StayFooMutations }
        type StayFooMutations @namespaceType { doThing(id: ID!): String }";
    let schema = schema(sdl);
    let check = |resolvers| DispatcherRegistryFactory::default().create(&schema, &[module("test", resolvers)], &[]);
    let defer = check(vec![TestResolver::requiring("Foo.a", "... on Foo @defer { b }")]);
    assert_contains(&failure::<InvalidArgumentError>(defer), &["@defer", "Foo.a"]);
    let selective = TestResolver { is_selective: true, ..TestResolver::new("StayFooMutations.doThing") };
    let selective = failure::<GraphQLBuildError>(check(vec![selective]));
    assert_contains(&selective, &["isSelective", "StayFooMutations.doThing"]);
    let cycle = check(vec![TestResolver::requiring("Foo.a", "b"), TestResolver::requiring("Foo.b", "a")]);
    assert_contains(&failure::<GraphQLBuildError>(cycle), &["Cyclic @Resolver selections detected"]);
}

#[test]
fn default_validation_of_checkers() {
    let schema = schema(
        "type User { id: ID, name: String, friend: User, parent: Company @parent } type Company { name: String }",
    );
    let check = |coordinate, checker| {
        let checker_factories = Checkers::one(coordinate, checker);
        let factory = DispatcherRegistryFactory { checker_factories, ..Default::default() };
        factory.create(&schema, &[], &[])
    };
    for (coordinate, description) in [("User.id", "Field checker for User.id"), ("User", "Type checker for User")] {
        check(coordinate, TestChecker::default()).unwrap();
        let parent = check(coordinate, TestChecker::requiring(&[("rss", "User", "parent { name }")]));
        let expected = format!("{description} selects @parent fields (rss: [User.parent])");
        assert_contains(&failure::<GraphQLBuildError>(parent), &[&expected]);
    }
    let on_parent = failure::<GraphQLBuildError>(check("User.parent", TestChecker::default()));
    assert_contains(&on_parent, &["is registered on a @parent field"]);
    for malformed in [
        "nmae",
        "... on Nope { parent { name } }",
        "fragment Main on User { ...F } fragment F on User { friend { ...F } }",
    ] {
        for coordinate in ["User", "User.id"] {
            let checker = TestChecker::requiring(&[("rss", "User", malformed)]);
            failure::<RequiredSelectionsAreInvalid>(check(coordinate, checker));
        }
    }
}

#[test]
fn checkers_that_would_never_run_are_refused() {
    let schema = schema(
        "interface Named { name: String } type User implements Named { name: String } union Any = User
        extend type Mutation { rename: User }",
    );
    for (coordinate, expected) in [
        ("Named", "the interface Named"),
        ("Named.name", "the field Named.name of an interface"),
        ("Any", "the union Any"),
        ("Query", "the root type Query"),
        ("Mutation", "the root type Mutation"),
    ] {
        let checker_factories = Checkers::one(coordinate, TestChecker::default());
        let factory = DispatcherRegistryFactory { checker_factories, ..Default::default() };
        let error = failure::<InvalidArgumentError>(factory.create(&schema, &[], &[]));
        assert_contains(&error, &[&format!("The access check for {expected} would never run.")]);
    }
}

/// Otherwise the check of one mutation would run another one.
#[test]
fn checkers_that_would_run_mutations_or_subscriptions_are_refused() {
    let schema = schema(
        "extend type Mutation { rename: Int, shop: Shop } type Shop @namespaceType { close: Int, open: Int }
        extend type Query { role: Int, secret: Int } extend type Subscription { opened: Int, closed: Int }",
    );
    let create = |coordinate, type_name, required| {
        let checker_factories = Checkers::one(coordinate, TestChecker::requiring(&[("rss", type_name, required)]));
        DispatcherRegistryFactory { checker_factories, ..Default::default() }.create(&schema, &[], &[])
    };
    for (coordinate, type_name, required) in [
        ("Mutation.shop", "Mutation", "rename"),
        ("Shop.open", "Shop", "close"),
        ("Subscription.closed", "Subscription", "opened"),
    ] {
        let error = failure::<GraphQLBuildError>(create(coordinate, type_name, required));
        assert_contains(&error, &[&format!("{coordinate} requires fields of {type_name}, which would run them")]);
    }
    for coordinate in ["Mutation.shop", "Subscription.closed", "Query.secret"] {
        create(coordinate, "Query", "role").unwrap();
    }
}

/// The mutations in it have started before the object is checked.
#[test]
fn checkers_of_types_that_group_mutations_are_refused() {
    let schema = schema(
        "extend type Mutation { shop: Shop } type Shop @namespaceType { close: Boolean @resolver }
        extend type Query { info: Info } type Info @namespaceType { open: Boolean @resolver }",
    );
    let create = |coordinate| {
        let checker_factories = Checkers::one(coordinate, TestChecker::default());
        DispatcherRegistryFactory { checker_factories, ..DispatcherRegistryFactory::default() }.create(
            &schema,
            &[],
            &[],
        )
    };
    let error = failure::<InvalidArgumentError>(create("Shop"));
    assert_contains(&error, &["The access check for the type Shop would only run after its mutations."]);
    for allowed in ["Info", "Mutation.shop", "Shop.close"] {
        create(allowed).unwrap();
    }
}

#[test]
fn missing_resolvers() {
    let schema = schema("type Foo { a: Int @resolver }");
    DispatcherRegistryFactory::default().create(&schema, &[], &[]).unwrap();
    let factory = DispatcherRegistryFactory { allows_missing_resolvers: false, ..Default::default() };
    failure::<MissingResolversError>(factory.create(&schema, &[], &[]));
    factory.create(&schema, &[module("test", resolvers(&["Foo.a"]))], &[]).unwrap();
}
