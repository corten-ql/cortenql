//! Characters and films.
mod character_fields;
mod characters;
mod data;
mod films;
mod mutations;

use std::sync::Arc;

use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::registration::Services;
use viaduct::tenant_runtime::tenant_module;
use viaduct::tenant_runtime::tenant_module::TenantModule;

use crate::common::ExternalDataClient;
use data::{Cast, Characters};

pub use films::FilmCastData;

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

/// The tenant module with the resolvers below, their data, and the named fragments.
pub fn module() -> Result<TenantModule> {
    let client: Arc<dyn ExternalDataClient> = Arc::new(FilmArchive);
    let services = Services::default()
        .with(client)
        .with(Arc::new(Characters::default()))
        .with(Arc::new(Cast::default()))
        .with(Arc::new(data::films()));
    Ok(tenant_module!("filmography", services)?.with_named_fragments(FRAGMENTS))
}
