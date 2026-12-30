use super::starwars::*;
use super::*;
use crate::runtime::registration::Services;
use crate::runtime::{fragment, provide, resolver, resolvers};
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

struct Prefix(&'static str);

/// Has all kinds of resolvers.
mod team {
    use super::*;

    pub fn module(services: Services) -> Result<Resolvers> {
        resolvers!("team", services)
    }

    #[resolver]
    async fn heroes(ctx: FieldContext<query::Heroes>) -> FieldResult<query::Heroes> {
        let hero = |id: &str| Ok(Some(ctx.node_ref::<Human>(&GlobalId::new(id))?.into()));
        ["luke", "leia"].into_iter().map(hero).collect()
    }

    mod nodes {
        use super::*;

        #[resolver]
        async fn human_node(
            contexts: BatchNodeContext<Human>,
            names: &dyn Names,
            prefix: &Prefix,
        ) -> BatchNodeResult<Human> {
            contexts.resolve_each(|ctx| {
                let name = format!("{}{}", prefix.0, names.name(ctx.id().internal_id()));
                Human::builder(ctx).id(ctx.id().clone()).name(name).build()
            })
        }

        #[resolver]
        async fn film_node(ctx: NodeContext<Film>) -> NodeResult<Film> {
            Film::builder(&ctx).id(ctx.id().clone()).title("A New Hope").build()
        }

        #[resolver]
        async fn rating(contexts: BatchFieldContext<film::Rating>) -> BatchFieldResult<film::Rating> {
            contexts.resolve_each(|_| Ok(Some(4.5)))
        }
    }
}
/// Has fragments in constants, here and in a module below.
mod summaries {
    use super::*;

    pub fn module() -> Result<Resolvers> {
        resolvers!("summaries")
    }

    #[fragment]
    pub const BASICS: &str = "fragment Basics on Film { title ...Kind }";

    mod kinds {
        use super::*;

        #[fragment]
        const KIND: &str = "fragment Kind on Film { type }";
    }

    #[resolver]
    async fn film_by_id(ctx: FieldContext<query::Film>) -> FieldResult<query::Film> {
        Film::builder(&ctx).id(ctx.arguments().id()?).title("A").type_("film").build().map(Some)
    }

    #[resolver(object = "...Basics")]
    async fn summary(ctx: FieldContext<film::Summary>) -> FieldResult<film::Summary> {
        let film = ctx.object_value().await?;
        Ok(Some(format!("{} {}", film.try_title()?, film.try_type()?.unwrap_or_default())))
    }
}
/// Uses a fragment of `summaries`, which it does not have.
mod strangers {
    use super::*;

    pub fn module() -> Result<Resolvers> {
        resolvers!("strangers")
    }

    #[resolver(object = "...Basics")]
    async fn summary(_: FieldContext<film::Summary>) -> FieldResult<film::Summary> {
        Ok(None)
    }
}
/// Makes its services itself, some of them out of others.
mod provided {
    use super::*;

    pub fn module(services: Services) -> Result<Resolvers> {
        resolvers!("provided", services)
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

    #[resolver]
    async fn film_by_id(ctx: FieldContext<query::Film>) -> FieldResult<query::Film> {
        Film::builder(&ctx).id(ctx.arguments().id()?).build().map(Some)
    }

    #[resolver]
    async fn summary(_: FieldContext<film::Summary>, greeting: &Greeting) -> FieldResult<film::Summary> {
        Ok(Some(greeting.0.clone()))
    }

    #[resolver]
    async fn film_count(
        _: FieldContext<statistics::FilmCount>,
        greeting: &Greeting,
        offset: &Offset,
    ) -> FieldResult<statistics::FilmCount> {
        Ok(offset.0 + greeting.0.len() as i32)
    }
}
/// Modules whose services cannot be made. Each has one resolver, which needs `Count`.
mod unprovided {
    use super::*;

    pub struct Count(pub i32);
    macro_rules! film_count {
        () => {
            #[resolver]
            async fn film_count(
                _: FieldContext<statistics::FilmCount>,
                count: &Count,
            ) -> FieldResult<statistics::FilmCount> {
                Ok(count.0)
            }
        };
    }

    pub mod twice {
        use super::*;

        pub fn module() -> Result<Resolvers> {
            module_with(Services::default())
        }
        pub fn module_with(services: Services) -> Result<Resolvers> {
            resolvers!("twice", services)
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

        pub fn module() -> Result<Resolvers> {
            resolvers!("circle")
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

        pub fn module() -> Result<Resolvers> {
            resolvers!("orphan")
        }
        #[provide]
        fn count(seed: Arc<u8>) -> Count {
            Count((*seed).into())
        }
        film_count!();
    }
    pub mod failing {
        use super::*;

        pub fn module() -> Result<Resolvers> {
            resolvers!("failing")
        }
        #[provide]
        fn count() -> Result<Count> {
            Err(failure("cannot count"))
        }
        film_count!();
    }
    /// The types come from a macro, where `Arc` and `&` are not visible at first.
    pub mod from_macro {
        use super::*;

        pub fn module() -> Result<Resolvers> {
            resolvers!("from-macro")
        }
        macro_rules! provided_count {
            ($output:ty, $context:ty, $service:ty) => {
                #[provide]
                fn count() -> $output {
                    Ok(Arc::new(Count(1)))
                }
                #[resolver]
                async fn film_count(_: $context, count: $service) -> FieldResult<statistics::FilmCount> {
                    Ok(count.0)
                }
            };
        }
        provided_count!(Result<Arc<Count>>, FieldContext<statistics::FilmCount>, &Count);
    }
}
/// Its path starts with the same letters, but it is not part of `team`.
mod team_two {
    use super::*;

    pub fn module() -> Result<Resolvers> {
        resolvers!("team-two")
    }

    #[resolver]
    async fn latest_film(ctx: FieldContext<statistics::LatestFilm>) -> FieldResult<statistics::LatestFilm> {
        ctx.node_ref(&GlobalId::new("4")).map(Some)
    }
}

#[tokio::test]
async fn each_module_has_the_resolvers_below_it() {
    let names: Arc<dyn Names> = Arc::new(Upper);
    let team = team::module(Services::default().with(names).with(Arc::new(Prefix("Dr. ")))).unwrap();
    let query = "{ heroes { name } statistics { latestFilm { title rating } } }";
    let film = json!({ "latestFilm": { "title": "A New Hope", "rating": 4.5 } });
    let heroes = json!([{ "name": "Dr. LUKE" }, { "name": "Dr. LEIA" }]);

    let response =
        execute([team.clone(), team_two::module().unwrap()], ExecutionInput::new(query, SchemaId::Base)).await;
    let expected = json!({ "heroes": heroes, "statistics": film });
    assert_eq!(Response { data: expected, errors: vec![] }, response);

    let response = execute([team], ExecutionInput::new(query, SchemaId::Base)).await;
    let expected = json!({ "heroes": heroes, "statistics": { "latestFilm": null } });
    assert_eq!(expected, response.data);
}

#[tokio::test]
async fn fragments_in_constants_belong_to_their_module() {
    let query = format!("{{ film(id: \"{}\") {{ summary }} }}", global_id("Film", "1"));
    let response = execute([summaries::module().unwrap()], ExecutionInput::new(&query, SchemaId::Base)).await;
    assert_eq!(json!({ "film": { "summary": "A film" } }), response.into_data());
    // The attribute leaves the constant as it is.
    assert_eq!("fragment Basics on Film { title ...Kind }", summaries::BASICS);

    let error = builder_for(STARWARS, [strangers::module().unwrap()]).unwrap().build().await.err().unwrap();
    let error = causes(error);
    assert!(error.contains("Undefined fragment 'Basics'"), "{error}");
}

#[test]
fn missing_services_are_named() {
    let error = team::module(Services::default().with(Arc::new(Prefix("Dr. ")))).err().unwrap();
    let path = "cortenql_module::runtime::tests::registration_test";
    let expected = format!(
        "Resolver human_node needs a dyn {path}::Names, which is not in the services and which the module does not \
         provide. The services are: {path}::Prefix"
    );
    assert_eq!(expected, error.to_string());
}

#[tokio::test]
async fn a_module_makes_what_it_provides_once() {
    let query = format!("{{ film(id: \"{}\") {{ summary }} statistics {{ filmCount }} }}", global_id("Film", "1"));
    let made = Arc::new(provided::Made::default());
    let module = provided::module(Services::default().with(made.clone())).unwrap();
    let response = execute([module], ExecutionInput::new(&query, SchemaId::Base)).await;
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
    let response = execute([provided::module(services).unwrap()], ExecutionInput::new(&query, SchemaId::Base)).await;
    assert_eq!(json!({ "film": { "summary": "olleh" } }), response.into_data());
}

/// A test could otherwise believe that its fake is used, and run with the real service.
#[test]
fn a_given_service_that_nothing_needs_is_refused() {
    struct Fake;
    let services = Services::default().with(Arc::new(provided::Made::default())).with(Arc::new(Fake));
    let error = provided::module(services).err().unwrap().to_string();
    assert!(error.contains("::Fake, which nothing in it needs. It needs: "), "{error}");
    assert!(error.contains("dyn cortenql_module::"), "{error}");
}

#[test]
fn services_that_cannot_be_made_are_named() {
    let count = "cortenql_module::runtime::tests::registration_test::unprovided::Count";
    let message = |module: Result<Resolvers>| module.err().unwrap().to_string();
    let twice = format!("Module 'twice' provides a {count} more than once");
    assert_eq!(twice, message(unprovided::twice::module()));
    // The same in a test that gives a fake.
    let fake = Services::default().with(Arc::new(unprovided::Count(3)));
    assert_eq!(twice, message(unprovided::twice::module_with(fake)));
    let circle = format!("Provided services need each other in a circle: {count} needs u8 needs {count}");
    assert_eq!(circle, message(unprovided::circle::module()));
    let orphan = "The provider count needs a u8, which is not in the services and which the module does not provide";
    assert_eq!(format!("{orphan}. It provides: {count}"), message(unprovided::orphan::module()));
    let failing = "The provider count failed: cannot count";
    assert_eq!(failing, message(unprovided::failing::module()));
    assert!(unprovided::from_macro::module().is_ok());
}

#[test]
fn services_of_the_same_type_replace_each_other() {
    let services = Services::default().with(Arc::new(1)).with(Arc::new(2));
    assert_eq!((Some(2), None), (services.get::<i32>().as_deref().copied(), services.get::<str>().as_deref()));
}

#[test]
fn a_module_is_matched_as_a_whole_path() {
    use crate::runtime::registration::CodeLocation;
    let library = |path| CodeLocation { path, binary: None, is_test: false };
    let films = library("app::films");
    assert!(films.is_inside(&films));
    assert!(library("app::films::resolvers::nodes").is_inside(&films));
    for path in ["app::films_extra", "app::film", "other::app::films", "app"] {
        assert!(!library(path).is_inside(&films), "{path}");
    }
    // Other crates with the same path: `src/main.rs`, and the tests.
    assert!(!CodeLocation { binary: Some("app"), ..films }.is_inside(&films));
    assert!(!CodeLocation { is_test: true, ..films }.is_inside(&films));
}
