// Ported from ViaductModernExecutorFactoryTest.kt and FileBasedBootstrapContractTest.kt
use super::starwars::*;
use super::*;

/// Adds a resolver of `Query.echo`, always null.
fn echo(module: Resolvers) -> Resolvers {
    module.field::<query::Echo, _>(|_| async { Ok(None) })
}
/// Adds a resolver of films that finds none.
fn films(module: Resolvers) -> Resolvers {
    module.node::<Film, _>(|_| async { Err(failure("no films")) })
}

#[tokio::test]
async fn resolvers_of_several_modules() {
    let first = echo(Resolvers::new("first"));
    let second = Resolvers::new("second").field::<query::Heroes, _>(|_| async { Ok(vec![]) });
    let response =
        execute([first, second], ExecutionInput::new("{ echo { int } heroes { name } }", SchemaId::Base)).await;
    assert_eq!(Response { data: json!({ "echo": null, "heroes": [] }), errors: vec![] }, response);
}

#[tokio::test]
async fn a_module_has_one_resolver_for_each_field_and_node() {
    let error = |module: Resolvers| async { service([module]).await.err().unwrap().to_string() };
    let fields = echo(echo(module()));
    assert_eq!("Module 'test' has more than one resolver for Query.echo", error(fields).await);
    let nodes = films(films(module()));
    assert_eq!("Module 'test' has more than one resolver for Film", error(nodes).await);
}

#[tokio::test]
async fn resolvers_are_named_in_errors() {
    let module = module().field::<query::Echo, _>(|_| async { Err(failure("broken")) });
    let Response { errors, .. } = run(module, "{ echo { int } }").await;
    assert_eq!(1, errors.len());
    assert!(errors[0].contains("broken"), "{errors:?}");
}

#[tokio::test]
async fn missing_resolvers_are_reported() {
    let modules = load_modules([films(module())]).unwrap();
    let sdl = include_str!("../../../../codegen/testdata/starwars.graphqls");
    let builder = CortenQL::builder().with_schema_configuration(SchemaConfiguration::from_sdl(sdl));
    let error = builder.with_modules(modules).build().await.err().unwrap().to_string();
    assert!(error.contains("Query.echo") || error.contains("Query.film"), "{error}");
}

#[test]
fn a_module_has_one_fragment_for_each_name() {
    let module = module().with_named_fragments("fragment Title on Film { title } fragment Kind on Film { type }");
    assert!(module.clone().with_named_fragments("fragment Year on Film { id }").resolvers().is_ok());
    let error = module.with_named_fragments("fragment Kind on Film { id }").resolvers().err().unwrap();
    assert_eq!("Module 'test' has more than one fragment named 'Kind'", error.to_string());
}
