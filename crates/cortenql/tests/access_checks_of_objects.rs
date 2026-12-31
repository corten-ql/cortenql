//! Access checks that require fields of the object, and those of whole types, in a running service.
use std::sync::Arc;

use cortenql::prelude::*;
use schema::{diary, query, Diary};
use serde_json::{json, Value};

mod schema {
    cortenql::schema!("tests/schema/access_of_objects.graphqls");
}

/// Who sends the request.
struct Viewer(&'static str);

/// Whom somebody lets read the diary.
struct Friends(Vec<(&'static str, &'static str)>);

fn viewer(ctx: &Context) -> &'static str {
    ctx.request_context::<Viewer>().map_or("nobody", |viewer| viewer.0)
}

mod diaries {
    use super::*;

    #[resolver]
    async fn one(ctx: FieldContext<query::Diary>) -> FieldResult<query::Diary> {
        let owner = ctx.arguments().owner()?;
        Diary::builder(&ctx).owner(owner).text("Dear diary".to_owned()).secret("7".to_owned()).build().map(Some)
    }

    #[resolver]
    async fn all(ctx: FieldContext<query::Diaries>) -> FieldResult<query::Diaries> {
        let diary = |owner: &str| Diary::builder(&ctx).owner(owner).text("Dear diary".to_owned()).build();
        Ok(vec![diary("Ana")?, diary("Ben")?])
    }

    #[resolver]
    async fn by_id(ctx: NodeContext<Diary>) -> NodeResult<Diary> {
        Diary::builder(&ctx).id(ctx.id().clone()).owner("Ana").text("Dear diary".to_owned()).build()
    }

    #[resolver]
    async fn last_read(ctx: FieldContext<query::LastRead>) -> FieldResult<query::LastRead> {
        Ok(Some(ctx.node_ref(&ctx.global_id_for::<Diary>("1"))?.into()))
    }

    #[resolver]
    async fn lock(_: FieldContext<diary::Lock>) -> FieldResult<diary::Lock> {
        Err(Error::message("The lock is broken"))
    }

    #[resolver(object = "secret")]
    async fn summary(ctx: FieldContext<diary::Summary>) -> FieldResult<diary::Summary> {
        ctx.object_value().await?.try_secret()
    }

    /// Checks a type, with a field of the object and a service.
    #[access_check(object = "owner")]
    async fn only_friends(ctx: TypeCheckContext<Diary>, friends: &Friends) -> Result<()> {
        let owner = ctx.object_value()?.try_owner()?;
        let viewer = viewer(&ctx);
        if owner == viewer || friends.0.contains(&(&owner, viewer)) {
            return Ok(());
        }
        Err(Error::message(format!("{viewer} is no friend of {owner}")))
    }

    /// Checks a field, with another field of the object.
    #[access_check(object = "owner")]
    async fn only_the_owner(ctx: FieldCheckContext<diary::Secret>) -> Result<()> {
        if ctx.object_value()?.try_owner()? == viewer(&ctx) {
            return Ok(());
        }
        Err(Error::message("Only for the owner"))
    }

    pub fn module() -> Resolvers {
        let friends = Friends(vec![("Ana", "Cleo")]);
        resolvers!("diaries", Services::default().with(Arc::new(friends))).unwrap()
    }
}

async fn service(module: Resolvers) -> Result<CortenQL> {
    compose([Module::new(schema::SDL, module)])?.build().await
}

/// Another way to the same object must not be a way around the check.
#[tokio::test]
async fn a_type_is_checked_behind_ids_and_abstract_types() {
    let service = service(diaries::module()).await.unwrap();
    let id = cortenql::GlobalIdCodec::serialize(&cortenql::DefaultGlobalIdCodec, "Diary", "1");
    for (field, query) in [
        ("node", format!(r#"{{ node(id: "{id}") {{ id ... on Diary {{ text }} }} }}"#)),
        ("lastRead", "{ lastRead { ... on Diary { text } } }".to_owned()),
        ("lastRead", "{ lastRead { __typename } }".to_owned()),
    ] {
        let (data, errors) = run(&service, "Ana", &query).await;
        assert!(data[field].is_object() && errors.is_empty(), "{query}: {data} {errors:?}");
        let (data, errors) = run(&service, "Ben", &query).await;
        assert_eq!(json!({ field: null }), data, "{query}");
        assert!(errors.len() == 1 && errors[0].contains("Ben is no friend of Ana"), "{query}: {errors:?}");
    }
}

/// The data of the response, and the messages of its errors.
async fn run(service: &CortenQL, viewer: &'static str, query: &str) -> (Value, Vec<String>) {
    let input = ExecutionInput::builder().schema_id(SchemaId::Base).operation_text(query);
    let input = input.request_context(Arc::new(Viewer(viewer))).build().unwrap();
    let response = Value::Object(service.execute(input).await.unwrap().to_specification());
    let errors = response["errors"].as_array().into_iter().flatten();
    (response["data"].clone(), errors.map(|error| error["message"].as_str().unwrap().to_owned()).collect())
}

#[tokio::test]
async fn a_type_is_checked_wherever_its_objects_are() {
    let service = service(diaries::module()).await.unwrap();
    let one = r#"{ diary(owner: "Ana") { text } }"#;
    for viewer in ["Ana", "Cleo"] {
        assert_eq!((json!({ "diary": { "text": "Dear diary" } }), vec![]), run(&service, viewer, one).await);
    }
    let (data, errors) = run(&service, "Ben", one).await;
    assert_eq!(json!({ "diary": null }), data);
    assert!(errors.len() == 1 && errors[0].contains("Ben is no friend of Ana"), "{errors:?}");
    // The items of a list have a check each.
    let (data, errors) = run(&service, "Cleo", "{ diaries { owner } }").await;
    assert_eq!(Value::Null, data);
    assert!(errors.len() == 1 && errors[0].contains("Cleo is no friend of Ben"), "{errors:?}");
}

#[tokio::test]
async fn a_field_is_checked_for_clients_and_for_resolvers() {
    let service = service(diaries::module()).await.unwrap();
    let query = r#"{ diary(owner: "Ana") { text secret summary } }"#;
    let all = json!({ "diary": { "text": "Dear diary", "secret": "7", "summary": "7" } });
    assert_eq!((all, vec![]), run(&service, "Ana", query).await);
    let (data, errors) = run(&service, "Cleo", query).await;
    assert_eq!(json!({ "diary": { "text": "Dear diary", "secret": null, "summary": null } }), data);
    assert!(errors.len() == 2 && errors.iter().all(|error| error.contains("Only for the owner")), "{errors:?}");
}

/// A soft getter gives null for a failed field in a resolver. A check would then decide without knowing.
#[tokio::test]
async fn a_failed_field_denies_access() {
    mod checks {
        use super::*;

        #[access_check(object = "lock")]
        async fn unlocked(ctx: FieldCheckContext<diary::Text>) -> Result<()> {
            match ctx.object_value()?.lock()? {
                Some(_) => Err(Error::message("Locked")),
                None => Ok(()),
            }
        }
        #[resolver]
        async fn one(ctx: FieldContext<query::Diary>) -> FieldResult<query::Diary> {
            super::Diary::builder(&ctx).owner("Ana").text("Dear diary".to_owned()).build().map(Some)
        }
        #[resolver]
        async fn lock(_: FieldContext<diary::Lock>) -> FieldResult<diary::Lock> {
            Err(Error::message("The lock is broken"))
        }
        pub fn module() -> Resolvers {
            resolvers!("checks").unwrap()
        }
    }
    let schema = SchemaConfiguration::from_sdl(schema::SDL);
    let builder = CortenQL::builder().with_schema_configuration(schema).with_missing_resolvers_allowed(true);
    let service = builder.with_modules(load_modules([checks::module()]).unwrap()).build().await.unwrap();
    let (data, errors) = run(&service, "Ana", r#"{ diary(owner: "Ana") { text } }"#).await;
    assert_eq!(json!({ "diary": { "text": null } }), data);
    assert!(errors.len() == 1 && errors[0].contains("The lock is broken"), "{errors:?}");
}

/// The service does not start, so nobody finds out from a request that a check does not work.
#[tokio::test]
async fn a_mistake_in_a_check_is_found_when_the_service_starts() {
    macro_rules! message {
        ($module:ident, $arguments:tt, ($($service:tt)*)) => {{
            mod $module {
                use super::*;

                #[access_check $arguments]
                async fn check(_: TypeCheckContext<Diary> $($service)*) -> Result<()> {
                    Ok(())
                }
                pub fn module() -> Result<Resolvers> {
                    resolvers!("mistakes")
                }
            }
            let failure = match $module::module() {
                Ok(module) => service(module).await.err(),
                Err(error) => Some(error),
            };
            failure.unwrap().to_string()
        }};
    }
    let syntax = message!(syntax, (object = "owner {"), ());
    assert!(syntax.contains("What the access check access_checks_of_objects::"), "{syntax}");
    assert!(syntax.contains("::check requires is not valid: ") && syntax.contains("syntax error"), "{syntax}");
    let variable = message!(variable, (object = "owner @include(if: $a)"), ());
    assert!(variable.contains("unresolvable variable references: [a]"), "{variable}");
    let unknown = message!(unknown, (object = "nope"), ());
    assert!(unknown.contains("Diary") && unknown.contains("'nope'"), "{unknown}");
    let missing = message!(missing, (object = "owner"), (, _: &Friends));
    assert!(missing.contains("The access check check needs a access_checks_of_objects::Friends"), "{missing}");
}
