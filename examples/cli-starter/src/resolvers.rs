//! Every `#[resolver]` in here and in the files below is found by itself, so there is no list of them.
mod books;
mod hello;

use std::sync::Arc;

use vd_tenant_api::Result;
use vd_tenant_runtime::registration::Services;
use vd_tenant_runtime::tenant_module;
use vd_tenant_runtime::tenant_module::TenantModule;

use crate::database::Database;

pub fn module() -> Result<TenantModule> {
    let database = Arc::new(Database::with_examples());
    tenant_module!("cli-starter", Services::default().with(database))
}
