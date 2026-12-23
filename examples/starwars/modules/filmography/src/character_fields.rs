//! The fields of a character that have a resolver.
use cortenql::prelude::*;
use std::sync::Arc;

use super::data::{Cast, Characters};
use crate::schema::{character, Character, Planet, Species};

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

struct DisplayName;
#[resolver(object = "name")]
impl FieldResolver<character::DisplayName> for DisplayName {
    async fn resolve(&self, ctx: FieldContext<character::DisplayName>) -> Result<Option<String>> {
        ctx.object_value().await?.name_or_throw()
    }
}

struct DisplaySummary;
#[resolver(object = "fragment _ on Character { ...CharacterIdentityFields }")]
impl FieldResolver<character::DisplaySummary> for DisplaySummary {
    async fn resolve(&self, ctx: FieldContext<character::DisplaySummary>) -> Result<Option<String>> {
        summary(&ctx.object_value().await?).map(Some)
    }
}

struct AppearanceDescription;
#[resolver(object = "name eyeColor hairColor")]
impl FieldResolver<character::AppearanceDescription> for AppearanceDescription {
    async fn resolve(&self, ctx: FieldContext<character::AppearanceDescription>) -> Result<Option<String>> {
        let character = ctx.object_value().await?;
        let name = character.name_or_throw()?.unwrap_or("Someone".into());
        let eyes = character.eye_color_or_throw()?.unwrap_or("unknown eyes".into());
        let hair = character.hair_color_or_throw()?.unwrap_or("unknown hair".into());
        Ok(Some(format!("{name} has {eyes} eyes and {hair} hair")))
    }
}

struct IsAdult;
#[resolver(object = "birthYear")]
impl FieldResolver<character::IsAdult> for IsAdult {
    async fn resolve(&self, ctx: FieldContext<character::IsAdult>) -> Result<Option<bool>> {
        let Some(birth_year) = ctx.object_value().await?.birth_year_or_throw()? else { return Ok(Some(false)) };
        // The year ends with the era, such as `19BBY`.
        let age = birth_year.trim_end_matches(char::is_alphabetic).parse::<f64>().map_err(Throwable::from_error)?;
        Ok(Some(age > 21.0))
    }
}

struct FormattedDescription;
#[resolver(object = "fragment _ on Character { ...CharacterIdentityFields ...CharacterAppearanceFields }")]
impl FieldResolver<character::FormattedDescription> for FormattedDescription {
    async fn resolve(&self, ctx: FieldContext<character::FormattedDescription>) -> Result<Option<String>> {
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
}

/// An argument decides which fields this resolver needs.
struct CharacterProfile;
#[resolver(
    object = "
        name
        birthYear @include(if: $includeDetails)
        height @include(if: $includeDetails)
        mass @include(if: $includeDetails)
    ",
    variables(includeDetails = argument("includeDetails")),
)]
impl FieldResolver<character::CharacterProfile> for CharacterProfile {
    async fn resolve(&self, ctx: FieldContext<character::CharacterProfile>) -> Result<Option<String>> {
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
}

struct CharacterStats;
#[resolver(object = "name birthYear height species { name }")]
impl FieldResolver<character::CharacterStats> for CharacterStats {
    async fn resolve(&self, ctx: FieldContext<character::CharacterStats>) -> Result<Option<String>> {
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
}

/// Refers to a planet by its ID. The other module resolves it.
struct Homeworld {
    characters: Arc<Characters>,
}
#[resolver(object = "id")]
#[inject(characters)]
impl BatchFieldResolver<character::Homeworld> for Homeworld {
    async fn batch_resolve(
        &self,
        contexts: Vec<FieldContext<character::Homeworld>>,
    ) -> Result<Vec<Result<Option<Planet>>>> {
        let mut planets = vec![];
        for ctx in contexts {
            let id = ctx.object_value().await?.id_or_throw()?;
            let planet = self.characters.get(id.internal_id()).and_then(|character| character.homeworld_id);
            planets.push(planet.map(|id| ctx.node_ref(&ctx.global_id_for(id))).transpose());
        }
        Ok(planets)
    }
}

struct SpeciesOfCharacter {
    characters: Arc<Characters>,
}
#[resolver(object = "id")]
#[inject(characters)]
impl BatchFieldResolver<character::Species> for SpeciesOfCharacter {
    async fn batch_resolve(
        &self,
        contexts: Vec<FieldContext<character::Species>>,
    ) -> Result<Vec<Result<Option<Species>>>> {
        let mut species = vec![];
        for ctx in contexts {
            let id = ctx.object_value().await?.id_or_throw()?;
            let species_id = self.characters.get(id.internal_id()).and_then(|character| character.species_id);
            species.push(species_id.map(|id| ctx.node_ref(&ctx.global_id_for(id))).transpose());
        }
        Ok(species)
    }
}

struct FilmCount {
    cast: Arc<Cast>,
}
#[resolver(object = "id")]
#[inject(cast)]
impl BatchFieldResolver<character::FilmCount> for FilmCount {
    async fn batch_resolve(
        &self,
        contexts: Vec<FieldContext<character::FilmCount>>,
    ) -> Result<Vec<Result<Option<i32>>>> {
        let mut counts = vec![];
        for ctx in contexts {
            let id = ctx.object_value().await?.id_or_throw()?;
            counts.push(Ok(Some(self.cast.film_count(id.internal_id()))));
        }
        Ok(counts)
    }
}

/// Also needs a field of the planet, which comes from the other module.
struct RichSummary {
    cast: Arc<Cast>,
}
#[resolver(object = "fragment _ on Character { id homeworld { name } ...CharacterIdentityFields }")]
#[inject(cast)]
impl BatchFieldResolver<character::RichSummary> for RichSummary {
    async fn batch_resolve(
        &self,
        contexts: Vec<FieldContext<character::RichSummary>>,
    ) -> Result<Vec<Result<Option<String>>>> {
        let mut summaries = vec![];
        for ctx in contexts {
            let character = ctx.object_value().await?;
            let name = name(&character)?;
            let birth_year = character.birth_year_or_throw()?.unwrap_or("Unknown".into());
            let homeworld = character.homeworld()?.map(|planet| planet.name()).transpose()?.flatten();
            let homeworld = homeworld.unwrap_or("Unknown world".into());
            let films = self.cast.film_count(character.id_or_throw()?.internal_id());
            summaries.push(Ok(Some(format!("{name} ({birth_year}) from {homeworld}, appears in {films} films"))));
        }
        Ok(summaries)
    }
}
