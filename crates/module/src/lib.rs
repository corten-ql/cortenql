//! What the modules of a service are written with, and what runs them.
//!
//! - [`api`]: the traits and contexts of resolvers, and what the generated types are made of.
//! - [`runtime`]: finds the resolvers of a module, gives them their services and makes them available to the engine.
//!
//! `runtime` uses `api`, and not the other way around.

// Generated code names this crate `cortenql_module` or `cortenql::module`. These make both work in its own tests.
#[cfg(test)]
extern crate self as cortenql;
#[cfg(test)]
extern crate self as cortenql_module;
#[cfg(test)]
mod module {
    pub use crate::{api, runtime};
}

pub mod api;
pub mod runtime;

/// What the generated code in `crates/codegen/testdata` refers to.
#[cfg(test)]
mod tests {
    /// The type of `Film.notes`.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Notes(pub Vec<String>);
}
