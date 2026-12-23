use super::starwars::*;
use super::*;
use crate::registration::Services;
use crate::{fragment, inject, provide, resolver, tenant_module};
use cortenql_tenant_api::input::NoArguments;
use std::sync::atomic::{AtomicUsize, Ordering};

trait Names: Send + Sync {
    fn name(&self, id: &str) -> String;
}
struct Upper;
impl Names for Upper {
    fn name(&self, id: &str) -> String {
        id.to_uppercase()
    }
}

/// Has all kinds of resolvers.
mod team {
    use super::*;

    pub fn module(services: Services) -> Result<TenantModule> {
        tenant_module!("team", services)
    }

    struct Heroes;
    #[resolver]
    impl FieldResolver<query::Heroes> for Heroes {
        async fn resolve(&self, ctx: FieldContext<query::Heroes>) -> Result<Vec<Option<Character>>> {
            let hero = |id: &str| Ok(Some(ctx.node_ref::<Human>(&GlobalID::new(id))?.into()));
            ["luke", "leia"].into_iter().map(hero).collect()
        }
    }

    mod nodes {
        use super::*;

        struct HumanNode {
            names: Arc<dyn Names>,
            prefix: Arc<String>,
        }
        #[resolver]
        #[inject(names, prefix)]
        impl BatchNodeResolver<Human> for HumanNode {
            async fn batch_resolve(&self, contexts: Vec<NodeContext<Human>>) -> Result<NodeResults<Human>> {
                let human = |ctx: &NodeContext<Human>| {
                    let name = format!("{}{}", self.prefix, self.names.name(ctx.id().internal_id()));
                    Human::builder(ctx).id(ctx.id().clone()).name(name).build()
                };
                Ok(contexts.into_iter().map(|ctx| (ctx.clone(), human(&ctx))).collect())
            }
        }

        struct FilmNode;
        #[resolver]
        impl NodeResolver<Film> for FilmNode {
            async fn resolve(&self, ctx: NodeContext<Film>) -> Result<Film> {
                Film::builder(&ctx).id(ctx.id().clone()).title("A New Hope").build()
            }
        }

        struct Rating;
        #[resolver]
        impl BatchFieldResolver<film::Rating> for Rating {
            async fn batch_resolve(
                &self,
                contexts: Vec<FieldContext<film::Rating>>,
            ) -> Result<Vec<Result<Option<f64>>>> {
                Ok(contexts.iter().map(|_| Ok(Some(4.5))).collect())
            }
        }
    }
}
/// Has fragments in constants, here and in a module below.
mod summaries {
    use super::*;

    pub fn module() -> Result<TenantModule> {
        tenant_module!("summaries")
    }

    #[fragment]
    pub const BASICS: &str = "fragment Basics on Film { title ...Kind }";

    mod kinds {
        use super::*;

        #[fragment]
        const KIND: &str = "fragment Kind on Film { type }";
    }

    struct FilmById;
    #[resolver]
    impl FieldResolver<query::Film> for FilmById {
        async fn resolve(&self, ctx: FieldContext<query::Film>) -> Result<Option<Film>> {
            Film::builder(&ctx).id(ctx.arguments().id()?).title("A").type_("film").build().map(Some)
        }
    }

    struct Summary;
    #[resolver]
    impl FieldResolver<film::Summary> for Summary {
        fn requires(&self) -> Requirements<NoArguments> {
            Requirements::object("fragment _ on Film { ...Basics }")
        }
        async fn resolve(&self, ctx: FieldContext<film::Summary>) -> Result<Option<String>> {
            let film = ctx.object_value().await?;
            Ok(Some(format!("{} {}", film.title_or_throw()?, film.type_or_throw()?.unwrap_or_default())))
        }
    }
}
/// Uses a fragment of `summaries`, which it does not have.
mod strangers {
    use super::*;

    pub fn module() -> Result<TenantModule> {
        tenant_module!("strangers")
    }

    struct Summary;
    #[resolver]
    impl FieldResolver<film::Summary> for Summary {
        fn requires(&self) -> Requirements<NoArguments> {
            Requirements::object("fragment _ on Film { ...Basics }")
        }
        async fn resolve(&self, _: FieldContext<film::Summary>) -> Result<Option<String>> {
            Ok(None)
        }
    }
}
/// Makes its services itself, some of them out of others.
mod provided {
    use super::*;

    pub fn module(services: Services) -> Result<TenantModule> {
        tenant_module!("provided", services)
    }

    /// How often the greeting was made. The test gives it.
    #[derive(Default)]
    pub struct Made(pub AtomicUsize);

    #[provide]
    #[derive(Default)]
    struct Offset(i32);

    #[provide]
    fn names() -> Result<Arc<dyn Names>> {
        Ok(Arc::new(Upper))
    }

    struct Greeting(String);
    #[provide]
    fn greeting(names: Arc<dyn Names>, made: Arc<Made>) -> Greeting {
        made.0.fetch_add(1, Ordering::Relaxed);
        Greeting(names.name("hello"))
    }

    struct FilmById;
    #[resolver]
    impl FieldResolver<query::Film> for FilmById {
        async fn resolve(&self, ctx: FieldContext<query::Film>) -> Result<Option<Film>> {
            Film::builder(&ctx).id(ctx.arguments().id()?).build().map(Some)
        }
    }

    struct Summary {
        greeting: Arc<Greeting>,
    }
    #[resolver]
    #[inject(greeting)]
    impl FieldResolver<film::Summary> for Summary {
        async fn resolve(&self, _: FieldContext<film::Summary>) -> Result<Option<String>> {
            Ok(Some(self.greeting.0.clone()))
        }
    }

    struct FilmCount {
        greeting: Arc<Greeting>,
        offset: Arc<Offset>,
    }
    #[resolver]
    #[inject(greeting, offset)]
    impl FieldResolver<statistics::FilmCount> for FilmCount {
        async fn resolve(&self, _: FieldContext<statistics::FilmCount>) -> Result<i32> {
            Ok(self.offset.0 + self.greeting.0.len() as i32)
        }
    }
}
/// Modules whose services cannot be made. Each has one resolver, which needs `Count`.
mod unprovided {
    use super::*;

    pub struct Count(i32);
    macro_rules! film_count {
        () => {
            struct FilmCount {
                count: Arc<Count>,
            }
            #[resolver]
            #[inject(count)]
            impl FieldResolver<statistics::FilmCount> for FilmCount {
                async fn resolve(&self, _: FieldContext<statistics::FilmCount>) -> Result<i32> {
                    Ok(self.count.0)
                }
            }
        };
    }

    pub mod twice {
        use super::*;

        pub fn module() -> Result<TenantModule> {
            tenant_module!("twice")
        }
        #[provide]
        fn one() -> Count {
            Count(1)
        }
        #[provide]
        fn two() -> Arc<Count> {
            Arc::new(Count(2))
        }
        film_count!();
    }
    pub mod circle {
        use super::*;

        pub fn module() -> Result<TenantModule> {
            tenant_module!("circle")
        }
        #[provide]
        fn count(seed: Arc<u8>) -> Count {
            Count((*seed).into())
        }
        #[provide]
        fn seed(count: Arc<Count>) -> u8 {
            count.0 as u8
        }
        film_count!();
    }
    pub mod orphan {
        use super::*;

        pub fn module() -> Result<TenantModule> {
            tenant_module!("orphan")
        }
        #[provide]
        fn count(seed: Arc<u8>) -> Count {
            Count((*seed).into())
        }
        film_count!();
    }
}
/// Its path starts with the same letters, but it is not part of `team`.
mod team_two {
    use super::*;

    pub fn module() -> Result<TenantModule> {
        tenant_module!("team-two")
    }

    struct LatestFilm;
    #[resolver]
    impl FieldResolver<statistics::LatestFilm> for LatestFilm {
        async fn resolve(&self, ctx: FieldContext<statistics::LatestFilm>) -> Result<Option<Film>> {
            ctx.node_ref(&GlobalID::new("4")).map(Some)
        }
    }
}

#[tokio::test]
async fn each_module_has_the_resolvers_below_it() {
    let names: Arc<dyn Names> = Arc::new(Upper);
    let team = team::module(Services::default().with(names).with(Arc::new("Dr. ".to_owned()))).unwrap();
    let query = "{ heroes { name } statistics { latestFilm { title rating } } }";
    let film = json!({ "latestFilm": { "title": "A New Hope", "rating": 4.5 } });
    let heroes = json!([{ "name": "Dr. LUKE" }, { "name": "Dr. LEIA" }]);

    let response = execute([team.clone(), team_two::module().unwrap()], ExecutionInput::new(query)).await;
    let expected = json!({ "heroes": heroes, "statistics": film });
    assert_eq!(Response { data: expected, errors: vec![] }, response);

    let response = execute([team], ExecutionInput::new(query)).await;
    let expected = json!({ "heroes": heroes, "statistics": { "latestFilm": null } });
    assert_eq!(expected, response.data);
}

#[tokio::test]
async fn fragments_in_constants_belong_to_their_module() {
    let query = format!("{{ film(id: \"{}\") {{ summary }} }}", global_id("Film", "1"));
    let response = execute([summaries::module().unwrap()], ExecutionInput::new(&query)).await;
    assert_eq!(json!({ "film": { "summary": "A film" } }), response.into_data());
    // The attribute leaves the constant as it is.
    assert_eq!("fragment Basics on Film { title ...Kind }", summaries::BASICS);

    let error = builder_for(STARWARS, [strangers::module().unwrap()]).unwrap().build().await.err().unwrap();
    let error = causes(error);
    assert!(error.contains("Undefined fragment 'Basics'"), "{error}");
}

#[test]
fn missing_services_are_named() {
    let error = team::module(Services::default().with(Arc::new("Dr. ".to_owned()))).err().unwrap();
    let expected = "Resolver HumanNode needs a dyn cortenql_tenant_runtime::tests::registration_test::Names, which \
                    is not in the services and which the module does not provide";
    assert_eq!(expected, (*error).to_string());
}

#[tokio::test]
async fn a_module_makes_what_it_provides_once() {
    let query = format!("{{ film(id: \"{}\") {{ summary }} statistics {{ filmCount }} }}", global_id("Film", "1"));
    let made = Arc::new(provided::Made::default());
    let module = provided::module(Services::default().with(made.clone())).unwrap();
    let response = execute([module], ExecutionInput::new(&query)).await;
    let expected = json!({ "film": { "summary": "HELLO" }, "statistics": { "filmCount": 5 } });
    assert_eq!(expected, response.into_data());
    // Two resolvers have the greeting.
    assert_eq!(1, made.0.load(Ordering::Relaxed));
}

#[tokio::test]
async fn a_given_service_is_used_in_place_of_a_provided_one() {
    struct Reversed;
    impl Names for Reversed {
        fn name(&self, id: &str) -> String {
            id.chars().rev().collect()
        }
    }
    let names: Arc<dyn Names> = Arc::new(Reversed);
    let services = Services::default().with(Arc::new(provided::Made::default())).with(names);
    let query = format!("{{ film(id: \"{}\") {{ summary }} }}", global_id("Film", "1"));
    let response = execute([provided::module(services).unwrap()], ExecutionInput::new(&query)).await;
    assert_eq!(json!({ "film": { "summary": "olleh" } }), response.into_data());
}

#[test]
fn services_that_cannot_be_made_are_named() {
    let count = "cortenql_tenant_runtime::tests::registration_test::unprovided::Count";
    let message = |module: Result<TenantModule>| (*module.err().unwrap()).to_string();
    let twice = format!("Resolver FilmCount needs a {count}, which the module provides more than once");
    assert_eq!(twice, message(unprovided::twice::module()));
    let circle = format!("Provided services need each other in a circle: {count} needs u8 needs {count}");
    assert_eq!(circle, message(unprovided::circle::module()));
    let orphan = "The provider count needs a u8, which is not in the services and which the module does not provide";
    assert_eq!(orphan, message(unprovided::orphan::module()));
}

#[test]
fn services_of_the_same_type_replace_each_other() {
    let services = Services::default().with(Arc::new(1)).with(Arc::new(2));
    assert_eq!((Some(2), None), (services.get::<i32>().as_deref().copied(), services.get::<str>().as_deref()));
}

#[test]
fn a_module_is_matched_as_a_whole_path() {
    use crate::registration::is_inside;
    assert!(is_inside("app::films", "app::films"));
    assert!(is_inside("app::films", "app::films::resolvers::nodes"));
    assert!(!is_inside("app::films", "app::films_extra"));
    assert!(!is_inside("app::films", "app::film"));
    assert!(!is_inside("app::films", "other::app::films"));
    assert!(!is_inside("app::films", "app"));
}
