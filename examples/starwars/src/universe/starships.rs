//! Starships, with a connection that fetches only the page it needs.
use std::sync::Arc;

use viaduct::tenant_api::connection::{ConnectionBuilder, DEFAULT_PAGE_SIZE};
use viaduct::tenant_api::context::Context;
use viaduct::tenant_api::input::ConnectionArguments;
use viaduct::tenant_api::resolver::{FieldResolver, NodeResolver};
use viaduct::tenant_api::resolver_context::{FieldContext, NodeContext};
use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::resolver;

use crate::common::{invalid, now, page_size, strings, Catalog};
use crate::schema::{query, Starship, StarshipsConnection};

/// A starship as the database has it.
pub struct StarshipData {
    name: &'static str,
    model: &'static str,
    starship_class: &'static str,
    manufacturers: &'static [&'static str],
    cost_in_credits: f64,
    length: f64,
    crew: &'static str,
    passengers: &'static str,
    max_atmosphering_speed: i32,
    hyperdrive_rating: f64,
    mglt: i32,
    cargo_capacity: f64,
    consumables: &'static str,
    created: String,
}

/// The starships by ID.
pub fn data() -> Catalog<StarshipData> {
    [
        (
            "1",
            StarshipData {
                name: "Millennium Falcon",
                model: "YT-1300 light freighter",
                starship_class: "Light freighter",
                manufacturers: &["Corellian Engineering Corporation"],
                cost_in_credits: 100_000.0,
                length: 34.37,
                crew: "4",
                passengers: "6",
                max_atmosphering_speed: 1050,
                hyperdrive_rating: 0.5,
                mglt: 75,
                cargo_capacity: 100_000.0,
                consumables: "2 months",
                created: now(),
            },
        ),
        (
            "2",
            StarshipData {
                name: "X-wing",
                model: "T-65 X-wing",
                starship_class: "Starfighter",
                manufacturers: &["Incom Corporation"],
                cost_in_credits: 149_999.0,
                length: 12.5,
                crew: "1",
                passengers: "0",
                max_atmosphering_speed: 1050,
                hyperdrive_rating: 1.0,
                mglt: 100,
                cargo_capacity: 110.0,
                consumables: "1 week",
                created: now(),
            },
        ),
    ]
    .into()
}

/// The starship as the type of the schema.
fn to_graphql(ctx: &Context, id: &str, data: &StarshipData) -> Result<Starship> {
    Starship::builder(ctx)
        .id(ctx.global_id_for(id))
        .name(data.name)
        .model(data.model)
        .starship_class(data.starship_class)
        .manufacturers(strings(data.manufacturers))
        .cost_in_credits(data.cost_in_credits)
        .length(data.length)
        .crew(data.crew)
        .passengers(data.passengers)
        .max_atmosphering_speed(data.max_atmosphering_speed)
        .hyperdrive_rating(data.hyperdrive_rating)
        .mglt(data.mglt)
        .cargo_capacity(data.cargo_capacity)
        .consumables(data.consumables)
        .created(data.created.clone())
        .edited(data.created.clone())
        .build()
}

struct StarshipNode {
    starships: Arc<Catalog<StarshipData>>,
}
#[resolver(starships)]
impl NodeResolver<Starship> for StarshipNode {
    async fn resolve(&self, ctx: NodeContext<Starship>) -> Result<Starship> {
        let id = ctx.id().internal_id();
        let data = self.starships.get(id).ok_or_else(|| invalid(format!("Starship with ID {id} not found")))?;
        to_graphql(&ctx, id, data)
    }
}

struct AllStarships {
    starships: Arc<Catalog<StarshipData>>,
}
#[resolver(starships)]
impl FieldResolver<query::AllStarships> for AllStarships {
    async fn resolve(&self, ctx: FieldContext<query::AllStarships>) -> Result<Option<Vec<Option<Starship>>>> {
        let starships = self.starships.all().into_iter().take(page_size(ctx.arguments().limit()?)?);
        starships.map(|(id, data)| to_graphql(&ctx, id, data).map(Some)).collect::<Result<_>>().map(Some)
    }
}

/// Fetches one item more than needed, to know whether there is another page.
struct AllStarshipsConnection {
    starships: Arc<Catalog<StarshipData>>,
}
#[resolver(starships)]
impl FieldResolver<query::AllStarshipsConnection> for AllStarshipsConnection {
    async fn resolve(&self, ctx: FieldContext<query::AllStarshipsConnection>) -> Result<Option<StarshipsConnection>> {
        let page = ctx.arguments().to_offset_limit(DEFAULT_PAGE_SIZE)?;
        let (offset, limit) = (page.offset as usize, page.limit as usize);
        let starships: Vec<_> = self.starships.all().into_iter().skip(offset).take(limit + 1).collect();
        let has_next_page = starships.len() > limit;
        StarshipsConnection::builder(&ctx)
            .from_slice(ctx.arguments(), starships, has_next_page, |(id, data)| to_graphql(&ctx, id, data).map(Some))
            .build()
            .map(Some)
    }
}
