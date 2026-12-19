//! Materialization: fetching the selections of an object that earlier fetches did not cover.
mod field_mat;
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
pub use helpers::{
    embedded_mat_source, is_field_mat_backed, is_node_mat_backed, materialization_exception, materialization_plan,
};
#[cfg(test)]
pub(crate) use helpers::{failed_result, materialized_object};
pub use key_tree::{and, or, DropAll, Fields, FilterResult, KeepAll, KeyTree, KeyTreeFilter};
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
pub use source::{LedgerMatSource, MatSource, SuppliedFields};
pub use variable_inliner::VariableInliner;
