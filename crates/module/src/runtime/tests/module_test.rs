// Ported from ViaductModernExecutorFactoryTest.kt and FileBasedBootstrapContractTest.kt
use super::starwars::*;
use super::*;

struct Nothing;
impl FieldResolver<query::Echo> for Nothing {
    async fn resolve(&self, _: FieldContext<query::Echo>) -> Result<Option<Scalars>> {
        Ok(None)
    }
}
impl NodeResolver<Film> for Nothing {
    async fn resolve(&self, _: NodeContext<Film>) -> Result<Film> {
        Err(failure("no films"))
    }
}

#[tokio::test]
async fn resolvers_of_several_modules() {
    let first = TenantModule::new("first").with_field::<query::Echo, _>(Nothing);
    let second = TenantModule::new("second").field::<query::Heroes, _>(|_| async { Ok(vec![]) });
    let response = execute([first, second], ExecutionInput::new("{ echo { int } heroes { name } }")).await;
    assert_eq!(Response { data: json!({ "echo": null, "heroes": [] }), errors: vec![] }, response);
}

#[tokio::test]
async fn a_module_has_one_resolver_for_each_field_and_node() {
    let error = |module: TenantModule| async { (*service([module]).await.err().unwrap()).to_string() };
    let fields = module().with_field::<query::Echo, _>(Nothing).with_field::<query::Echo, _>(Nothing);
    assert_eq!("Module 'test' has more than one resolver for Query.echo", error(fields).await);
    let nodes = module().with_node::<Film, _>(Nothing).with_node::<Film, _>(Nothing);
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
    let modules = load_modules([module().with_node::<Film, _>(Nothing)]).unwrap();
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
    assert_eq!("Module 'test' has more than one fragment named 'Kind'", (*error).to_string());
}
