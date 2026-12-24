//! Materialization: fetching the selections of an object that earlier fetches did not cover.
//!
//! A selective resolver returns only what was selected on its field. When another part of the request, such as
//! a required selection set, needs more fields of the same object, the resolver has to run again for them.
//! This module keeps track of what each object already has and runs the resolver for the rest.
//!
//! The main types:
//!
//! - `KeyTree` is a set of selections: for each possible object type the fields, by name, alias and arguments,
//!   each with the tree below it. Coverage and requests are both key trees, compared with `minus` and `plus`.
//! - `Mat` fetches an object for a requested key tree. `FieldMat` runs the resolver of a field again, and
//!   `NodeMat` calls the resolver of a node.
//! - `MatLedger` (`MatLedgerImpl`) records the results of one `Mat`, knows their combined coverage and
//!   materializes what is missing, once per field.
//! - `MatSource` is attached to the result store of an object. It points at the ledger of the object, or at
//!   the source of the parent that the object came with, and gives the `MatPath` from the ledger's root.
//! - `MatParameters` turns the selected fields of an object into a request to its ledger, and `LedgerReader`
//!   reads the fields from the result that has them.
//!
//! How a read goes: when execution enters an object that has a `MatSource`, it builds the key tree of the
//! selected fields (`selected_key_tree`) and `MatParameters` for it. If the ledger does not cover the tree,
//! `ensure_coverage` asks the `Mat` for the missing part. The `Mat` makes a smaller plan with just these fields
//! (`materialization_plan`, `filter_plan`), runs the resolver with it and returns a `MatResult`. Fields are
//! then read through the `LedgerReader`. What a resolver returned without being asked is found by
//! `CoverageFinder`, so that it is not fetched again.
mod field_mat;
mod field_value;
mod helpers;
mod key_tree;
mod key_tree_builder;
mod ledger;
mod ledger_impl;
mod ledger_reader;
mod node_mat;
mod output_filter;
mod parameters;
mod path;
mod plan_filter;
mod returned_coverage;
mod settings;
mod source;
mod variable_inliner;

pub use field_mat::FieldMat;
pub use field_value::{read_field, read_field_if_ready, ReadResult};
pub use helpers::{
    embedded_mat_source, is_field_mat_backed, is_node_mat_backed, materialization_exception, materialization_plan,
};
#[cfg(test)]
pub(crate) use helpers::{failed_result, materialized_object};
pub use key_tree::{Fields, FilterResult, KeepAll, KeyTree, KeyTreeFilter};
pub use key_tree_builder::{key_tree, key_tree_below, selected_key_tree, KeyTreeBuilder, KeyTreeBuilders, PlanContext};
pub use ledger::{LedgerSource, Mat, MatLedger, MatResult, NullMat};
pub use ledger_impl::MatLedgerImpl;
pub use ledger_reader::LedgerReader;
pub use node_mat::NodeMat;
pub use output_filter::{has_resolver, node_initial_resolution_filter, HasResolver, OutputFilter};
pub use parameters::MatParameters;
pub use path::{MatPath, Segment};
pub use plan_filter::filter_plan;
pub(crate) use plan_filter::typename_syntax;
pub use returned_coverage::CoverageFinder;
pub use settings::MatSettings;
pub use source::{LedgerMatSource, MatSource};
pub use variable_inliner::VariableInliner;
