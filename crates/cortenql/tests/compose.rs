//! Services composed of modules that each bring their schema and their resolvers.
use std::sync::Arc;

use cortenql::prelude::*;
use serde_json::{json, Value};

/// What a module answers with. Both modules use this type, each with its own value.
pub struct Answer(&'static str);

mod characters {
    use super::*;

    mod generated {
        // The caller's macros must not intercept the schema embedded for startup.
        #[allow(unused_macros)]
        macro_rules! include_str {
            ($path:expr) => {
                compile_error!("schema! used the caller's include_str!")
            };
        }

        cortenql::schema!("tests/schema/characters.graphqls");
    }

    #[resolver]
    async fn hero(_: FieldContext<generated::query::Hero>, answer: &Answer) -> FieldResult<generated::query::Hero> {
        Ok(answer.0.into())
    }

    pub fn module(answer: &'static str) -> Result<Module> {
        Ok(Module::new(generated::SDL, resolvers!("characters", Services::default().with(Arc::new(Answer(answer))))?))
    }
    /// As `module!` makes it, so the app gives the answer.
    pub fn package() -> Module {
        let rust_module = cortenql::module::runtime::__cortenql_registration_path!();
        Module::__of_package("characters", "/missing", rust_module, generated::SDL, &[])
    }
    pub fn without_services() -> Result<Module> {
        Ok(Module::new(generated::SDL, resolvers!("characters")?))
    }
    /// The same resolvers under another name, without a schema.
    pub fn resolvers_again() -> Result<Module> {
        Ok(Module::new("", resolvers!("characters again", Services::default().with(Arc::new(Answer("Han"))))?))
    }
    pub fn schema_only() -> Module {
        Module::new(generated::SDL, Resolvers::new("characters"))
    }
}

mod planets {
    use super::*;

    mod generated {
        cortenql::schema!("tests/schema/planets.graphqls",);
    }

    #[cortenql::resolver]
    async fn planet(
        _: FieldContext<generated::query::Planet>,
        answer: &Answer,
    ) -> FieldResult<generated::query::Planet> {
        Ok(answer.0.into())
    }

    pub fn module(answer: &'static str) -> Result<Module> {
        Ok(Module::new(generated::SDL, resolvers!("planets", Services::default().with(Arc::new(Answer(answer))))?))
    }
    /// As `module!` makes it, so the app gives the answer.
    pub fn package() -> Module {
        let rust_module = cortenql::module::runtime::__cortenql_registration_path!();
        Module::__of_package("planets", "/missing", rust_module, generated::SDL, &[])
    }
}

/// Defines `Query.hero` like `characters`, with another type.
mod clash {
    use super::*;

    #[allow(dead_code)]
    mod generated {
        cortenql::schema!("tests/schema/clash.graphqls");
    }

    pub fn module() -> Module {
        Module::new(generated::SDL, Resolvers::new("clash"))
    }
}

async fn run(service: &CortenQL, query: &str) -> Value {
    let result = service.execute(ExecutionInput::new(query), &SchemaId::Base).await.unwrap();
    Value::Object(result.to_specification())
}

async fn build_error(modules: impl IntoIterator<Item = Module>) -> String {
    let error = compose(modules).unwrap().build().await.err().expect("the service must not start");
    let mut text = error.to_string();
    let mut cause = std::error::Error::source(&*error);
    while let Some(error) = cause {
        text += &format!(" / {error}");
        cause = error.source();
    }
    text
}

#[tokio::test]
async fn modules_answer_one_operation_in_either_order() -> Result<()> {
    let expected = json!({ "data": { "hero": "Leia", "planet": "Alderaan" } });
    let service = compose([characters::module("Leia")?, planets::module("Alderaan")?])?.build().await?;
    assert_eq!(expected, run(&service, "{ hero planet }").await);
    let reversed = compose([planets::module("Alderaan")?, characters::module("Leia")?])?.build().await?;
    assert_eq!(expected, run(&reversed, "{ hero planet }").await);
    Ok(())
}

#[tokio::test]
async fn all_modules_share_what_the_app_gives() -> Result<()> {
    let app = compose([characters::package(), planets::package()])?;
    let service = app.clone().provide(Arc::new(Answer("Leia"))).build().await?;
    let expected = json!({ "data": { "hero": "Leia", "planet": "Leia" } });
    assert_eq!(expected, run(&service, "{ hero planet }").await);
    let error = app.build().await.err().unwrap().to_string();
    assert!(error.contains("Resolver hero needs a compose::Answer"), "{error}");
    Ok(())
}

#[tokio::test]
async fn a_module_that_is_left_out_takes_its_field_with_it() -> Result<()> {
    let service = compose([characters::module("Leia")?])?.build().await?;
    assert_eq!(json!({ "data": { "hero": "Leia" } }), run(&service, "{ hero }").await);
    let response = run(&service, "{ planet }").await;
    let message = response["errors"][0]["message"].as_str().unwrap();
    assert!(message.contains("planet") && message.contains("Query"), "{message}");
    assert!(response.get("data").is_none_or(Value::is_null), "{response}");

    let service = compose([planets::module("Alderaan")?])?.build().await?;
    assert_eq!(json!({ "data": { "planet": "Alderaan" } }), run(&service, "{ planet }").await);
    let response = run(&service, "{ hero }").await;
    let message = response["errors"][0]["message"].as_str().unwrap();
    assert!(message.contains("hero") && message.contains("Query"), "{message}");
    Ok(())
}

#[tokio::test]
async fn services_in_one_process_do_not_share_modules_or_state() -> Result<()> {
    let both = compose([characters::module("Leia")?, planets::module("Alderaan")?])?.build().await?;
    let only_characters = compose([characters::module("Luke")?])?.build().await?;
    let only_planets = compose([planets::module("Tatooine")?])?.build().await?;
    for _ in 0..2 {
        assert_eq!(json!({ "data": { "hero": "Leia", "planet": "Alderaan" } }), run(&both, "{ hero planet }").await);
        assert_eq!(json!({ "data": { "hero": "Luke" } }), run(&only_characters, "{ hero }").await);
        assert_eq!(json!({ "data": { "planet": "Tatooine" } }), run(&only_planets, "{ planet }").await);
        assert!(run(&only_characters, "{ planet }").await.get("errors").is_some());
        assert!(run(&only_planets, "{ hero }").await.get("errors").is_some());
    }
    Ok(())
}

#[tokio::test]
async fn each_module_gets_its_own_service() -> Result<()> {
    // Both resolvers ask for an `Arc<Answer>`.
    let service = compose([characters::module("from characters")?, planets::module("from planets")?])?.build().await?;
    let expected = json!({ "data": { "hero": "from characters", "planet": "from planets" } });
    assert_eq!(expected, run(&service, "{ hero planet }").await);

    let error = characters::without_services().err().expect("the resolver needs a service").to_string();
    assert!(error.contains("Resolver hero") && error.contains("Answer"), "{error}");
    Ok(())
}

#[tokio::test]
async fn a_module_twice() -> Result<()> {
    let error = compose([characters::module("Leia")?, planets::module("Alderaan")?, characters::module("Luke")?]);
    let error = error.err().expect("the name is taken").to_string();
    assert!(error.contains("Module 'characters' is composed more than once"), "{error}");
    Ok(())
}

#[tokio::test]
async fn two_modules_define_one_field() -> Result<()> {
    let error = build_error([characters::module("Leia")?, clash::module()]).await;
    assert!(error.contains("hero"), "{error}");
    Ok(())
}

#[tokio::test]
async fn two_modules_resolve_one_field() -> Result<()> {
    let error = build_error([characters::module("Leia")?, characters::resolvers_again()?]).await;
    assert!(error.contains("Query.hero"), "{error}");
    assert!(error.contains("characters again"), "{error}");
    Ok(())
}

#[tokio::test]
async fn a_field_that_nobody_resolves() -> Result<()> {
    let error = build_error([characters::schema_only(), planets::module("Alderaan")?]).await;
    assert!(error.contains("hero"), "{error}");
    Ok(())
}
