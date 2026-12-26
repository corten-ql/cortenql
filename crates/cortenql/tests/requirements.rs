//! What a resolver declares with `#[resolver(...)]`, and a fragment with `#[fragment]`, in a running service.
#![deny(deprecated)]
use std::sync::Arc;

use cortenql::prelude::*;
use schema::{person, query, Person, PersonCardArguments};
use serde_json::json;

mod schema {
    cortenql::schema!("tests/schema/requirements.graphqls");
}

struct Hello(&'static str);

#[resolver]
async fn luke(ctx: FieldContext<query::Person>) -> FieldResult<query::Person> {
    Person::builder(&ctx).first("Luke").last("Skywalker").build()
}

#[resolver]
async fn title(ctx: FieldContext<query::Title>) -> FieldResult<query::Title> {
    Ok(format!("{} {}", ctx.arguments().rank()?, ctx.arguments().name()?))
}

#[resolver(object = "first last @skip(if: $short)", variables(short = argument("short")))]
async fn greeting(ctx: FieldContext<person::Greeting>, hello: &Hello) -> FieldResult<person::Greeting> {
    let person = ctx.object_value().await?;
    let first = person.first_or_throw()?;
    let name = if ctx.arguments().short()? { first } else { format!("{first} {}", person.last_or_throw()?) };
    Ok(format!("{}, {name}", hello.0))
}

/// What `Label` requires of its person. Deprecated, which must not give a warning at the attribute.
#[fragment]
#[deprecated]
const NAMES: &str = "fragment Names on Person { first last }";

#[resolver(
    object = "...Names",
    query = "person { first } title(name: $who, rank: $rank)",
    variables(who = object_field("last"), rank = query_field("person.first")),
)]
async fn label(ctx: FieldContext<person::Label>, hello: &Hello) -> FieldResult<person::Label> {
    let first = ctx.object_value().await?.first_or_throw()?;
    Ok(format!("{}, {first} and {}", hello.0, ctx.query_value().await?.title_or_throw()?))
}

/// Has a variable that a function computes, next to one from an argument.
#[resolver(
    object = "last @include(if: $formal)",
    query = "title(name: $who)",
    variables(who = computed("String!"), formal = argument("formal")),
    provider = card_variables,
)]
async fn card(ctx: FieldContext<person::Card>) -> FieldResult<person::Card> {
    let title = ctx.query_value().await?.title_or_throw()?;
    Ok(if ctx.arguments().formal()? { title + " " + &ctx.object_value().await?.last_or_throw()? } else { title })
}
async fn card_variables(ctx: VariablesContext<PersonCardArguments>) -> Result<Variables> {
    let who = if ctx.arguments().formal()? { "L." } else { "Luke" };
    Ok(Variables::new().with("who", who.to_owned()))
}

#[tokio::test]
async fn resolvers_get_what_their_attributes_name() -> Result<()> {
    let module = resolvers!("people", Services::default().with(Arc::new(Hello("Hi"))))?;
    let service = compose([Module::new(schema::SDL, module)])?.build().await?;
    let query = "{ person { greeting(short: false) short: greeting(short: true) label } }";
    let result = service.execute(ExecutionInput::new(query), &SchemaId::Base).await?;
    let person =
        json!({ "greeting": "Hi, Luke Skywalker", "short": "Hi, Luke", "label": "Hi, Luke and Luke Skywalker" });
    assert_eq!(json!({ "data": { "person": person } }), json!(result.to_specification()));

    let query = "{ person { card(formal: true) short: card(formal: false) } }";
    let result = service.execute(ExecutionInput::new(query), &SchemaId::Base).await?;
    let person = json!({ "card": "Master L. Skywalker", "short": "Master Luke" });
    assert_eq!(json!({ "data": { "person": person } }), json!(result.to_specification()));
    Ok(())
}
