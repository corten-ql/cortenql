//! Films and their fields that have a resolver.
use cortenql::prelude::*;
use std::collections::BTreeSet;
use std::sync::Arc;

use super::data::{Cast, Characters, FilmsById};
use crate::schema::{
    film, film_production_details, query, Character, Film, FilmProductionDetails, FilmsConnection, Planet, Species,
};
use crate::{invalid, page_size, strings, FilmArchive};

/// Sets only the fields that are selected.
struct FilmNode {
    films: Arc<FilmsById>,
}
#[resolver]
#[inject(films)]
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
    films: Arc<FilmsById>,
}
#[resolver]
#[inject(films)]
impl FieldResolver<query::AllFilms> for AllFilms {
    async fn resolve(&self, ctx: FieldContext<query::AllFilms>) -> Result<Option<Vec<Option<Film>>>> {
        let films = self.films.iter().take(page_size(ctx.arguments().limit()?)?);
        films.map(|(id, _)| ctx.node_ref(&ctx.global_id_for(*id)).map(Some)).collect::<Result<_>>().map(Some)
    }
}

struct AllFilmsConnection {
    films: Arc<FilmsById>,
}
#[resolver]
#[inject(films)]
impl FieldResolver<query::AllFilmsConnection> for AllFilmsConnection {
    async fn resolve(&self, ctx: FieldContext<query::AllFilmsConnection>) -> Result<Option<FilmsConnection>> {
        let films: Vec<_> = self.films.iter().collect();
        FilmsConnection::builder(&ctx)
            .total_count(films.len() as i32)
            .from_list(ctx.arguments(), films, DEFAULT_PAGE_SIZE, |(id, _)| {
                ctx.node_ref(&ctx.global_id_for(*id)).map(Some)
            })
            .build()
            .map(Some)
    }
}

struct DisplayTitle;
#[resolver(object = "title")]
impl FieldResolver<film::DisplayTitle> for DisplayTitle {
    async fn resolve(&self, ctx: FieldContext<film::DisplayTitle>) -> Result<Option<String>> {
        ctx.object_value().await?.title_or_throw()
    }
}

struct Summary;
#[resolver(object = "title episodeID director")]
impl FieldResolver<film::Summary> for Summary {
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
#[resolver(object = "title director producers releaseDate")]
impl FieldResolver<film::ProductionDetails> for ProductionDetails {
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
    client: Arc<FilmArchive>,
}
#[resolver(object = "id")]
#[inject(client)]
impl FieldResolver<film::DataSource> for DataSource {
    async fn resolve(&self, ctx: FieldContext<film::DataSource>) -> Result<Option<String>> {
        let id = ctx.object_value().await?.id_or_throw()?;
        Ok(Some(self.client.fetch_data(id.internal_id())))
    }
}

/// What `castData` has, a field that clients do not see.
pub struct FilmCastData {
    /// The IDs of the characters of the film.
    character_ids: Vec<String>,
}

struct CastData {
    cast: Arc<Cast>,
}
#[resolver(object = "id")]
#[inject(cast)]
impl FieldResolver<film::CastData> for CastData {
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
#[resolver(object = "title castData")]
impl FieldResolver<film::CharacterCountSummary> for CharacterCountSummary {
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
#[resolver(object = "castData")]
#[inject(characters)]
impl FieldResolver<film::Characters> for CharactersOfFilm {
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
#[resolver(object = "id")]
#[inject(characters, cast)]
impl BatchFieldResolver<film::MainCharacters> for MainCharacters {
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
#[resolver(object = "id")]
#[inject(characters, cast)]
impl FieldResolver<film::Planets> for PlanetsOfFilm {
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
#[resolver(object = "id")]
#[inject(characters, cast)]
impl FieldResolver<film::Species> for SpeciesOfFilm {
    async fn resolve(&self, ctx: FieldContext<film::Species>) -> Result<Option<Vec<Option<Species>>>> {
        let film = ctx.object_value().await?.id_or_throw()?;
        let cast = self.cast.characters_of(film.internal_id());
        let ids: BTreeSet<_> = cast.iter().filter_map(|id| self.characters.get(id)?.species_id).collect();
        let ids = ids.into_iter().take(page_size(ctx.arguments().limit()?)?);
        ids.map(|id| ctx.node_ref(&ctx.global_id_for(id)).map(Some)).collect::<Result<_>>().map(Some)
    }
}
