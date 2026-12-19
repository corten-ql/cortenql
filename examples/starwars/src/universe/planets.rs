//! Planets and their fields that have a resolver.
use std::sync::Arc;

use viaduct::tenant_api::connection::{ConnectionBuilder, DEFAULT_PAGE_SIZE};
use viaduct::tenant_api::context::Context;
use viaduct::tenant_api::input::NoArguments;
use viaduct::tenant_api::resolver::{BatchNodeResolver, FieldResolver, NodeResults, Requirements};
use viaduct::tenant_api::resolver_context::{FieldContext, NodeContext};
use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::resolver;

use crate::common::{invalid, now, page_size, strings, Catalog, ExternalDataClient};
use crate::schema::{
    planet, query, Character, Film, Planet, PlanetFilmsArguments, PlanetResidentsArguments, PlanetsConnection,
};

/// A planet as the database has it.
pub struct PlanetData {
    name: &'static str,
    diameter: i32,
    rotation_period: Option<i32>,
    orbital_period: Option<i32>,
    gravity: f64,
    population: Option<f64>,
    surface_water: Option<f64>,
    climates: &'static [&'static str],
    terrains: &'static [&'static str],
    /// IDs of characters.
    residents: &'static [&'static str],
    /// IDs of films.
    films: &'static [&'static str],
    created: String,
}

const ALL_FILMS: &[&str] = &["1", "2", "3"];

/// The planets by ID.
pub fn data() -> Catalog<PlanetData> {
    [
        (
            "1",
            PlanetData {
                name: "Tatooine",
                diameter: 10465,
                rotation_period: Some(23),
                orbital_period: Some(304),
                gravity: 1.0,
                population: Some(200_000.0),
                surface_water: Some(1.0),
                climates: &["arid"],
                terrains: &["desert"],
                residents: &["1", "4"],
                films: ALL_FILMS,
                created: now(),
            },
        ),
        (
            "2",
            PlanetData {
                name: "Alderaan",
                diameter: 12500,
                rotation_period: Some(24),
                orbital_period: Some(364),
                gravity: 1.0,
                population: Some(2_000_000_000.0),
                surface_water: Some(40.0),
                climates: &["temperate"],
                terrains: &["grasslands", "mountains"],
                residents: &["2"],
                films: ALL_FILMS,
                created: now(),
            },
        ),
        (
            "3",
            PlanetData {
                name: "Corellia",
                diameter: 11000,
                rotation_period: Some(25),
                orbital_period: Some(329),
                gravity: 1.0,
                population: Some(3_000_000_000.0),
                surface_water: Some(70.0),
                climates: &["temperate"],
                terrains: &["plains", "urban", "hills", "forests"],
                residents: &["3"],
                films: ALL_FILMS,
                created: now(),
            },
        ),
        (
            "4",
            PlanetData {
                name: "Stewjon",
                diameter: 0,
                rotation_period: None,
                orbital_period: None,
                gravity: 1.0,
                population: None,
                surface_water: None,
                climates: &["temperate"],
                terrains: &["grass"],
                residents: &["5"],
                films: ALL_FILMS,
                created: now(),
            },
        ),
        (
            "5",
            PlanetData {
                name: "Earth",
                diameter: 0,
                rotation_period: Some(24),
                orbital_period: Some(365),
                gravity: 9.8,
                population: Some(8_000_000_000.0),
                surface_water: Some(70.0),
                climates: &["temperate"],
                terrains: &["grass"],
                residents: &[],
                films: ALL_FILMS,
                created: now(),
            },
        ),
        (
            "6",
            PlanetData {
                name: "Kashyyyk",
                diameter: 12765,
                rotation_period: Some(26),
                orbital_period: Some(381),
                gravity: 1.0,
                population: Some(45_000_000.0),
                surface_water: Some(60.0),
                climates: &["tropical"],
                terrains: &["jungle", "forest", "lakes"],
                residents: &[],
                films: &[],
                created: now(),
            },
        ),
    ]
    .into()
}

/// The planet as the type of the schema, with the fields that have no resolver.
fn to_graphql(ctx: &Context, id: &str, data: &PlanetData) -> Result<Planet> {
    Planet::builder(ctx)
        .id(ctx.global_id_for(id))
        .name(data.name)
        .diameter(data.diameter)
        .rotation_period(data.rotation_period)
        .orbital_period(data.orbital_period)
        .gravity(data.gravity)
        .population(data.population)
        .surface_water(data.surface_water)
        .climates(strings(data.climates))
        .terrains(strings(data.terrains))
        .created(data.created.clone())
        .edited(data.created.clone())
        .build()
}

struct PlanetNode {
    planets: Arc<Catalog<PlanetData>>,
}
#[resolver(planets)]
impl BatchNodeResolver<Planet> for PlanetNode {
    async fn batch_resolve(&self, contexts: Vec<NodeContext<Planet>>) -> Result<NodeResults<Planet>> {
        let planet = |ctx: &NodeContext<Planet>| {
            let id = ctx.id().internal_id();
            let data = self.planets.get(id).ok_or_else(|| invalid(format!("Planet not found: {id}")))?;
            to_graphql(ctx, id, data)
        };
        Ok(contexts.into_iter().map(|ctx| (ctx.clone(), planet(&ctx))).collect())
    }
}

struct AllPlanets {
    planets: Arc<Catalog<PlanetData>>,
}
#[resolver(planets)]
impl FieldResolver<query::AllPlanets> for AllPlanets {
    async fn resolve(&self, ctx: FieldContext<query::AllPlanets>) -> Result<Option<Vec<Option<Planet>>>> {
        let planets = self.planets.all().into_iter().take(page_size(ctx.arguments().limit()?)?);
        planets.map(|(id, data)| to_graphql(&ctx, id, data).map(Some)).collect::<Result<_>>().map(Some)
    }
}

/// Pages backwards.
struct AllPlanetsConnection {
    planets: Arc<Catalog<PlanetData>>,
}
#[resolver(planets)]
impl FieldResolver<query::AllPlanetsConnection> for AllPlanetsConnection {
    async fn resolve(&self, ctx: FieldContext<query::AllPlanetsConnection>) -> Result<Option<PlanetsConnection>> {
        PlanetsConnection::builder(&ctx)
            .from_list(ctx.arguments(), self.planets.all(), DEFAULT_PAGE_SIZE, |(id, data)| {
                to_graphql(&ctx, id, data).map(Some)
            })
            .build()
            .map(Some)
    }
}

/// Refers to characters by their IDs. The other module resolves them.
struct Residents {
    planets: Arc<Catalog<PlanetData>>,
}
#[resolver(planets)]
impl FieldResolver<planet::Residents> for Residents {
    fn requires(&self) -> Requirements<PlanetResidentsArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<planet::Residents>) -> Result<Option<Vec<Character>>> {
        let id = ctx.object_value().await?.id_or_throw()?;
        let residents = self.planets.get(id.internal_id()).map_or(&[][..], |planet| planet.residents);
        let residents = residents.iter().take(page_size(ctx.arguments().limit()?)?);
        residents.map(|id| ctx.node_ref(&ctx.global_id_for(*id))).collect::<Result<_>>().map(Some)
    }
}

struct Films {
    planets: Arc<Catalog<PlanetData>>,
}
#[resolver(planets)]
impl FieldResolver<planet::Films> for Films {
    fn requires(&self) -> Requirements<PlanetFilmsArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<planet::Films>) -> Result<Option<Vec<Film>>> {
        let id = ctx.object_value().await?.id_or_throw()?;
        let films = self.planets.get(id.internal_id()).map_or(&[][..], |planet| planet.films);
        let films = films.iter().take(page_size(ctx.arguments().limit()?)?);
        films.map(|id| ctx.node_ref(&ctx.global_id_for(*id))).collect::<Result<_>>().map(Some)
    }
}

struct DataSource {
    client: Arc<dyn ExternalDataClient>,
}
#[resolver(client)]
impl FieldResolver<planet::DataSource> for DataSource {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<planet::DataSource>) -> Result<Option<String>> {
        let id = ctx.object_value().await?.id_or_throw()?;
        Ok(Some(self.client.fetch_data(id.internal_id())))
    }
}
