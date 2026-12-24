//! The code that the documentation site shows. Every module belongs to one page of `site/src/concepts` and is a
//! small service of its own, about a bookshop.
//!
//! `tests/pages.rs` sends the requests of the pages to these services and compares the responses with the ones
//! that the pages show. The comments `ANCHOR` mark what a page includes.
pub mod access;
pub mod batching;
pub mod connections;
pub mod defer;
pub mod defer_http;
pub mod errors;
pub mod fields;
pub mod fragments;
pub mod instrumentation;
pub mod modules;
pub mod mutations;
pub mod nodes;
pub mod provided;
pub mod requirements;
pub mod schema;
pub mod scopes;
pub mod subscriptions_http;
