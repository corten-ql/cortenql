//! The tasks: a part of the schema, its resolvers, and the data that they share.
mod resolvers;
#[allow(dead_code)]
mod schema {
    cortenql::schema!("schema/tasks.graphqls");
}
mod store;

use cortenql::prelude::*;
use std::sync::Arc;

/// The tenant with the schema file and the resolvers of this crate, and some tasks to start with.
pub fn module() -> Result<Tenant> {
    let services = Services::default().with(Arc::new(store::Tasks::default()));
    Ok(Tenant::new(schema::SDL, tenant_module!("tasks", services)?))
}
