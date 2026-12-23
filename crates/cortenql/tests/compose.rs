//! Services composed of tenants that each bring their schema and their resolvers.
use std::sync::Arc;

use cortenql::prelude::*;
use serde_json::{json, Value};

/// What a tenant answers with. Both tenants use this type, each with its own value.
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

    struct Lookup {
        answer: Arc<Answer>,
    }
    #[resolver]
    #[inject(answer)]
    impl FieldResolver<generated::query::Hero> for Lookup {
        async fn resolve(&self, _: FieldContext<generated::query::Hero>) -> Result<String> {
            Ok(self.answer.0.into())
        }
    }

    pub fn module(answer: &'static str) -> Result<Tenant> {
        Ok(Tenant::new(
            generated::SDL,
            tenant_module!("characters", Services::default().with(Arc::new(Answer(answer))))?,
        ))
    }
    pub fn without_services() -> Result<Tenant> {
        Ok(Tenant::new(generated::SDL, tenant_module!("characters")?))
    }
    /// The same resolvers under another name, without a schema.
    pub fn resolvers_again() -> Result<Tenant> {
        Ok(Tenant::new("", tenant_module!("characters again", Services::default().with(Arc::new(Answer("Han"))))?))
    }
    pub fn schema_only() -> Tenant {
        Tenant::new(generated::SDL, TenantModule::new("characters"))
    }
}

mod planets {
    use super::*;

    mod generated {
        cortenql::schema!("tests/schema/planets.graphqls",);
    }

    struct Lookup {
        answer: Arc<Answer>,
    }
    #[cortenql::resolver]
    #[cortenql::inject(answer)]
    impl FieldResolver<generated::query::Planet> for Lookup {
        async fn resolve(&self, _: FieldContext<generated::query::Planet>) -> Result<String> {
            Ok(self.answer.0.into())
        }
    }

    pub fn module(answer: &'static str) -> Result<Tenant> {
        Ok(Tenant::new(generated::SDL, tenant_module!("planets", Services::default().with(Arc::new(Answer(answer))))?))
    }
}

/// Defines `Query.hero` like `characters`, with another type.
mod clash {
    use super::*;

    #[allow(dead_code)]
    mod generated {
        cortenql::schema!("tests/schema/clash.graphqls");
    }

    pub fn module() -> Tenant {
        Tenant::new(generated::SDL, TenantModule::new("clash"))
    }
}

async fn run(service: &CortenQL, query: &str) -> Value {
    let result = service.execute(ExecutionInput::new(query), &SchemaId::Base).await.unwrap();
    Value::Object(result.to_specification())
}

async fn build_error(tenants: impl IntoIterator<Item = Tenant>) -> String {
    let error = compose(tenants).unwrap().build().await.err().expect("the service must not start");
    let mut text = error.to_string();
    let mut cause = std::error::Error::source(&*error);
    while let Some(error) = cause {
        text += &format!(" / {error}");
        cause = error.source();
    }
    text
}

#[tokio::test]
async fn tenants_answer_one_operation_in_either_order() -> Result<()> {
    let expected = json!({ "data": { "hero": "Leia", "planet": "Alderaan" } });
    let service = compose([characters::module("Leia")?, planets::module("Alderaan")?])?.build().await?;
    assert_eq!(expected, run(&service, "{ hero planet }").await);
    let reversed = compose([planets::module("Alderaan")?, characters::module("Leia")?])?.build().await?;
    assert_eq!(expected, run(&reversed, "{ hero planet }").await);
    Ok(())
}

#[tokio::test]
async fn a_tenant_that_is_left_out_takes_its_field_with_it() -> Result<()> {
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
async fn services_in_one_process_do_not_share_tenants_or_state() -> Result<()> {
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
async fn each_tenant_gets_the_service_of_its_own_module() -> Result<()> {
    // Both resolvers ask for an `Arc<Answer>`.
    let service = compose([characters::module("from characters")?, planets::module("from planets")?])?.build().await?;
    let expected = json!({ "data": { "hero": "from characters", "planet": "from planets" } });
    assert_eq!(expected, run(&service, "{ hero planet }").await);

    let error = characters::without_services().err().expect("the resolver needs a service").to_string();
    assert!(error.contains("Lookup") && error.contains("Answer"), "{error}");
    Ok(())
}

#[tokio::test]
async fn a_tenant_twice() -> Result<()> {
    let error = compose([characters::module("Leia")?, planets::module("Alderaan")?, characters::module("Luke")?]);
    let error = error.err().expect("the name is taken").to_string();
    assert!(error.contains("Tenant 'characters' is composed more than once"), "{error}");
    Ok(())
}

#[tokio::test]
async fn two_tenants_define_one_field() -> Result<()> {
    let error = build_error([characters::module("Leia")?, clash::module()]).await;
    assert!(error.contains("hero"), "{error}");
    Ok(())
}

#[tokio::test]
async fn two_tenants_resolve_one_field() -> Result<()> {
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
