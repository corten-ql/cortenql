//! The tenant module of the posts and comments. It refers to authors only through the schema.
mod comments;
mod posts;

use cortenql::prelude::*;
use std::sync::Arc;

use crate::database::Database;
use crate::errors::bad_input;

pub fn module(database: Arc<Database>) -> Result<TenantModule> {
    tenant_module!("blog", Services::default().with(database))
}

/// The text without the space around it. Fails if nothing is left.
fn required(name: &str, text: String) -> Result<String> {
    match text.trim() {
        "" => Err(bad_input(format!("The {name} must not be empty"))),
        text => Ok(text.to_owned()),
    }
}
