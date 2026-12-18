//! GraphQL schemas and documents as Viaduct uses them, built on `apollo-compiler`.
pub mod ast_node;
pub mod bit_vector;
pub mod default_schema_factory;
pub mod defer_usage;
pub mod extensions;
pub mod graphql_schema;
pub mod ids;
pub mod masked_set;
pub mod parsed_selections;
pub mod query_traverser;
pub mod scalars;
pub mod schema;
pub mod schema_scope_validation_error;
pub mod scope_directive_parser;
pub mod scope_visitors;
pub mod scoped_schema_builder;
pub mod selections_parser;
pub mod source_location;
mod temporal;
pub mod transformations_visitor;
pub mod type_definition_registry;
pub mod type_relations;
pub mod validation;
pub mod value_extensions;
pub mod values_resolver;
pub mod variable_usage_info_visitor;

#[cfg(test)]
mod tests;
