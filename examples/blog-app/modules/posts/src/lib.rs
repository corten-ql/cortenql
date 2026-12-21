//! The posts and their comments. This module refers to authors only through the schema.
mod comments;
mod posts;

use blog_common::errors::bad_input;
use cortenql::Result;

cortenql::module!();

/// The text without the space around it. Fails if nothing is left.
fn required(name: &str, text: String) -> Result<String> {
    match text.trim() {
        "" => Err(bad_input(format!("The {name} must not be empty"))),
        text => Ok(text.to_owned()),
    }
}
