//! Puts an engine together.
//!
//! Not compiled yet: the drafts in this folder that are not listed here, which load a schema.
pub mod builtin_resolvers;
pub mod document_provider;
pub mod engine_configuration;
pub mod engine_factory;
pub mod engine_impl;

#[cfg(test)]
mod tests;
