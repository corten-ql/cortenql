//! Every `#[resolver]` in the files below is found by itself, so there is no list of them.
mod hello;
mod starter;

use vd_tenant_api::Result;
use vd_tenant_runtime::tenant_module;
use vd_tenant_runtime::tenant_module::TenantModule;

pub fn module() -> Result<TenantModule> {
    tenant_module!("cli-starter")
}
