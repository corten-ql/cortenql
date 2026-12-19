//! Films and their fields that have a resolver.
use std::collections::BTreeSet;
use std::sync::Arc;

use viaduct::tenant_api::connection::{ConnectionBuilder, DEFAULT_PAGE_SIZE};
use viaduct::tenant_api::context::Context;
use viaduct::tenant_api::input::NoArguments;
use viaduct::tenant_api::resolver::{BatchFieldResolver, FieldResolver, NodeResolver, Requirements};
use viaduct::tenant_api::resolver_context::{FieldContext, NodeContext};
use viaduct::tenant_api::scalars::BackingData;
use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::resolver;

use super::data::{self, Cast, Characters};
use crate::common::{invalid, page_size, strings, Catalog, ExternalDataClient};
use crate::schema::{
    film, film_production_details, query, Character, Film, FilmCharactersArguments, FilmPlanetsArguments,
    FilmProductionDetails, FilmSpeciesArguments, FilmsConnection, Planet, Species,
};

/// Sets only the fields that are selected.
struct FilmNode {
    films: Arc<Catalog<data::Film>>,
}
#[resolver(films)]
impl NodeResolver<Film> for FilmNode {
    async fn resolve(&self, ctx: NodeContext<Film>) -> Result<Film> {
        let id = ctx.id().internal_id();
        let data = self.films.get(id).ok_or_else(|| invalid(format!("Film with ID {id} not found")))?;
        let selections = ctx.selections();
        let mut film = Film::builder(&ctx).id(ctx.id().clone());
        if selections.contains(film::Title)? {
            film = film.title(data.title);
        }
        if selections.contains(film::EpisodeID)? {
            film = film.episode_id(data.episode_id);
        }
        if selections.contains(film::OpeningCrawl)? {
            film = film.opening_crawl(data.opening_crawl);
        }
        if selections.contains(film::Director)? {
            film = film.director(data.director);
        }
        if selections.contains(film::Producers)? {
            film = film.producers(strings(data.producers));
        }
        if selections.contains(film::ReleaseDate)? {
            film = film.release_date(data.release_date);
        }
        if selections.contains(film::Created)? {
            film = film.created(data.created.clone());
        }
        if selections.contains(film::Edited)? {
            film = film.edited(data.created.clone());
        }
        film.build()
    }
}

struct AllFilms {
    films: Arc<Catalog<data::Film>>,
}
#[resolver(films)]
impl FieldResolver<query::AllFilms> for AllFilms {
    async fn resolve(&self, ctx: FieldContext<query::AllFilms>) -> Result<Option<Vec<Option<Film>>>> {
        let films = self.films.all().into_iter().take(page_size(ctx.arguments().limit()?)?);
        films.map(|(id, _)| ctx.node_ref(&ctx.global_id_for(id)).map(Some)).collect::<Result<_>>().map(Some)
    }
}

struct AllFilmsConnection {
    films: Arc<Catalog<data::Film>>,
}
#[resolver(films)]
impl FieldResolver<query::AllFilmsConnection> for AllFilmsConnection {
    async fn resolve(&self, ctx: FieldContext<query::AllFilmsConnection>) -> Result<Option<FilmsConnection>> {
        let films = self.films.all();
        FilmsConnection::builder(&ctx)
            .total_count(films.len() as i32)
            .from_list(ctx.arguments(), films, DEFAULT_PAGE_SIZE, |(id, _)| {
                ctx.node_ref(&ctx.global_id_for(id)).map(Some)
            })
            .build()
            .map(Some)
    }
}

struct DisplayTitle;
#[resolver]
impl FieldResolver<film::DisplayTitle> for DisplayTitle {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("title")
    }
    async fn resolve(&self, ctx: FieldContext<film::DisplayTitle>) -> Result<Option<String>> {
        ctx.object_value().await?.title_or_throw()
    }
}

struct Summary;
#[resolver]
impl FieldResolver<film::Summary> for Summary {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("title episodeID director")
    }
    async fn resolve(&self, ctx: FieldContext<film::Summary>) -> Result<Option<String>> {
        let film = ctx.object_value().await?;
        let episode = film.episode_id_or_throw()?.unwrap_or_default();
        let title = film.title_or_throw()?.unwrap_or_default();
        let director = film.director_or_throw()?.unwrap_or_default();
        Ok(Some(format!("Episode {episode}: {title} (Directed by {director})")))
    }
}

/// Also sets only the fields that are selected.
struct ProductionDetails;
#[resolver]
impl FieldResolver<film::ProductionDetails> for ProductionDetails {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("title director producers releaseDate")
    }
    async fn resolve(&self, ctx: FieldContext<film::ProductionDetails>) -> Result<Option<FilmProductionDetails>> {
        let film = ctx.object_value().await?;
        let selections = ctx.selections();
        let mut details = FilmProductionDetails::builder(&ctx);
        if selections.contains(film_production_details::Title)? {
            details = details.title(film.title_or_throw()?);
        }
        if selections.contains(film_production_details::Director)? {
            details = details.director(film.director_or_throw()?);
        }
        if selections.contains(film_production_details::Producers)? {
            details = details.producers(film.producers_or_throw()?);
        }
        if selections.contains(film_production_details::ReleaseDate)? {
            details = details.release_date(film.release_date_or_throw()?);
        }
        details.build().map(Some)
    }
}

struct DataSource {
    client: Arc<dyn ExternalDataClient>,
}
#[resolver(client)]
impl FieldResolver<film::DataSource> for DataSource {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<film::DataSource>) -> Result<Option<String>> {
        let id = ctx.object_value().await?.id_or_throw()?;
        Ok(Some(self.client.fetch_data(id.internal_id())))
    }
}

/// The value of `Film.castData`, which clients cannot see. Several resolvers need it, and it is
/// fetched once for them.
pub struct FilmCastData {
    /// The IDs of the characters of the film.
    pub character_ids: Vec<String>,
}
struct CastData {
    cast: Arc<Cast>,
}
#[resolver(cast)]
impl FieldResolver<film::CastData> for CastData {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<film::CastData>) -> Result<Option<BackingData<FilmCastData>>> {
        let id = ctx.object_value().await?.id_or_throw()?;
        let character_ids = self.cast.characters_of(id.internal_id());
        Ok(Some(BackingData::new(FilmCastData { character_ids })))
    }
}
/// The cast of a film whose `castData` was required.
fn character_ids(film: &Film) -> Result<Vec<String>> {
    Ok(film.cast_data_or_throw()?.map(|cast| cast.character_ids.clone()).unwrap_or_default())
}

struct CharacterCountSummary;
#[resolver]
impl FieldResolver<film::CharacterCountSummary> for CharacterCountSummary {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("title castData")
    }
    async fn resolve(&self, ctx: FieldContext<film::CharacterCountSummary>) -> Result<Option<String>> {
        let film = ctx.object_value().await?;
        let title = film.title_or_throw()?.unwrap_or_default();
        Ok(Some(format!("{title} features {} main characters", character_ids(&film)?.len())))
    }
}

/// The characters with these IDs. Fails if one does not exist.
fn characters(ctx: &Context, all: &Characters, ids: &[String]) -> Result<Option<Vec<Option<Character>>>> {
    let character = |id: &String| all.require(id)?.to_graphql(ctx, id).map(Some);
    ids.iter().map(character).collect::<Result<_>>().map(Some)
}

struct CharactersOfFilm {
    characters: Arc<Characters>,
}
#[resolver(characters)]
impl FieldResolver<film::Characters> for CharactersOfFilm {
    fn requires(&self) -> Requirements<FilmCharactersArguments> {
        Requirements::object("castData")
    }
    async fn resolve(&self, ctx: FieldContext<film::Characters>) -> Result<Option<Vec<Option<Character>>>> {
        let mut ids = character_ids(&ctx.object_value().await?)?;
        ids.truncate(page_size(ctx.arguments().limit()?)?);
        characters(&ctx, &self.characters, &ids)
    }
}

struct MainCharacters {
    characters: Arc<Characters>,
    cast: Arc<Cast>,
}
#[resolver(characters, cast)]
impl BatchFieldResolver<film::MainCharacters> for MainCharacters {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    async fn batch_resolve(
        &self,
        contexts: Vec<FieldContext<film::MainCharacters>>,
    ) -> Result<Vec<Result<Option<Vec<Option<Character>>>>>> {
        let mut films = vec![];
        for ctx in contexts {
            let id = ctx.object_value().await?.id_or_throw()?;
            films.push(characters(&ctx, &self.characters, &self.cast.characters_of(id.internal_id())));
        }
        Ok(films)
    }
}

/// The planets that the characters of the film come from.
struct PlanetsOfFilm {
    characters: Arc<Characters>,
    cast: Arc<Cast>,
}
#[resolver(characters, cast)]
impl FieldResolver<film::Planets> for PlanetsOfFilm {
    fn requires(&self) -> Requirements<FilmPlanetsArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<film::Planets>) -> Result<Option<Vec<Option<Planet>>>> {
        let film = ctx.object_value().await?.id_or_throw()?;
        let cast = self.cast.characters_of(film.internal_id());
        let ids: BTreeSet<_> = cast.iter().filter_map(|id| self.characters.get(id)?.homeworld_id).collect();
        let ids = ids.into_iter().take(page_size(ctx.arguments().limit()?)?);
        ids.map(|id| ctx.node_ref(&ctx.global_id_for(id)).map(Some)).collect::<Result<_>>().map(Some)
    }
}

struct SpeciesOfFilm {
    characters: Arc<Characters>,
    cast: Arc<Cast>,
}
#[resolver(characters, cast)]
impl FieldResolver<film::Species> for SpeciesOfFilm {
    fn requires(&self) -> Requirements<FilmSpeciesArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<film::Species>) -> Result<Option<Vec<Option<Species>>>> {
        let film = ctx.object_value().await?.id_or_throw()?;
        let cast = self.cast.characters_of(film.internal_id());
        let ids: BTreeSet<_> = cast.iter().filter_map(|id| self.characters.get(id)?.species_id).collect();
        let ids = ids.into_iter().take(page_size(ctx.arguments().limit()?)?);
        ids.map(|id| ctx.node_ref(&ctx.global_id_for(id)).map(Some)).collect::<Result<_>>().map(Some)
    }
}
