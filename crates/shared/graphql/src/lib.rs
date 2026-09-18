//! GraphQL schemas as Viaduct uses them, built on `apollo-compiler`.
pub mod default_schema_factory;
pub mod graph_ql_schema;
pub mod ids;
pub mod schema_scope_validation_error;
pub mod scope_directive_parser;
pub mod scope_visitors;
pub mod scoped_schema_builder;
pub mod source_location;
pub mod transformations_visitor;
pub mod type_definition_registry;

// Still drafts, so not compiled yet: defer_usage, graph_ql_oss_extensions, graph_ql_type_relations,
// parsed_selections, scalars, selection_set_extensions, selections_parser_utils, utils_e46960fa,
// value_extensions, variable_usage_info_visitor, viaduct_query_traverser.

#[cfg(test)]
mod tests;
