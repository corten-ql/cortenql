//! Schemas with names that are difficult for Rust.
use cortenql::prelude::*;
use serde_json::json;

mod schema {
    cortenql::schema!("tests/schema/names.graphqls");
}
/// Without a query field, the query type gets a field of its own.
mod types {
    cortenql::schema!("tests/schema/types.graphqls");
}

#[resolver]
async fn result(ctx: FieldContext<schema::query::Result>) -> FieldResult<schema::query::Result> {
    let ok = schema::Ok::builder(&ctx).__(1).clone_("copy").build()?;
    assert_eq!((Some(1), Some("copy".to_owned())), (ok.__()?, ok.clone().clone_()?));
    Ok(Some(ok.into()))
}

#[resolver]
async fn pages(ctx: FieldContext<schema::query::Pages>) -> FieldResult<schema::query::Pages> {
    let nodes = vec![1, 2].into_iter().map(|number| schema::Ok::builder(&ctx).__(number).build()).collect();
    let nodes: Result<Vec<_>> = nodes;
    schema::Some::builder(&ctx).from_list(ctx.arguments(), nodes?, 10, |node| Ok(Some(node))).build().map(Some)
}

#[tokio::test]
async fn types_can_have_the_names_of_the_standard_library() {
    assert_eq!("type Film { title: String }\n\n", types::SDL);
    let modules = [Module::new(schema::SDL, cortenql::resolvers!("names").unwrap())];
    let service = compose(modules).unwrap().build().await.unwrap();
    let query = "{ result { ... on Ok { _ clone } } pages(first: 1) { edges { node { _ } } } }";
    let result = service.execute(ExecutionInput::new(query), &SchemaId::Base).await.unwrap();
    let expected = json!({"result": {"_": 1, "clone": "copy"}, "pages": {"edges": [{"node": {"_": 1}}]}});
    assert_eq!(json!({ "data": expected }), json!(result.to_specification()));
}
