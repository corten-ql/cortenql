//! Every `#[resolver]` in the files below is found by itself, so there is no list of them.
mod hello;
mod starter;

use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::tenant_module;
use viaduct::tenant_runtime::tenant_module::TenantModule;

/// The tenant module with all resolvers of the files below.
pub fn module() -> Result<TenantModule> {
    tenant_module!("cli-starter")
}
