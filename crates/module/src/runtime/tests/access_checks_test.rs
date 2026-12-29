use crate::api::context::Context;

use super::starwars::*;
use super::*;
use crate::runtime::access_checks::AccessChecks;

/// A field without a resolver of its own is guarded too, and so is a resolver that requires it.
#[tokio::test]
async fn all_checks_of_a_field_must_allow_access() {
    let module = module()
        .field::<query::Film, _>(|ctx| async move {
            Film::builder(&ctx).id(ctx.arguments().id()?).title("A New Hope").type_("film").build().map(Some)
        })
        .field_with::<film::Summary, _>(
            || Requirements::object("type"),
            |ctx| async move { ctx.object_value().await?.try_type() },
        );
    let is_role = |role: &'static str, error: &'static str| {
        move |ctx: &Context| match ctx.request_context::<Vec<&str>>() {
            Some(roles) if roles.contains(&role) => Ok(()),
            _ => Err(failure(error)),
        }
    };
    let checks = AccessChecks::new()
        .field(film::Type, is_role("editor", "not an editor"))
        .field(film::Type, is_role("admin", "not an admin"));
    let service = builder([module]).unwrap().with_checker_executor_factory(Arc::new(checks)).build().await.unwrap();
    let query = format!("{{ film(id: \"{}\") {{ title type summary }} }}", global_id("Film", "1"));
    for (roles, value, denied) in [
        (vec!["editor", "admin"], json!("film"), None),
        (vec!["editor"], JsonValue::Null, Some("not an admin")),
        (vec![], JsonValue::Null, Some("not an editor")),
    ] {
        let input = ExecutionInput::builder()
            .schema_id(SchemaId::Base)
            .operation_text(&*query)
            .request_context(Arc::new(roles));
        let result = service.execute(input.build().unwrap()).await.unwrap();
        let response = JsonValue::Object(result.to_specification());
        let film = json!({ "title": "A New Hope", "type": value, "summary": value });
        assert_eq!(film, response["data"]["film"]);
        let errors: Vec<_> = response["errors"].as_array().into_iter().flatten().collect();
        assert_eq!(if denied.is_some() { 2 } else { 0 }, errors.len(), "{errors:?}");
        for error in errors {
            assert!(error["message"].as_str().unwrap().contains(denied.unwrap()), "{error}");
        }
    }
}

/// Whoever looks at the object through the type or through the interface, all checks of both apply.
#[tokio::test]
async fn a_check_on_an_interface_guards_the_types_that_implement_it() {
    let droid =
        |ctx: NodeContext<Droid>| async move { Droid::builder(&ctx).id(ctx.id().clone()).name("R2-D2").build() };
    let denying = |error: &'static str| move |_: &Context| Err(failure(error));
    let allowing = |_: &Context| Ok(());
    for (checks, denied) in [
        (AccessChecks::new().field(character::Name, denying("character")), "character"),
        (AccessChecks::new().field(character::Name, allowing).field(droid::Name, denying("droid")), "droid"),
        (AccessChecks::new().field(droid::Name, allowing).field(character::Name, denying("character")), "character"),
    ] {
        let service = builder([module().node::<Droid, _>(droid)]).unwrap();
        let service = service.with_checker_executor_factory(Arc::new(checks)).build().await.unwrap();
        for type_name in ["Character", "Droid"] {
            let query =
                format!("{{ node(id: \"{}\") {{ ... on {type_name} {{ id name }} }} }}", global_id("Droid", "1"));
            let result = service.execute(ExecutionInput::new(query, SchemaId::Base)).await.unwrap();
            let response = JsonValue::Object(result.to_specification());
            assert_eq!(json!({"id": global_id("Droid", "1"), "name": null}), response["data"]["node"]);
            assert!(response["errors"][0]["message"].as_str().unwrap().contains(denied), "{response}");
        }
    }
}
