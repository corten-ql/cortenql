//! Planets, species, starships and vehicles.
mod planets;
mod species;
mod starships;
mod vehicles;

use cortenql::Tenant;
use std::sync::Arc;

use starwars_common::ExternalDataClient;

cortenql::module!(with_data);

/// The other system of this module.
struct UniverseCatalog;
impl ExternalDataClient for UniverseCatalog {
    fn fetch_data(&self, key: &str) -> String {
        format!("universe-catalog-db:{key}")
    }
}

/// Adds what the resolvers of this module share.
fn with_data(module: Tenant) -> Tenant {
    module
        .with_service::<dyn ExternalDataClient>(Arc::new(UniverseCatalog))
        .with_service(Arc::new(planets::data()))
        .with_service(Arc::new(species::data()))
        .with_service(Arc::new(starships::data()))
        .with_service(Arc::new(vehicles::data()))
}
