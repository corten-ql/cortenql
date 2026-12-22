//! Characters and films.
mod character_fields;
mod characters;
mod data;
mod films;
mod mutations;
mod security;

use cortenql::Tenant;
use std::sync::Arc;

use data::{Cast, Characters};
pub use security::SecurityAccess;
use starwars_common::ExternalDataClient;

cortenql::module!(with_data);

/// The other system of this module.
struct FilmArchive;
impl ExternalDataClient for FilmArchive {
    fn fetch_data(&self, key: &str) -> String {
        format!("film-archive-service:{key}")
    }
}

/// Fragments that the resolvers and operations of this module can use.
const FRAGMENTS: &str = "
    fragment CharacterIdentityFields on Character { name birthYear }
    fragment CharacterAppearanceFields on Character { eyeColor hairColor }
";

/// Adds what the resolvers of this module share.
fn with_data(module: Tenant) -> Tenant {
    module
        .with_service::<dyn ExternalDataClient>(Arc::new(FilmArchive))
        .with_service(Arc::new(Characters::default()))
        .with_service(Arc::new(Cast::default()))
        .with_service(Arc::new(data::films()))
        .with_named_fragments(FRAGMENTS)
}
