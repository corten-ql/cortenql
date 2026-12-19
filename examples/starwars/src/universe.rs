//! Planets, species, starships and vehicles.
mod planets;
mod species;
mod starships;
mod vehicles;

use std::sync::Arc;

use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::registration::Services;
use viaduct::tenant_runtime::tenant_module;
use viaduct::tenant_runtime::tenant_module::TenantModule;

use crate::common::ExternalDataClient;

struct UniverseCatalog;
impl ExternalDataClient for UniverseCatalog {
    fn fetch_data(&self, key: &str) -> String {
        format!("universe-catalog-db:{key}")
    }
}

pub fn module() -> Result<TenantModule> {
    let client: Arc<dyn ExternalDataClient> = Arc::new(UniverseCatalog);
    let services = Services::default()
        .with(client)
        .with(Arc::new(planets::data()))
        .with(Arc::new(species::data()))
        .with(Arc::new(starships::data()))
        .with(Arc::new(vehicles::data()));
    tenant_module!("universe", services)
}
