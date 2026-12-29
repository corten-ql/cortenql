//! GraphQL schemas and documents as CortenQL uses them, built on `apollo-compiler`.
//!
//! This crate is the layer below the engine. It knows nothing about resolvers or execution: it parses
//! and checks schemas and documents, and answers questions about them.
//!
//! # Schemas
//!
//! - [`type_definition_registry::TypeDefinitionRegistry`] holds SDL as it was written, with extensions kept
//!   apart from the types they extend.
//! - [`default_schema_factory::add_defaults`] adds the directives, scalars and types that every CortenQL schema
//!   has, such as `@resolver`, `@scope`, `Node` and `PageInfo`.
//! - [`graphql_schema::GraphQLSchema`] is the assembled and validated schema. Build one with
//!   [`graphql_schema::GraphQLSchema::make_unexecutable_schema`] or [`graphql_schema::GraphQLSchema::parse`].
//! - [`scoped_schema_builder::ScopedSchemaBuilder`] derives the schema that the clients of a set of scopes
//!   see, using [`scope_directive_parser`], [`scope_visitors`] and [`transformations_visitor`].
//! - [`type_relations::GraphQLTypeRelations`] precomputes which types can be spread in which.
//! - [`schema`] is a second, read-only model of a schema that remembers the file of every part. It merges
//!   the SDL of all modules and runs CortenQL's own schema rules when the engine builds the schema of a service.
//!
//! # Documents
//!
//! - [`ast_node::parse_document`] parses an executable document, and [`ast_node::AstNode`] gives a uniform
//!   view of its nodes.
//! - [`validation::validate_document`] checks a document against a schema.
//! - [`query_size::Measure`] says how large a query is.
//! - [`selections_parser`] and [`parsed_selections::ParsedSelections`] handle the selections that resolvers
//!   declare, in shorthand, fragment or operation form.
//! - [`query_traverser::traverse_query`] walks selections together with their schema types;
//!   [`variable_usage_info_visitor`], [`defer_usage`] and [`value_extensions`] are searches built on such walks.
//!
//! # Values
//!
//! - [`scalars`] defines the scalars and their conversions.
//! - [`values_resolver`] coerces arguments and variables to the types of the schema.
//! - [`ids`] tells which fields hold global IDs.
//!
//! [`masked_set`], [`schema_files`], [`source_location`] and [`extensions`] are small helpers for the above.
pub mod ast_node;
pub mod default_schema_factory;
pub mod defer_usage;
pub mod extensions;
pub mod graphql_schema;
pub mod ids;
pub mod masked_set;
pub mod parsed_selections;
pub mod query_size;
pub mod query_traverser;
pub mod scalars;
pub mod schema;
pub mod schema_files;
pub mod schema_scope_validation_error;
pub mod scope_directive_parser;
pub mod scope_visitors;
pub mod scoped_schema_builder;
pub mod selections_parser;
pub mod source_location;
pub mod temporal;
pub mod transformations_visitor;
pub mod type_definition_registry;
pub mod type_relations;
pub mod validation;
pub mod value_extensions;
pub mod values_resolver;
pub mod variable_usage_info_visitor;

#[cfg(test)]
mod tests;
