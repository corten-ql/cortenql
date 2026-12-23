use super::starwars::*;
use super::*;
use crate::registration::Services;
use crate::{inject, resolver, tenant_module};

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

#[test]
fn missing_services_are_named() {
    let error = team::module(Services::default().with(Arc::new("Dr. ".to_owned()))).err().unwrap();
    let expected =
        "Resolver HumanNode needs a dyn cortenql_tenant_runtime::tests::registration_test::Names, which is not in \
                    the services";
    assert_eq!(expected, (*error).to_string());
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
