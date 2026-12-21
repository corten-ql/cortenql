//! The tasks: a part of the schema, its resolvers, and the data that they share.
mod resolvers;
mod store;

use cortenql::Tenant;
use std::sync::Arc;

cortenql::module!(with_tasks);

/// Some tasks to start with.
fn with_tasks(module: Tenant) -> Tenant {
    module.with_service(Arc::new(store::Tasks::default()))
}
