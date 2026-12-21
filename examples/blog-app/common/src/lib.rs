//! Plain Rust code that the modules of the blog and the app share: the database, the errors and the viewer.
pub mod database;
pub mod errors;
mod viewer;

pub use viewer::Viewer;
