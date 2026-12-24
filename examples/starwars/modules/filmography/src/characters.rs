//! Finds characters.
use cortenql::prelude::*;

use super::character_fields::summary;
use super::data::Characters;
use crate::schema::{planet, query, Character, CharactersConnection, Query};
use crate::{invalid, page_size};

/// Gets all characters of a request at once.
#[resolver]
async fn character_node(contexts: BatchNodeContext<Character>, characters: &Characters) -> BatchNodeResult<Character> {
    contexts.resolve_each(|ctx| {
        let id = ctx.id().internal_id();
        let character = characters.get(id).ok_or_else(|| invalid(format!("Character not found: {id}")))?;
        character.to_character(ctx, id)
    })
}

#[resolver]
async fn all_characters(
    ctx: FieldContext<query::AllCharacters>,
    characters: &Characters,
) -> FieldResult<query::AllCharacters> {
    let characters = characters.all().into_iter().take(page_size(ctx.arguments().limit()?)?);
    characters.map(|(id, character)| character.to_character(&ctx, &id).map(Some)).collect::<Result<_>>().map(Some)
}

/// Adds a field to a type of the other module, since this one knows who lives where.
#[resolver(object = "id")]
async fn residents(ctx: FieldContext<planet::Residents>, characters: &Characters) -> FieldResult<planet::Residents> {
    let planet = ctx.object_value().await?.id_or_throw()?;
    let mut residents = characters.all();
    residents.retain(|(_, character)| character.homeworld_id.as_deref() == Some(planet.internal_id()));
    residents.truncate(page_size(ctx.arguments().limit()?)?);
    residents.into_iter().map(|(id, _)| ctx.node_ref(&ctx.global_id_for(id))).collect::<Result<_>>().map(Some)
}

#[resolver]
async fn all_characters_connection(
    ctx: FieldContext<query::AllCharactersConnection>,
    characters: &Characters,
) -> FieldResult<query::AllCharactersConnection> {
    CharactersConnection::builder(&ctx)
        .from_list(ctx.arguments(), characters.all(), DEFAULT_PAGE_SIZE, |(id, character)| {
            character.to_character(&ctx, &id).map(Some)
        })
        .build()
        .map(Some)
}

/// The input has `@oneOf`, so exactly one of its fields is set.
#[resolver]
async fn search_character(
    ctx: FieldContext<query::SearchCharacter>,
    characters: &Characters,
) -> FieldResult<query::SearchCharacter> {
    let search = ctx.arguments().search()?;
    let found = if let Some(name) = search.by_name()? {
        let name = name.to_lowercase();
        characters.find(|character| character.name.to_lowercase().contains(&name))
    } else if let Some(id) = search.by_id()? {
        let id = id.internal_id();
        characters.get(id).map(|character| (id.to_owned(), character))
    } else {
        let birth_year = search.by_birth_year()?;
        characters.find(|character| character.birth_year == birth_year)
    };
    found.map(|(id, character)| character.to_character(&ctx, &id)).transpose()
}

/// Runs another query within the same request.
#[resolver]
async fn character_summary_by_name(
    ctx: FieldContext<query::CharacterSummaryByName>,
) -> FieldResult<query::CharacterSummaryByName> {
    let query = "query ($name: String!) {
        searchCharacter(search: { byName: $name }) { ...CharacterIdentityFields }
    }";
    let variables = Variables::new().with("name", ctx.arguments().name()?);
    let result: Query = ctx.query(query, variables).await?;
    result.search_character_or_throw()?.map(|character| summary(&character)).transpose()
}
