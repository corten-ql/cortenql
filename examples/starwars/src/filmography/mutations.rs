//! Changes characters and films. Only admins can do that.
use std::sync::Arc;

use viaduct::tenant_api::resolver::FieldResolver;
use viaduct::tenant_api::resolver_context::FieldContext;
use viaduct::tenant_api::variables::Variables;
use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::resolver;

use super::character_fields::summary;
use super::data::{self, Cast, Characters};
use crate::common::{invalid, now, require_admin, Catalog};
use crate::schema::{mutation, AddCharacterToFilmPayload, Character, Mutation};

struct CreateCharacter {
    characters: Arc<Characters>,
}
#[resolver(characters)]
impl FieldResolver<mutation::CreateCharacter> for CreateCharacter {
    async fn resolve(&self, ctx: FieldContext<mutation::CreateCharacter>) -> Result<Option<Character>> {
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
        let id = self.characters.add(character.clone());
        character.to_graphql(&ctx, &id).map(Some)
    }
}

struct UpdateCharacterName {
    characters: Arc<Characters>,
}
#[resolver(characters)]
impl FieldResolver<mutation::UpdateCharacterName> for UpdateCharacterName {
    async fn resolve(&self, ctx: FieldContext<mutation::UpdateCharacterName>) -> Result<Option<Character>> {
        require_admin(&ctx)?;
        let id = ctx.arguments().id()?;
        let character = self.characters.rename(id.internal_id(), ctx.arguments().name()?)?;
        character.to_graphql(&ctx, id.internal_id()).map(Some)
    }
}

struct DeleteCharacter {
    characters: Arc<Characters>,
    cast: Arc<Cast>,
}
#[resolver(characters, cast)]
impl FieldResolver<mutation::DeleteCharacter> for DeleteCharacter {
    async fn resolve(&self, ctx: FieldContext<mutation::DeleteCharacter>) -> Result<Option<bool>> {
        require_admin(&ctx)?;
        let id = ctx.arguments().id()?;
        self.characters.remove(id.internal_id())?;
        self.cast.remove_character(id.internal_id());
        Ok(Some(true))
    }
}

/// Runs another mutation within the same request, which checks the permissions.
struct RenameCharacterSummary;
#[resolver]
impl FieldResolver<mutation::RenameCharacterSummary> for RenameCharacterSummary {
    async fn resolve(&self, ctx: FieldContext<mutation::RenameCharacterSummary>) -> Result<Option<String>> {
        let mutation = "mutation ($id: ID!, $name: String!) {
            updateCharacterName(id: $id, name: $name) { ...CharacterIdentityFields }
        }";
        let variables = Variables::new().with("id", ctx.arguments().id()?).with("name", ctx.arguments().name()?);
        let result: Mutation = ctx.mutation(mutation, variables).await?;
        result.update_character_name_or_throw()?.map(|character| summary(&character)).transpose()
    }
}

struct AddCharacterToFilm {
    characters: Arc<Characters>,
    cast: Arc<Cast>,
    films: Arc<Catalog<data::Film>>,
}
#[resolver(characters, cast, films)]
impl FieldResolver<mutation::AddCharacterToFilm> for AddCharacterToFilm {
    async fn resolve(
        &self,
        ctx: FieldContext<mutation::AddCharacterToFilm>,
    ) -> Result<Option<AddCharacterToFilmPayload>> {
        require_admin(&ctx)?;
        let input = ctx.arguments().input()?;
        let film_id = input.film_id()?;
        let character_id = input.character_id()?.ok_or_else(|| invalid("Character ID is required".into()))?;
        let (film, character) = (film_id.internal_id(), character_id.internal_id());
        self.films.get(film).ok_or_else(|| invalid(format!("Film with ID {film} not found")))?;
        let found = self.characters.require(character)?;
        self.cast.add(film, character)?;
        AddCharacterToFilmPayload::builder(&ctx)
            .film(ctx.node_ref(&film_id)?)
            .character(found.to_graphql(&ctx, character)?)
            .build()
            .map(Some)
    }
}
