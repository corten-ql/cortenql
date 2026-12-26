//! Variables of `ctx.query`, in a running service.
use cortenql::prelude::*;
use schema::{query, Query};
use serde_json::json;

mod schema {
    cortenql::schema!("tests/schema/queries.graphqls");
}

#[resolver]
async fn log(ctx: FieldContext<query::Log>) -> FieldResult<query::Log> {
    Ok(Some(ctx.arguments().events()?.into()))
}

#[resolver]
async fn log_one(ctx: FieldContext<query::LogOne>) -> FieldResult<query::LogOne> {
    ctx.arguments().event().map(Some)
}

#[resolver]
async fn in_list(ctx: FieldContext<query::InList>) -> FieldResult<query::InList> {
    let variables = Variables::new().with("kind", "a".to_owned());
    ctx.query::<Query>("log(events: [{ kind: $kind }])", variables).await?.log_or_throw()
}

#[resolver]
async fn null_inside(ctx: FieldContext<query::NullInside>) -> FieldResult<query::NullInside> {
    let variables = Variables::new().with("note", None::<String>);
    ctx.query::<Query>("logOne(event: { note: $note })", variables).await?.log_one_or_throw()
}

/// The type of the whole argument is not the one of a value inside of it.
#[tokio::test]
async fn values_inside_json_stay_as_they_are() -> Result<()> {
    let service = compose([Module::new(schema::SDL, resolvers!("queries")?)])?.build().await?;
    let result = service.execute(ExecutionInput::new("{ inList nullInside }"), &SchemaId::Base).await?;
    let expected = json!({ "inList": [{ "kind": "a" }], "nullInside": { "note": null } });
    assert_eq!(json!({ "data": expected }), json!(result.to_specification()));
    Ok(())
}
