//! Changes characters and films. Only admins can do that.
use cortenql::prelude::*;

use super::character_fields::summary;
use super::data::{self, Cast, Characters, FilmsById};
use super::security::require_admin;
use crate::schema::{mutation, AddCharacterToFilmPayload, Mutation};
use crate::{invalid, now};

#[resolver]
async fn create_character(
    ctx: FieldContext<mutation::CreateCharacter>,
    characters: &Characters,
) -> FieldResult<mutation::CreateCharacter> {
    require_admin(&ctx)?;
    let input = ctx.arguments().input()?;
    let character = data::Character {
        name: input.name()?,
        birth_year: input.birth_year()?,
        eye_color: input.eye_color()?,
        gender: input.gender()?,
        hair_color: input.hair_color()?,
        height: input.height()?,
        mass: input.mass()?,
        homeworld_id: input.homeworld_id()?.map(|id| id.internal_id().to_owned()),
        species_id: input.species_id()?.map(|id| id.internal_id().to_owned()),
        created: now(),
    };
    let id = characters.add(character.clone());
    character.to_character(&ctx, &id).map(Some)
}

#[resolver]
async fn update_character_name(
    ctx: FieldContext<mutation::UpdateCharacterName>,
    characters: &Characters,
) -> FieldResult<mutation::UpdateCharacterName> {
    require_admin(&ctx)?;
    let id = ctx.arguments().id()?;
    let character = characters.rename(id.internal_id(), ctx.arguments().name()?)?;
    character.to_character(&ctx, id.internal_id()).map(Some)
}

#[resolver]
async fn delete_character(
    ctx: FieldContext<mutation::DeleteCharacter>,
    characters: &Characters,
    cast: &Cast,
) -> FieldResult<mutation::DeleteCharacter> {
    require_admin(&ctx)?;
    let id = ctx.arguments().id()?;
    characters.remove(id.internal_id())?;
    cast.remove_character(id.internal_id());
    Ok(Some(true))
}

/// Runs another mutation within the same request, which checks the permissions.
#[resolver]
async fn rename_character_summary(
    ctx: FieldContext<mutation::RenameCharacterSummary>,
) -> FieldResult<mutation::RenameCharacterSummary> {
    let mutation = "mutation ($id: ID!, $name: String!) {
        updateCharacterName(id: $id, name: $name) { ...CharacterIdentityFields }
    }";
    let variables = Variables::new().with("id", ctx.arguments().id()?).with("name", ctx.arguments().name()?);
    let result: Mutation = ctx.mutation(mutation, variables).await?;
    result.update_character_name_or_throw()?.map(|character| summary(&character)).transpose()
}

#[resolver]
async fn add_character_to_film(
    ctx: FieldContext<mutation::AddCharacterToFilm>,
    characters: &Characters,
    cast: &Cast,
    films: &FilmsById,
) -> FieldResult<mutation::AddCharacterToFilm> {
    require_admin(&ctx)?;
    let input = ctx.arguments().input()?;
    let film_id = input.film_id()?;
    let character_id = input.character_id()?.ok_or_else(|| invalid("Character ID is required".into()))?;
    let (film, character) = (film_id.internal_id(), character_id.internal_id());
    films.get(film).ok_or_else(|| invalid(format!("Film with ID {film} not found")))?;
    let found = characters.require(character)?;
    cast.add(film, character)?;
    AddCharacterToFilmPayload::builder(&ctx)
        .film(ctx.node_ref(&film_id)?)
        .character(found.to_character(&ctx, character)?)
        .build()
        .map(Some)
}
