//! What a resolver declares with `#[resolver(...)]` and `#[inject(...)]`, and a fragment with `#[fragment]`, in a
//! running service.
use std::sync::Arc;

use cortenql::prelude::*;
use schema::{person, query, Person, PersonCardArguments};
use serde_json::json;

mod schema {
    cortenql::schema!("tests/schema/requirements.graphqls");
}

struct Hello(&'static str);

struct Luke;
#[resolver]
impl FieldResolver<query::Person> for Luke {
    async fn resolve(&self, ctx: FieldContext<query::Person>) -> Result<Person> {
        Person::builder(&ctx).first("Luke").last("Skywalker").build()
    }
}

struct Title;
#[resolver]
impl FieldResolver<query::Title> for Title {
    async fn resolve(&self, ctx: FieldContext<query::Title>) -> Result<String> {
        Ok(format!("{} {}", ctx.arguments().rank()?, ctx.arguments().name()?))
    }
}

struct Greeting {
    hello: Arc<Hello>,
}
#[resolver(object = "first last @skip(if: $short)", variables(short = argument("short")))]
#[inject(hello)]
impl FieldResolver<person::Greeting> for Greeting {
    async fn resolve(&self, ctx: FieldContext<person::Greeting>) -> Result<String> {
        let person = ctx.object_value().await?;
        let first = person.first_or_throw()?;
        let name = if ctx.arguments().short()? { first } else { format!("{first} {}", person.last_or_throw()?) };
        Ok(format!("{}, {name}", self.hello.0))
    }
}

/// What `Label` requires of its person.
#[fragment]
const NAMES: &str = "fragment Names on Person { first last }";

struct Label {
    hello: Arc<Hello>,
}
#[inject(hello)]
#[resolver(
    object = "...Names",
    query = "person { first } title(name: $who, rank: $rank)",
    variables(who = object_field("last"), rank = query_field("person.first")),
)]
impl FieldResolver<person::Label> for Label {
    async fn resolve(&self, ctx: FieldContext<person::Label>) -> Result<String> {
        let first = ctx.object_value().await?.first_or_throw()?;
        Ok(format!("{}, {first} and {}", self.hello.0, ctx.query_value().await?.title_or_throw()?))
    }
}

/// Has a variable that a function computes, next to one from an argument.
struct Card;
#[resolver(
    object = "last @include(if: $formal)",
    query = "title(name: $who)",
    variables(who = computed("String!"), formal = argument("formal")),
    provider = card_variables,
)]
impl FieldResolver<person::Card> for Card {
    async fn resolve(&self, ctx: FieldContext<person::Card>) -> Result<String> {
        let title = ctx.query_value().await?.title_or_throw()?;
        Ok(if ctx.arguments().formal()? { title + " " + &ctx.object_value().await?.last_or_throw()? } else { title })
    }
}
async fn card_variables(ctx: VariablesContext<PersonCardArguments>) -> Result<Variables> {
    let who = if ctx.arguments().formal()? { "L." } else { "Luke" };
    Ok(Variables::new().with("who", who.to_owned()))
}

#[tokio::test]
async fn resolvers_get_what_their_attributes_name() -> Result<()> {
    let module = tenant_module!("people", Services::default().with(Arc::new(Hello("Hi"))))?;
    let service = compose([Tenant::new(schema::SDL, module)])?.build().await?;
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
