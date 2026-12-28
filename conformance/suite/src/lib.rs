//! Runs generated cases through the real engine and compares the answers with the oracles of
//! `cortenql_conformance_model`.
//!
//! `README.md` next to this crate says how it works and how to run it.
pub mod adapter;
pub mod corpus;
pub mod observe;
pub mod property;
pub mod runtime;
