//! What a resolver declares with `#[resolver(...)]` and `#[inject(...)]`, in a running service.
use std::sync::Arc;

use cortenql::prelude::*;
use schema::{person, query, Person};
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
        Ok(format!("Master {}", ctx.arguments().name()?))
    }
}

struct Greeting {
    hello: Arc<Hello>,
}
#[resolver(object = "first last")]
#[inject(hello)]
impl FieldResolver<person::Greeting> for Greeting {
    async fn resolve(&self, ctx: FieldContext<person::Greeting>) -> Result<String> {
        let person = ctx.object_value().await?;
        Ok(format!("{}, {} {}", self.hello.0, person.first_or_throw()?, person.last_or_throw()?))
    }
}

struct Label {
    hello: Arc<Hello>,
}
#[inject(hello)]
#[resolver(object = "first", query = r#"title(name: "Yoda")"#)]
impl FieldResolver<person::Label> for Label {
    async fn resolve(&self, ctx: FieldContext<person::Label>) -> Result<String> {
        let first = ctx.object_value().await?.first_or_throw()?;
        Ok(format!("{}, {first} and {}", self.hello.0, ctx.query_value().await?.title_or_throw()?))
    }
}

#[tokio::test]
async fn resolvers_get_what_their_attributes_name() -> Result<()> {
    let module = tenant_module!("people", Services::default().with(Arc::new(Hello("Hi"))))?;
    let service = compose([Tenant::new(schema::SDL, module)])?.build().await?;
    let query = "{ person { greeting label } }";
    let result = service.execute(ExecutionInput::new(query), &SchemaId::Base).await?;
    let person = json!({ "greeting": "Hi, Luke Skywalker", "label": "Hi, Luke and Master Yoda" });
    assert_eq!(json!({ "data": { "person": person } }), json!(result.to_specification()));
    Ok(())
}
