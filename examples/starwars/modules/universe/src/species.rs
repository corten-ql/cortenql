//! Species and their fields that have a resolver. Some fields are only in the scope `extras`.
use cortenql::prelude::*;
use std::collections::BTreeMap;

use crate::schema::{query, species, Species, SpeciesConnection, SpeciesEdge};
use crate::{invalid, now, page_size, strings};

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

/// The species by ID, in the order of the IDs.
pub type SpeciesById = BTreeMap<&'static str, SpeciesData>;

/// The data of all species.
#[provide]
pub fn data() -> SpeciesById {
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
fn species_from(ctx: &Context, id: &str, data: &SpeciesData) -> Result<Species> {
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

#[resolver]
async fn species_node(contexts: BatchNodeContext<Species>, species: &SpeciesById) -> BatchNodeResult<Species> {
    contexts.resolve_each(|ctx| {
        let id = ctx.id().internal_id();
        let data = species.get(id).ok_or_else(|| invalid(format!("Species not found: {id}")))?;
        species_from(ctx, id, data)
    })
}

#[resolver]
async fn all_species(ctx: FieldContext<query::AllSpecies>, species: &SpeciesById) -> FieldResult<query::AllSpecies> {
    let species = species.iter().take(page_size(ctx.arguments().limit()?)?);
    species.map(|(id, data)| species_from(&ctx, id, data).map(Some)).collect::<Result<_>>().map(Some)
}

/// Pages in both directions, and makes the edges itself.
#[resolver]
async fn all_species_connection(
    ctx: FieldContext<query::AllSpeciesConnection>,
    species: &SpeciesById,
) -> FieldResult<query::AllSpeciesConnection> {
    let (arguments, all) = (ctx.arguments(), species);
    // The position of the last items depends on how many there are.
    let page = if arguments.requires_total_count_for_offset_limit()? {
        arguments.to_offset_limit_with_total(all.len() as i32, DEFAULT_PAGE_SIZE)?
    } else {
        arguments.to_offset_limit(DEFAULT_PAGE_SIZE)?
    };
    let has_next_page = all.len() as i32 > page.offset.saturating_add(page.limit);
    let mut edges = vec![];
    for (position, (id, data)) in (0..).zip(all.iter()).skip(page.offset as usize).take(page.limit as usize) {
        let cursor = OffsetCursor::from_offset(position)?.0;
        edges.push(SpeciesEdge::builder(&ctx).node(species_from(&ctx, id, data)?).cursor(cursor).build()?);
    }
    SpeciesConnection::builder(&ctx).from_edges(edges, has_next_page, page.offset > 0).build().map(Some)
}

#[resolver(object = "id")]
async fn homeworld(ctx: FieldContext<species::Homeworld>, species: &SpeciesById) -> FieldResult<species::Homeworld> {
    let id = ctx.object_value().await?.id_or_throw()?;
    let species = species.get(id.internal_id());
    species.map(|species| ctx.node_ref(&ctx.global_id_for(species.homeworld_id))).transpose()
}

#[resolver(object = "id")]
async fn cultural_notes(
    ctx: FieldContext<species::CulturalNotes>,
    species: &SpeciesById,
) -> FieldResult<species::CulturalNotes> {
    let id = ctx.object_value().await?.id_or_throw()?;
    Ok(species.get(id.internal_id()).and_then(|it| it.extras.cultural_notes).map(str::to_owned))
}

#[resolver(object = "id")]
async fn rarity_level(
    ctx: FieldContext<species::RarityLevel>,
    species: &SpeciesById,
) -> FieldResult<species::RarityLevel> {
    let id = ctx.object_value().await?.id_or_throw()?;
    Ok(species.get(id.internal_id()).and_then(|it| it.extras.rarity_level).map(str::to_owned))
}

#[resolver(object = "id")]
async fn special_abilities(
    ctx: FieldContext<species::SpecialAbilities>,
    species: &SpeciesById,
) -> FieldResult<species::SpecialAbilities> {
    let id = ctx.object_value().await?.id_or_throw()?;
    let species = species.get(id.internal_id());
    Ok(species.map(|it| strings(it.extras.special_abilities).into_iter().map(Some).collect()))
}

#[resolver(object = "id")]
async fn technological_level(
    ctx: FieldContext<species::TechnologicalLevel>,
    species: &SpeciesById,
) -> FieldResult<species::TechnologicalLevel> {
    let id = ctx.object_value().await?.id_or_throw()?;
    Ok(species.get(id.internal_id()).and_then(|it| it.extras.technological_level).map(str::to_owned))
}
