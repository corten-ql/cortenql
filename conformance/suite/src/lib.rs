//! Runs generated cases through the real engine and compares the answers with the oracles of
//! `cortenql_conformance_model`.
//!
//! `docs/test-system-design.md` has the design, and `README.md` next to this crate says how to run it.
pub mod adapter;
pub mod corpus;
pub mod observe;
pub mod property;
pub mod runtime;
