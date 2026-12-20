//! Every `#[resolver]` in the files below is found by itself, so there is no list of them.
use cortenql::prelude::*;

mod hello;
mod starter;

/// The tenant module with all resolvers of the files below.
pub fn module() -> Result<Tenant> {
    Ok(Tenant::new(crate::schema::SDL, tenant_module!("cli-starter")?))
}
