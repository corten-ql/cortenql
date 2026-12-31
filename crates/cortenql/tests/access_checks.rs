//! Access checks that are functions with `#[access_check]`, in a running service.
use std::sync::Arc;

use cortenql::prelude::*;
use schema::{diary, mutation, query, Diary};
use serde_json::{json, Value};

mod schema {
    cortenql::schema!("tests/schema/access.graphqls");
}

/// Who sends the request.
struct Viewer(&'static str);
fn viewer(ctx: &Context) -> &'static str {
    ctx.request_context::<Viewer>().map_or("nobody", |viewer| viewer.0)
}

/// Who may read secrets.
struct Friends(Vec<&'static str>);

mod diaries {
    use super::*;

    #[resolver]
    async fn one(ctx: FieldContext<query::Diary>) -> FieldResult<query::Diary> {
        Diary::builder(&ctx).text("Dear diary".to_owned()).secret("7".to_owned()).build().map(Some)
    }

    #[resolver]
    async fn burn(_: FieldContext<mutation::Burn>) -> FieldResult<mutation::Burn> {
        Ok(Some(true))
    }

    #[resolver(object = "secret")]
    async fn summary(ctx: FieldContext<diary::Summary>) -> FieldResult<diary::Summary> {
        ctx.object_value().await?.try_secret()
    }

    /// Asks a service. The field has no resolver.
    #[access_check]
    async fn only_friends(ctx: FieldCheckContext<diary::Secret>, friends: &Friends) -> Result<()> {
        if friends.0.contains(&viewer(&ctx)) {
            return Ok(());
        }
        Err(Error::message("Only for friends"))
    }

    /// Looks at the arguments of a mutation.
    #[access_check]
    async fn only_ones_own(ctx: FieldCheckContext<mutation::Burn>) -> Result<()> {
        if ctx.arguments().owner()? == viewer(&ctx) {
            return Ok(());
        }
        Err(Error::message("Only for the owner"))
    }

    /// A second check of the field, which must allow access too.
    #[access_check]
    async fn nobody_burns_the_diary_of_ben(ctx: FieldCheckContext<mutation::Burn>) -> Result<()> {
        if ctx.arguments().owner()? == "Ben" {
            return Err(Error::message("It is needed in a museum"));
        }
        Ok(())
    }

    pub fn module(services: Services) -> Result<Resolvers> {
        resolvers!("diaries", services)
    }
}

async fn service() -> CortenQL {
    let resolvers = diaries::module(Services::default().with(Arc::new(Friends(vec!["Cleo"])))).unwrap();
    compose([Module::new(schema::SDL, resolvers)]).unwrap().build().await.unwrap()
}

/// The data of the response, and the messages of its errors.
async fn run(viewer: &'static str, query: &str) -> (Value, Vec<String>) {
    let input = ExecutionInput::builder().schema_id(SchemaId::Base).operation_text(query);
    let input = input.request_context(Arc::new(Viewer(viewer))).build().unwrap();
    let response = Value::Object(service().await.execute(input).await.unwrap().to_specification());
    let errors = response["errors"].as_array().into_iter().flatten();
    (response["data"].clone(), errors.map(|error| error["message"].as_str().unwrap().to_owned()).collect())
}

#[tokio::test]
async fn a_field_is_checked_for_clients_and_for_resolvers() {
    let query = r#"{ diary(owner: "Ana") { text secret summary } }"#;
    let all = json!({ "diary": { "text": "Dear diary", "secret": "7", "summary": "7" } });
    assert_eq!((all, vec![]), run("Cleo", query).await);
    let (data, errors) = run("Ben", query).await;
    assert_eq!(json!({ "diary": { "text": "Dear diary", "secret": null, "summary": null } }), data);
    assert!(errors.len() == 2 && errors.iter().all(|error| error.contains("Only for friends")), "{errors:?}");
}

#[tokio::test]
async fn a_denied_mutation_does_not_run() {
    let burn = |owner: &str| format!("mutation {{ burn(owner: \"{owner}\") }}");
    assert_eq!((json!({ "burn": true }), vec![]), run("Ana", &burn("Ana")).await);
    for (viewer, owner, denied) in [("Cleo", "Ana", "Only for the owner"), ("Ben", "Ben", "needed in a museum")] {
        let (data, errors) = run(viewer, &burn(owner)).await;
        assert_eq!(json!({ "burn": null }), data);
        assert!(errors.len() == 1 && errors[0].contains(denied), "{errors:?}");
    }
}

#[test]
fn a_missing_service_is_found_when_the_service_starts() {
    let message = diaries::module(Services::default()).err().unwrap().to_string();
    assert!(message.contains("The access check only_friends needs a access_checks::Friends"), "{message}");
}
