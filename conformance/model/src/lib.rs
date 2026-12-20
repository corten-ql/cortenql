//! Test cases for the engine as data, generators for them, and oracles that say what the engine has to answer.
//!
//! `docs/test-system-design.md` has the design. This crate must not depend on any other `cortenql_*` crate, so
//! that a mistake in the engine cannot hide in the oracle too. `.github/scripts/check_boundaries.py` checks it.
pub mod behaviour;
pub mod case;
pub mod coverage;
mod from_ast;
pub mod gen;
pub mod normalize;
pub mod reference;
pub mod scalars;
pub mod scope;
pub mod shrink;
pub mod validity;
