//! Finds characters.
use std::sync::Arc;

use viaduct::tenant_api::connection::{ConnectionBuilder, DEFAULT_PAGE_SIZE};
use viaduct::tenant_api::resolver::{BatchNodeResolver, FieldResolver, NodeResults};
use viaduct::tenant_api::resolver_context::{FieldContext, NodeContext};
use viaduct::tenant_api::variables::Variables;
use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::resolver;

use super::character_fields::summary;
use super::data::Characters;
use crate::common::{invalid, page_size};
use crate::schema::{query, Character, CharactersConnection, Query};

/// Gets all characters of a request at once.
struct CharacterNode {
    characters: Arc<Characters>,
}
#[resolver(characters)]
impl BatchNodeResolver<Character> for CharacterNode {
    async fn batch_resolve(&self, contexts: Vec<NodeContext<Character>>) -> Result<NodeResults<Character>> {
        let character = |ctx: &NodeContext<Character>| {
            let id = ctx.id().internal_id();
            let character = self.characters.get(id).ok_or_else(|| invalid(format!("Character not found: {id}")))?;
            character.to_graphql(ctx, id)
        };
        Ok(contexts.into_iter().map(|ctx| (ctx.clone(), character(&ctx))).collect())
    }
}

struct AllCharacters {
    characters: Arc<Characters>,
}
#[resolver(characters)]
impl FieldResolver<query::AllCharacters> for AllCharacters {
    async fn resolve(&self, ctx: FieldContext<query::AllCharacters>) -> Result<Option<Vec<Option<Character>>>> {
        let characters = self.characters.all().into_iter().take(page_size(ctx.arguments().limit()?)?);
        characters.map(|(id, character)| character.to_graphql(&ctx, &id).map(Some)).collect::<Result<_>>().map(Some)
    }
}

struct AllCharactersConnection {
    characters: Arc<Characters>,
}
#[resolver(characters)]
impl FieldResolver<query::AllCharactersConnection> for AllCharactersConnection {
    async fn resolve(
        &self,
        ctx: FieldContext<query::AllCharactersConnection>,
    ) -> Result<Option<CharactersConnection>> {
        CharactersConnection::builder(&ctx)
            .from_list(ctx.arguments(), self.characters.all(), DEFAULT_PAGE_SIZE, |(id, character)| {
                character.to_graphql(&ctx, &id).map(Some)
            })
            .build()
            .map(Some)
    }
}

/// The input has `@oneOf`, so exactly one of its fields is set.
struct SearchCharacter {
    characters: Arc<Characters>,
}
#[resolver(characters)]
impl FieldResolver<query::SearchCharacter> for SearchCharacter {
    async fn resolve(&self, ctx: FieldContext<query::SearchCharacter>) -> Result<Option<Character>> {
        let search = ctx.arguments().search()?;
        let found = if let Some(name) = search.by_name()? {
            let name = name.to_lowercase();
            self.characters.find(|character| character.name.to_lowercase().contains(&name))
        } else if let Some(id) = search.by_id()? {
            let id = id.internal_id();
            self.characters.get(id).map(|character| (id.to_owned(), character))
        } else {
            let birth_year = search.by_birth_year()?;
            self.characters.find(|character| character.birth_year == birth_year)
        };
        found.map(|(id, character)| character.to_graphql(&ctx, &id)).transpose()
    }
}

/// Runs another query within the same request.
struct CharacterSummaryByName;
#[resolver]
impl FieldResolver<query::CharacterSummaryByName> for CharacterSummaryByName {
    async fn resolve(&self, ctx: FieldContext<query::CharacterSummaryByName>) -> Result<Option<String>> {
        let query = "query ($name: String!) {
            searchCharacter(search: { byName: $name }) { ...CharacterIdentityFields }
        }";
        let variables = Variables::new().with("name", ctx.arguments().name()?);
        let result: Query = ctx.query(query, variables).await?;
        result.search_character_or_throw()?.map(|character| summary(&character)).transpose()
    }
}
