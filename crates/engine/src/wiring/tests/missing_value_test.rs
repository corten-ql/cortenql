//! An access check denies access if a value that it requires is not there, whoever forgot the value.
//!
//! The checks here allow access unless they read `true`, so a null in place of the value would open them.
use serde_json::json;

use super::harness::*;
use super::selective_helpers::*;
use crate::api::engine_value::EngineValue;

const SDL: &str = "extend type Query { user: User, users: [User], isUserHidden: Boolean }
    type User { name: String, secret: String, isHidden: Boolean, next: User }";
const MISSING: &str = "An access check could not read a value that it requires";

/// Fails only for `true`.
fn is_visible(is_hidden: EngineValue) -> Outcome<()> {
    match is_hidden.to_json() {
        Some(json!(true)) => Err(failure("it is hidden")),
        _ => Ok(()),
    }
}
/// Guards what has a user with `isHidden`.
fn unless_hidden() -> Checker {
    Checker::new(|_, data| is_visible(data["user"].get("isHidden")?)).requiring("user", required("User", "isHidden"))
}
/// A user that is hidden, if the resolver is asked for that.
fn user() -> Resolver {
    let fields = json!({ "name": "Ada", "secret": "s", "isHidden": true });
    Resolver::new(move |call| {
        let fields = pick(call.selections.as_ref().unwrap(), "User", fields.clone());
        std::future::ready(Ok(call.new_object("User", fields)))
    })
    .selective()
}
/// The configuration of a service, unlike that of the other tests, and with the setting that adds errors.
fn with_and_without_errors(module: impl Fn() -> Module) -> [Runner; 2] {
    [false, true].map(|enabled| module().config(|config| config.missing_field_errors_enabled = enabled).engine())
}

/// Breaks the engine on purpose: the resolver is not told about the field that the check requires.
#[tokio::test]
async fn the_engine_forgets_to_ask_for_the_field() {
    let query = "{ user { name secret } }";
    for is_broken in [false, true] {
        let forget = |config: &mut crate::wiring::engine_configuration::EngineConfiguration| {
            config.probe.forgotten.extend(is_broken.then_some("isHidden"));
        };
        let message = if is_broken { MISSING } else { "it is hidden" };
        let field = || module(SDL).field("Query.user", user()).checker("User.secret", unless_hidden()).config(forget);
        for engine in with_and_without_errors(field) {
            let expected = json!({ "user": { "name": "Ada", "secret": null } });
            assert_fails(&engine, query, expected, "/user/secret", message).await;
        }
        let object = || module(SDL).field("Query.user", user()).type_checker("User", unless_hidden()).config(forget);
        for engine in with_and_without_errors(object) {
            assert_fails(&engine, query, json!({ "user": null }), "/user", message).await;
        }
    }
}

#[tokio::test]
async fn a_resolver_leaves_the_field_out() {
    let users = |call: Call| async move {
        let users = [json!({ "name": "Ada" }), json!({ "name": "Bob", "isHidden": null })];
        Ok(users.map(|user| call.new_object("User", user)).to_vec())
    };
    let module = || module(SDL).field("Query.users", Resolver::new(users)).type_checker("User", unless_hidden());
    // Whoever sets a null has decided what the value is.
    let expected = json!({ "users": [null, { "name": "Bob" }] });
    for engine in with_and_without_errors(module) {
        assert_fails(&engine, "{ users { name } }", expected.clone(), "/users[0]", MISSING).await;
    }
}

/// The variable would be null, and the check would read what belongs to that.
#[tokio::test]
async fn a_variable_of_a_check_comes_from_the_field() {
    let from = required("User", "isHidden");
    let next =
        required("User", "next { name @include(if: $isHidden) }").variables_from(&["isHidden"], from, |context| {
            Ok(json!({ "isHidden": context.object_data.get("isHidden")?.to_json() == Some(json!(true)) }))
        });
    let checker = Checker::new(|_, _| Ok(())).requiring("user", next);
    let engine = module(SDL)
        .object("Query.user", json!({ "secret": "s", "next": { "name": "Bob" } }))
        .checker("User.secret", checker)
        .config(|config| config.missing_field_errors_enabled = false)
        .engine();
    assert_fails(&engine, "{ user { secret } }", json!({ "user": { "secret": null } }), "/user/secret", MISSING).await;
}

#[tokio::test]
async fn a_check_queries_the_field() {
    let checker = Checker::with_context(|_, _, context| async move {
        let data = execute_selections(&context, "Query", "user { isHidden }", json!({})).await?;
        is_visible(child(&data, "user")?.get("isHidden")?)
    });
    let engine = module(SDL)
        .object("Query.user", json!({ "name": "Ada" }))
        .value("Query.isUserHidden", json!(false))
        .checker("Query.isUserHidden", checker)
        .config(|config| config.missing_field_errors_enabled = false)
        .engine();
    assert_fails(&engine, "{ isUserHidden }", json!({ "isUserHidden": null }), "/isUserHidden", MISSING).await;
}

/// The resolver returns an object that it has queried. The field was missing there already.
#[tokio::test]
async fn an_object_is_passed_on_without_the_field() {
    let pass_on = |call: Call| async move { call.run_query("user { name isHidden }", json!({})).await?.get("user") };
    let module = || {
        module(&format!("{SDL} extend type Query {{ same: User }}"))
            .object("Query.user", json!({ "name": "Ada", "secret": "s" }))
            .field("Query.same", Resolver::new(pass_on))
            .checker("User.secret", unless_hidden())
            .config(|config| config.missing_field_errors_enabled = false)
    };
    let engine = module().engine();
    // For the client, it stays a null.
    engine.assert_data("{ same { name isHidden } }", json!({ "same": { "name": "Ada", "isHidden": null } })).await;
    let expected = json!({ "same": { "name": "Ada", "secret": null } });
    let result = engine.run("{ same { name secret } }").await;
    assert_eq!(expected, data(&result));
    assert_eq!(vec!["/same/secret"], error_paths(&result));
}

#[tokio::test]
async fn a_null_that_the_schema_does_not_allow() {
    let sdl = "extend type Query { user: User }
        type User { secret: String, isHidden: Boolean!, groups: [String!] }";
    let run = |field: &'static str, value| {
        let checker = Checker::new(move |_, data| data["user"].get(field).map(|_| ()));
        module(sdl)
            .object("Query.user", json!({ "secret": "s", field: value }))
            .checker("User.secret", checker.requiring("user", required("User", field)))
            .engine()
    };
    let expected = json!({ "user": { "secret": null } });
    for (field, value) in [("isHidden", json!(null)), ("groups", json!(["a", null]))] {
        let engine = run(field, value);
        assert_fails(&engine, "{ user { secret } }", expected.clone(), "/user/secret", MISSING).await;
    }
    run("groups", json!(null)).assert_data("{ user { secret } }", json!({ "user": { "secret": "s" } })).await;
}
