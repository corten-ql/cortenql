//! The greetings: a part of the schema and its resolvers.
//!
//! Every `#[resolver]` in the files below is found by itself, so there is no list of them.
use cortenql::prelude::*;

mod hello;
#[allow(dead_code)]
mod schema {
    cortenql::schema!("schema/greetings.graphqls");
}
mod starter;

/// The tenant with the schema file and all resolvers of this crate.
pub fn module() -> Result<Tenant> {
    Ok(Tenant::new(schema::SDL, tenant_module!("greetings")?))
}
