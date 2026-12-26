// Ported from DispatcherRegistryTest.kt, ExecutorValidatorTest.kt and ExecutionRegistryBootstrapperCycleTest.kt
use std::collections::HashMap;
use std::sync::Arc;

use cortenql_errors::throwable::{IllegalArgumentException, Throwable};

use super::{assert_contains, schema, TestChecker, TestResolver};
use crate::api::checker_executor::{CheckerExecutor, CheckerExecutorFactory};
use crate::api::engine_schema::EngineSchema;
use crate::api::exceptions::ModuleException;
use crate::runtime::module_loading::checker_validators::{
    CheckerOnParentFieldException, ParentFieldInCheckerSelectionSetException,
};
use crate::runtime::module_loading::dispatcher_registry_factory::DispatcherRegistryFactory;
use crate::runtime::module_loading::missing_resolver_validator::MissingResolversException;
use crate::runtime::module_loading::module_resolvers::ModuleResolvers;
use crate::runtime::module_loading::required_selection_set_graph::RequiredSelectionsCycleException;
use crate::runtime::module_loading::required_selections_validators::RequiredSelectionsAreInvalid;
use crate::runtime::module_loading::resolver_validators::SelectiveResolverOnMutationException;
use crate::runtime::resolvers::dispatcher::{DispatcherRegistry, RequiredSelectionSetRegistry};
use crate::runtime::tests::failure;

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
            None => Err(ModuleException::new("Test exception", None).into()),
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

fn create(modules: &[ModuleResolvers]) -> Result<Arc<DispatcherRegistry>, Throwable> {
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
    let checker_executor_factory = Arc::new(Checkers(checkers));
    let factory = DispatcherRegistryFactory { checker_executor_factory, ..Default::default() };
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
    let broken = module_of("broken", &["Foo.a"], Executors::default());
    let registry = create(&[broken, module("working", resolvers(&["Foo.b"]))]).unwrap();
    assert!(registry.field_resolver("Foo", "a").is_none());
    assert!(registry.field_resolver("Foo", "b").is_some());

    let schema = schema("extend type Query { broken: Int }");
    let broken = module_of("broken", &[BROKEN], Executors::default());
    failure::<IllegalArgumentException>(DispatcherRegistryFactory::default().create(&schema, &[broken], &[]));
}

#[test]
fn two_resolvers_for_the_same_coordinate() {
    let modules = |id: &str| [module("test/one", resolvers(&[id])), module("test/two", resolvers(&[id]))];
    let error = failure::<IllegalArgumentException>(create(&modules("Foo.a")));
    let origins = ["module 'test/one' [Foo.a]", "module 'test/two' [Foo.a]"];
    assert_contains(&error, &["Duplicate field resolver for Foo.a: registrations from module "]);
    assert_contains(&error, &origins);
    let error = failure::<IllegalArgumentException>(create(&modules("Foo")));
    assert_contains(&error, &["Duplicate node resolver for Foo"]);

    let schema = schema(SCHEMA);
    let [module, builtin] = modules("Foo.a");
    let error = failure::<IllegalArgumentException>(DispatcherRegistryFactory::default().create(
        &schema,
        &[module],
        &[builtin],
    ));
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
        let factory = DispatcherRegistryFactory { checker_executor_factory, ..Default::default() };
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
        let checker_executor_factory = Checkers::one(coordinate, TestChecker::default());
        let factory = DispatcherRegistryFactory { checker_executor_factory, ..Default::default() };
        let error = failure::<IllegalArgumentException>(factory.create(&schema, &[], &[]));
        assert_contains(&error, &[&format!("The access check for {expected} would never run.")]);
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
        let checker_executor_factory = Checkers::one(coordinate, TestChecker::default());
        DispatcherRegistryFactory { checker_executor_factory, ..DispatcherRegistryFactory::default() }.create(
            &schema,
            &[],
            &[],
        )
    };
    let error = failure::<IllegalArgumentException>(create("Shop"));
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
    failure::<MissingResolversException>(factory.create(&schema, &[], &[]));
    factory.create(&schema, &[module("test", resolvers(&["Foo.a"]))], &[]).unwrap();
}
