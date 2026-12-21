//! What the modules of the blog share: the types of the schema, the database, the errors and the viewer.
pub mod database;
pub mod errors;
mod viewer;

pub use viewer::Viewer;

/// Posts refer to authors and authors to posts, so the types of both modules are generated once, here.
#[allow(missing_docs)]
pub mod schema {
    cortenql::schema!("../modules/accounts/schema/accounts.graphqls", "../modules/posts/schema/posts.graphqls");
}
