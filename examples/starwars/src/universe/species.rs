//! Species and their fields that have a resolver. Some fields are only in the scope `extras`.
use std::sync::Arc;

use viaduct::tenant_api::connection::{ConnectionBuilder, OffsetCursor, DEFAULT_PAGE_SIZE};
use viaduct::tenant_api::context::Context;
use viaduct::tenant_api::input::{ConnectionArguments, NoArguments};
use viaduct::tenant_api::resolver::{BatchNodeResolver, FieldResolver, NodeResults, Requirements};
use viaduct::tenant_api::resolver_context::{FieldContext, NodeContext};
use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::resolver;

use crate::common::{invalid, now, page_size, strings, Catalog};
use crate::schema::{query, species, Planet, Species, SpeciesConnection, SpeciesEdge};

/// A species as the database has it.
pub struct SpeciesData {
    name: &'static str,
    average_height: f64,
    average_lifespan: i32,
    eye_colors: &'static [&'static str],
    hair_colors: &'static [&'static str],
    language: &'static str,
    homeworld_id: &'static str,
    extras: Extras,
    created: String,
}
/// For the fields that are only in the scope `extras`.
#[derive(Default)]
struct Extras {
    cultural_notes: Option<&'static str>,
    rarity_level: Option<&'static str>,
    special_abilities: &'static [&'static str],
    technological_level: Option<&'static str>,
}

/// The species by ID.
pub fn data() -> Catalog<SpeciesData> {
    [
        (
            "1",
            SpeciesData {
                name: "Human",
                average_height: 180.0,
                average_lifespan: 120,
                eye_colors: &["brown", "blue", "green", "hazel", "grey", "amber"],
                hair_colors: &["blonde", "brown", "black", "red"],
                language: "Galactic Basic",
                homeworld_id: "5",
                extras: Extras {
                    cultural_notes: Some("Diverse species with strong adaptability and technological advancement"),
                    rarity_level: Some("Common"),
                    special_abilities: &["Force sensitivity (rare)", "Adaptability", "Innovation"],
                    technological_level: Some("Advanced"),
                },
                created: now(),
            },
        ),
        (
            "2",
            SpeciesData {
                name: "Wookiee",
                average_height: 210.0,
                average_lifespan: 400,
                eye_colors: &["blue", "brown", "green"],
                hair_colors: &["brown", "black"],
                language: "Shyriiwook",
                homeworld_id: "5",
                extras: Extras::default(),
                created: now(),
            },
        ),
    ]
    .into()
}

/// The species as the type of the schema, with the fields that have no resolver.
fn to_graphql(ctx: &Context, id: &str, data: &SpeciesData) -> Result<Species> {
    Species::builder(ctx)
        .id(ctx.global_id_for(id))
        .name(data.name)
        .classification("mammal")
        .designation("sentient")
        .average_height(data.average_height)
        .average_lifespan(data.average_lifespan)
        .eye_colors(strings(data.eye_colors))
        .hair_colors(strings(data.hair_colors))
        .language(data.language)
        .created(data.created.clone())
        .edited(data.created.clone())
        .build()
}

struct SpeciesNode {
    species: Arc<Catalog<SpeciesData>>,
}
#[resolver(species)]
impl BatchNodeResolver<Species> for SpeciesNode {
    async fn batch_resolve(&self, contexts: Vec<NodeContext<Species>>) -> Result<NodeResults<Species>> {
        let species = |ctx: &NodeContext<Species>| {
            let id = ctx.id().internal_id();
            let data = self.species.get(id).ok_or_else(|| invalid(format!("Species not found: {id}")))?;
            to_graphql(ctx, id, data)
        };
        Ok(contexts.into_iter().map(|ctx| (ctx.clone(), species(&ctx))).collect())
    }
}

struct AllSpecies {
    species: Arc<Catalog<SpeciesData>>,
}
#[resolver(species)]
impl FieldResolver<query::AllSpecies> for AllSpecies {
    async fn resolve(&self, ctx: FieldContext<query::AllSpecies>) -> Result<Option<Vec<Option<Species>>>> {
        let species = self.species.all().into_iter().take(page_size(ctx.arguments().limit()?)?);
        species.map(|(id, data)| to_graphql(&ctx, id, data).map(Some)).collect::<Result<_>>().map(Some)
    }
}

/// Pages in both directions, and makes the edges itself.
struct AllSpeciesConnection {
    species: Arc<Catalog<SpeciesData>>,
}
#[resolver(species)]
impl FieldResolver<query::AllSpeciesConnection> for AllSpeciesConnection {
    async fn resolve(&self, ctx: FieldContext<query::AllSpeciesConnection>) -> Result<Option<SpeciesConnection>> {
        let (arguments, all) = (ctx.arguments(), self.species.all());
        // The position of the last items depends on how many there are.
        let page = if arguments.requires_total_count_for_offset_limit()? {
            arguments.to_offset_limit_with_total(all.len() as i32, DEFAULT_PAGE_SIZE)?
        } else {
            arguments.to_offset_limit(DEFAULT_PAGE_SIZE)?
        };
        let has_next_page = all.len() as i32 > page.offset + page.limit;
        let mut edges = vec![];
        for (position, (id, data)) in (0..).zip(all).skip(page.offset as usize).take(page.limit as usize) {
            let cursor = OffsetCursor::from_offset(position)?.0;
            edges.push(SpeciesEdge::builder(&ctx).node(to_graphql(&ctx, id, data)?).cursor(cursor).build()?);
        }
        SpeciesConnection::builder(&ctx).from_edges(edges, has_next_page, page.offset > 0).build().map(Some)
    }
}

struct Homeworld {
    species: Arc<Catalog<SpeciesData>>,
}
#[resolver(species)]
impl FieldResolver<species::Homeworld> for Homeworld {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<species::Homeworld>) -> Result<Option<Planet>> {
        let id = ctx.object_value().await?.id_or_throw()?;
        let species = self.species.get(id.internal_id());
        species.map(|species| ctx.node_ref(&ctx.global_id_for(species.homeworld_id))).transpose()
    }
}

struct CulturalNotes {
    species: Arc<Catalog<SpeciesData>>,
}
#[resolver(species)]
impl FieldResolver<species::CulturalNotes> for CulturalNotes {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<species::CulturalNotes>) -> Result<Option<String>> {
        let id = ctx.object_value().await?.id_or_throw()?;
        Ok(self.species.get(id.internal_id()).and_then(|it| it.extras.cultural_notes).map(str::to_owned))
    }
}

struct RarityLevel {
    species: Arc<Catalog<SpeciesData>>,
}
#[resolver(species)]
impl FieldResolver<species::RarityLevel> for RarityLevel {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<species::RarityLevel>) -> Result<Option<String>> {
        let id = ctx.object_value().await?.id_or_throw()?;
        Ok(self.species.get(id.internal_id()).and_then(|it| it.extras.rarity_level).map(str::to_owned))
    }
}

struct SpecialAbilities {
    species: Arc<Catalog<SpeciesData>>,
}
#[resolver(species)]
impl FieldResolver<species::SpecialAbilities> for SpecialAbilities {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<species::SpecialAbilities>) -> Result<Option<Vec<Option<String>>>> {
        let id = ctx.object_value().await?.id_or_throw()?;
        let species = self.species.get(id.internal_id());
        Ok(species.map(|it| strings(it.extras.special_abilities).into_iter().map(Some).collect()))
    }
}

struct TechnologicalLevel {
    species: Arc<Catalog<SpeciesData>>,
}
#[resolver(species)]
impl FieldResolver<species::TechnologicalLevel> for TechnologicalLevel {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<species::TechnologicalLevel>) -> Result<Option<String>> {
        let id = ctx.object_value().await?.id_or_throw()?;
        Ok(self.species.get(id.internal_id()).and_then(|it| it.extras.technological_level).map(str::to_owned))
    }
}
