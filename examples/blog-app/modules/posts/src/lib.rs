//! The posts and their comments. This module refers to authors only through the schema.
mod comments;
mod posts;

use cortenql::prelude::*;
use std::sync::Arc;

use blog_contract::database::Database;
use blog_contract::errors::bad_input;

/// The tenant module with the resolvers of the files above.
pub fn module(database: Arc<Database>) -> Result<TenantModule> {
    tenant_module!("posts", Services::default().with(database))
}

/// The text without the space around it. Fails if nothing is left.
fn required(name: &str, text: String) -> Result<String> {
    match text.trim() {
        "" => Err(bad_input(format!("The {name} must not be empty"))),
        text => Ok(text.to_owned()),
    }
}
