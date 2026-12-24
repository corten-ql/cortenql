//! The fields of a character that have a resolver.
use cortenql::prelude::*;

use super::data::{Cast, Characters};
use crate::schema::{character, Character};

/// What identifies a character. The resolvers below and the queries in `characters.rs` and `mutations.rs` spread it
/// by its GraphQL name.
#[fragment]
const CHARACTER_IDENTITY_FIELDS: &str = "fragment CharacterIdentityFields on Character { name birthYear }";

/// How a character looks.
#[fragment]
const CHARACTER_APPEARANCE_FIELDS: &str = "fragment CharacterAppearanceFields on Character { eyeColor hairColor }";

/// Needs the fields of the fragment `CharacterIdentityFields`.
pub fn summary(character: &Character) -> Result<String> {
    let birth_year = character.birth_year_or_throw()?.unwrap_or("Unknown birth year".into());
    Ok(format!("{} ({birth_year})", name(character)?))
}
/// The name of the character, which must be among the fields that were required.
fn name(character: &Character) -> Result<String> {
    Ok(character.name_or_throw()?.unwrap_or("Unknown".into()))
}

#[resolver(object = "name")]
async fn display_name(ctx: FieldContext<character::DisplayName>) -> FieldResult<character::DisplayName> {
    ctx.object_value().await?.name_or_throw()
}

#[resolver(object = "fragment _ on Character { ...CharacterIdentityFields }")]
async fn display_summary(ctx: FieldContext<character::DisplaySummary>) -> FieldResult<character::DisplaySummary> {
    summary(&ctx.object_value().await?).map(Some)
}

#[resolver(object = "name eyeColor hairColor")]
async fn appearance_description(
    ctx: FieldContext<character::AppearanceDescription>,
) -> FieldResult<character::AppearanceDescription> {
    let character = ctx.object_value().await?;
    let name = character.name_or_throw()?.unwrap_or("Someone".into());
    let eyes = character.eye_color_or_throw()?.unwrap_or("unknown eyes".into());
    let hair = character.hair_color_or_throw()?.unwrap_or("unknown hair".into());
    Ok(Some(format!("{name} has {eyes} eyes and {hair} hair")))
}

#[resolver(object = "birthYear")]
async fn is_adult(ctx: FieldContext<character::IsAdult>) -> FieldResult<character::IsAdult> {
    let birth_year = ctx.object_value().await?.birth_year_or_throw()?;
    // The year ends with the era, such as `19BBY`. It can be any text, so there may be no number.
    let age = |year: String| year.trim_end_matches(char::is_alphabetic).trim_end().parse::<f64>().ok();
    Ok(birth_year.and_then(age).map(|age| age > 21.0))
}

#[resolver(object = "fragment _ on Character { ...CharacterIdentityFields ...CharacterAppearanceFields }")]
async fn formatted_description(
    ctx: FieldContext<character::FormattedDescription>,
) -> FieldResult<character::FormattedDescription> {
    let character = ctx.object_value().await?;
    let name = name(&character)?;
    let born = character.birth_year_or_throw()?.map(|year| format!(" (born {year})"));
    let eyes = character.eye_color_or_throw()?.map(|color| format!("{color} eyes"));
    let hair = character.hair_color_or_throw()?.map(|color| format!("{color} hair"));
    let looks: Vec<_> = eyes.into_iter().chain(hair).collect();
    let looks = if looks.is_empty() { String::new() } else { format!(" - {}", looks.join(", ")) };
    Ok(Some(match ctx.arguments().format()?.as_deref() {
        Some("detailed") => format!("{name}{}{looks}", born.unwrap_or_default()),
        Some("year-only") => format!("{name}{}", born.unwrap_or(" (birth year unknown)".into())),
        Some("appearance-only") => format!("{name}{looks}"),
        _ => name,
    }))
}

/// An argument decides which fields this resolver needs.
#[resolver(
    object = "
        name
        birthYear @include(if: $includeDetails)
        height @include(if: $includeDetails)
        mass @include(if: $includeDetails)
    ",
    variables(includeDetails = argument("includeDetails")),
)]
async fn character_profile(ctx: FieldContext<character::CharacterProfile>) -> FieldResult<character::CharacterProfile> {
    let character = ctx.object_value().await?;
    let mut profile = format!("Character Profile: {}", name(&character)?);
    if !ctx.arguments().include_details()? {
        return Ok(Some(profile + " (basic info only)"));
    }
    if let Some(birth_year) = character.birth_year_or_throw()? {
        profile += &format!(", Born: {birth_year}");
    }
    if let Some(height) = character.height_or_throw()? {
        profile += &format!(", Height: {height}cm");
    }
    if let Some(mass) = character.mass_or_throw()? {
        profile += &format!(", Mass: {mass:?}kg");
    }
    Ok(Some(profile))
}

#[resolver(object = "name birthYear height species { name }")]
async fn character_stats(ctx: FieldContext<character::CharacterStats>) -> FieldResult<character::CharacterStats> {
    let character = ctx.object_value().await?;
    let age = |age: Option<i32>| age.map_or("null".into(), |age| age.to_string());
    let (min, max) = (age(ctx.arguments().min_age()?), age(ctx.arguments().max_age()?));
    let mut stats = format!("Stats for {} (Age range: {min}-{max})", name(&character)?);
    if let Some(birth_year) = character.birth_year_or_throw()? {
        stats += &format!(", Born: {birth_year}");
    }
    if let Some(height) = character.height_or_throw()? {
        stats += &format!(", Height: {height}cm");
    }
    // Without species, there are still stats.
    let species = character.species()?.map(|species| species.name()).transpose()?.flatten();
    if let Some(species) = species {
        stats += &format!(", Species: {species}");
    }
    Ok(Some(stats))
}

/// Refers to a planet by its ID. The other module resolves it.
#[resolver(object = "id")]
async fn homeworld(
    contexts: BatchFieldContext<character::Homeworld>,
    characters: &Characters,
) -> BatchFieldResult<character::Homeworld> {
    contexts.resolve_with(contexts.object_values().await?, |ctx, character| {
        let id = character.id_or_throw()?;
        let planet = characters.get(id.internal_id()).and_then(|character| character.homeworld_id);
        planet.map(|id| ctx.node_ref(&ctx.global_id_for(id))).transpose()
    })
}

#[resolver(object = "id")]
async fn species_of_character(
    contexts: BatchFieldContext<character::Species>,
    characters: &Characters,
) -> BatchFieldResult<character::Species> {
    contexts.resolve_with(contexts.object_values().await?, |ctx, character| {
        let id = character.id_or_throw()?;
        let species = characters.get(id.internal_id()).and_then(|character| character.species_id);
        species.map(|id| ctx.node_ref(&ctx.global_id_for(id))).transpose()
    })
}

#[resolver(object = "id")]
async fn film_count(
    contexts: BatchFieldContext<character::FilmCount>,
    cast: &Cast,
) -> BatchFieldResult<character::FilmCount> {
    contexts.resolve_with(contexts.object_values().await?, |_, character| {
        Ok(Some(cast.film_count(character.id_or_throw()?.internal_id())))
    })
}

/// Also needs a field of the planet, which comes from the other module.
#[resolver(object = "fragment _ on Character { id homeworld { name } ...CharacterIdentityFields }")]
async fn rich_summary(
    contexts: BatchFieldContext<character::RichSummary>,
    cast: &Cast,
) -> BatchFieldResult<character::RichSummary> {
    contexts.resolve_with(contexts.object_values().await?, |_, character| {
        let name = name(&character)?;
        let birth_year = character.birth_year_or_throw()?.unwrap_or("Unknown".into());
        let homeworld = character.homeworld()?.map(|planet| planet.name()).transpose()?.flatten();
        let homeworld = homeworld.unwrap_or("Unknown world".into());
        let films = cast.film_count(character.id_or_throw()?.internal_id());
        Ok(Some(format!("{name} ({birth_year}) from {homeworld}, appears in {films} films")))
    })
}
