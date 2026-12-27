//! Films and their fields that have a resolver.
use cortenql::prelude::*;
use std::collections::BTreeSet;

use super::data::{Cast, Characters, FilmsById};
use crate::schema::{film, film_production_details, query, Character, Film, FilmProductionDetails, FilmsConnection};
use crate::{invalid, page_size, strings, FilmArchive};

/// Sets only the fields that are selected.
#[resolver]
async fn film_node(ctx: NodeContext<Film>, films: &FilmsById) -> NodeResult<Film> {
    let id = ctx.id().internal_id();
    let data = films.get(id).ok_or_else(|| invalid(format!("Film with ID {id} not found")))?;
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

#[resolver]
async fn all_films(ctx: FieldContext<query::AllFilms>, films: &FilmsById) -> FieldResult<query::AllFilms> {
    let films = films.iter().take(page_size(ctx.arguments().limit()?)?);
    films.map(|(id, _)| ctx.node_ref(&ctx.global_id_for(*id)).map(Some)).collect::<Result<_>>().map(Some)
}

#[resolver]
async fn all_films_connection(
    ctx: FieldContext<query::AllFilmsConnection>,
    films: &FilmsById,
) -> FieldResult<query::AllFilmsConnection> {
    let films: Vec<_> = films.iter().collect();
    FilmsConnection::builder(&ctx)
        .total_count(films.len() as i32)
        .from_list(ctx.arguments(), films, DEFAULT_PAGE_SIZE, |(id, _)| ctx.node_ref(&ctx.global_id_for(*id)).map(Some))
        .build()
        .map(Some)
}

#[resolver(object = "title")]
async fn display_title(ctx: FieldContext<film::DisplayTitle>) -> FieldResult<film::DisplayTitle> {
    ctx.object_value().await?.title_or_throw()
}

#[resolver(object = "title episodeID director")]
async fn summary(ctx: FieldContext<film::Summary>) -> FieldResult<film::Summary> {
    let film = ctx.object_value().await?;
    let episode = film.episode_id_or_throw()?.unwrap_or_default();
    let title = film.title_or_throw()?.unwrap_or_default();
    let director = film.director_or_throw()?.unwrap_or_default();
    Ok(Some(format!("Episode {episode}: {title} (Directed by {director})")))
}

/// Also sets only the fields that are selected.
#[resolver(object = "title director producers releaseDate")]
async fn production_details(ctx: FieldContext<film::ProductionDetails>) -> FieldResult<film::ProductionDetails> {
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

#[resolver(object = "id")]
async fn data_source(ctx: FieldContext<film::DataSource>, client: &FilmArchive) -> FieldResult<film::DataSource> {
    let id = ctx.object_value().await?.id_or_throw()?;
    Ok(Some(client.fetch_data(id.internal_id())))
}

/// What `castData` has, a field that clients do not see.
pub struct FilmCastData {
    /// The IDs of the characters of the film.
    character_ids: Vec<String>,
}

#[resolver(object = "id")]
async fn cast_data(ctx: FieldContext<film::CastData>, cast: &Cast) -> FieldResult<film::CastData> {
    let id = ctx.object_value().await?.id_or_throw()?;
    let character_ids = cast.characters_of(id.internal_id());
    Ok(Some(BackingData::new(FilmCastData { character_ids })))
}
/// The cast of a film whose `castData` was required.
fn character_ids(film: &Film) -> Result<Vec<String>> {
    Ok(film.cast_data_or_throw()?.map(|cast| cast.character_ids.clone()).unwrap_or_default())
}

#[resolver(object = "title castData")]
async fn character_count_summary(
    ctx: FieldContext<film::CharacterCountSummary>,
) -> FieldResult<film::CharacterCountSummary> {
    let film = ctx.object_value().await?;
    let title = film.title_or_throw()?.unwrap_or_default();
    Ok(Some(format!("{title} features {} main characters", character_ids(&film)?.len())))
}

/// The characters with these IDs. Leaves out those that another request has deleted since the cast was read.
fn characters_with_ids(ctx: &Context, all: &Characters, ids: &[String]) -> Result<Option<Vec<Option<Character>>>> {
    let character = |id: &String| Some(all.get(id)?.to_character(ctx, id).map(Some));
    ids.iter().filter_map(character).collect::<Result<_>>().map(Some)
}

#[resolver(object = "castData")]
async fn characters_of_film(
    ctx: FieldContext<film::Characters>,
    characters: &Characters,
) -> FieldResult<film::Characters> {
    let mut ids = character_ids(&ctx.object_value().await?)?;
    ids.truncate(page_size(ctx.arguments().limit()?)?);
    characters_with_ids(&ctx, characters, &ids)
}

#[resolver(object = "id")]
async fn main_characters(
    contexts: BatchFieldContext<film::MainCharacters>,
    characters: &Characters,
    cast: &Cast,
) -> BatchFieldResult<film::MainCharacters> {
    contexts.resolve_with(contexts.object_values().await?, |ctx, film| {
        characters_with_ids(ctx, characters, &cast.characters_of(film.id_or_throw()?.internal_id()))
    })
}

/// The planets that the characters of the film come from.
#[resolver(object = "id")]
async fn planets_of_film(
    ctx: FieldContext<film::Planets>,
    characters: &Characters,
    cast: &Cast,
) -> FieldResult<film::Planets> {
    let film = ctx.object_value().await?.id_or_throw()?;
    let cast = cast.characters_of(film.internal_id());
    let ids: BTreeSet<_> = cast.iter().filter_map(|id| characters.get(id)?.homeworld_id).collect();
    let ids = ids.into_iter().take(page_size(ctx.arguments().limit()?)?);
    ids.map(|id| ctx.node_ref(&ctx.global_id_for(id)).map(Some)).collect::<Result<_>>().map(Some)
}

#[resolver(object = "id")]
async fn species_of_film(
    ctx: FieldContext<film::Species>,
    characters: &Characters,
    cast: &Cast,
) -> FieldResult<film::Species> {
    let film = ctx.object_value().await?.id_or_throw()?;
    let cast = cast.characters_of(film.internal_id());
    let ids: BTreeSet<_> = cast.iter().filter_map(|id| characters.get(id)?.species_id).collect();
    let ids = ids.into_iter().take(page_size(ctx.arguments().limit()?)?);
    ids.map(|id| ctx.node_ref(&ctx.global_id_for(id)).map(Some)).collect::<Result<_>>().map(Some)
}
