#![doc = include_str!("../README.md")]
//!
//! If you rename the dependency to `graph`, put `extern crate graph as cortenql;` at your crate root so that
//! generated code can find it.
//!
//! # Main entry points
//!
//! - [`CortenQL`]: the service. [`CortenQL::builder`] gives a [`CortenQLBuilder`], which takes a
//!   [`SchemaConfiguration`] and the modules, and `build()` validates both. It executes requests with `execute`,
//!   which gives an [`OperationResult`], and with `execute_stream`. A request is an [`ExecutionInput`] and the
//!   [`SchemaId`] of the schema it runs against.
//! - [`ScopeConfig`]: a schema for clients that has only some scopes of the full schema.
//! - [`module!`]: makes a crate a module of the service, with the schema in its folder `schema` and all its
//!   resolvers.
//! - [`Module`] and [`compose`]: a module with its schema and its resolvers, and the service made of the modules
//!   that a host selects.
//! - [`schema!`]: generates the types of schema files at compile time, with their text as `SDL`. `module!` uses it.
//! - [`build`]: for a build script. It generates the same into a file, which `module!` includes and an IDE can open.
//! - [`Resolvers`], [`resolvers!`], [`Services`] and [`load_modules`]: the parts of a module, for example
//!   for several in one crate.
//! - [`resolver`]: the attribute that makes an async function the resolver of a field or a node. It also names the
//!   fields that the resolver needs before it runs. The services it needs are its parameters.
//! - [`provide`]: the attribute on a struct or a function that makes a service of the module.
//! - [`fragment`]: the attribute on a constant with GraphQL fragments, which the resolvers of the module can then
//!   spread by name.
//! - [`FieldContext`](prelude::FieldContext) and [`NodeContext`](prelude::NodeContext): what a resolver gets. It returns
//!   a [`FieldResult`](prelude::FieldResult) or a [`NodeResult`](prelude::NodeResult). For a batch, each of the four has
//!   `Batch` in front of its name, and [`Batch`](prelude::Batch) makes the results.
//! - [`SubscriptionContext`](prelude::SubscriptionContext) and [`SubscriptionResult`](prelude::SubscriptionResult): the
//!   same for a subscription, whose resolver returns a stream of events.
//! - [`GlobalId`](prelude::GlobalId) and [`ConnectionBuilder`](prelude::ConnectionBuilder): IDs of nodes, and
//!   lists with pages.
//! - [`Error`] and [`Result`]: the error of every fallible call. A failed resolver fails its field, not
//!   the request.
//! - [`FieldError`] in an [`ErroneousFieldError`]: an error whose message and extensions reach the client as
//!   they are.
//! - [`access_check`]: the attribute that makes an async function decide who may use a field or a type of the module.
//! - [`AccessChecks`]: who may use which field, for rules of the whole app.
//!
//! [`prelude`] has what most services need. The modules below give access to everything else.

/// The engine: plans and executes operations. Services rarely use it directly.
pub use cortenql_engine as engine;
/// The errors that all parts share.
pub use cortenql_errors as errors;
/// GraphQL documents and schemas.
pub use cortenql_graphql as graphql;
/// What modules are written with, in `api`, and what registers and runs their resolvers, in `runtime`. Generated code
/// and `#[resolver]` refer to this.
pub use cortenql_module as module;
/// Setting up a service and executing operations.
pub use cortenql_service as service;

mod compose;

pub use compose::{compose, Module};
pub use cortenql_codegen::build;
pub use cortenql_errors::error::InvalidArgumentError;
pub use cortenql_errors::types::{ErroneousFieldError, FieldError};
#[doc(hidden)]
pub use cortenql_macros::__module_types;
pub use cortenql_macros::schema;
pub use cortenql_module::api::{batching, Error, Result};
/// Makes a function an access check that [`module!`] and [`resolvers!`] find.
pub use cortenql_module::runtime::access_check;
pub use cortenql_module::runtime::access_checks::AccessChecks;
/// Makes the fragments in a constant known to its module, so that resolvers can spread them by name.
pub use cortenql_module::runtime::fragment;
/// Makes a service that the resolvers of its module can have as a parameter. Goes on a struct or a function.
pub use cortenql_module::runtime::provide;
pub use cortenql_module::runtime::registration::Services;
/// Makes a function a resolver that [`module!`] and [`resolvers!`] find, and declares the fields it needs first.
pub use cortenql_module::runtime::resolver;
pub use cortenql_module::runtime::resolvers;
pub use cortenql_module::runtime::resolvers::{load_modules, Resolvers};
pub use cortenql_service::api::default_global_id_codec::DefaultGlobalIdCodec;
pub use cortenql_service::api::execution_input::ExecutionInput;
pub use cortenql_service::api::execution_result::OperationResult;
pub use cortenql_service::api::global_id_codec::GlobalIdCodec;
pub use cortenql_service::api::schema_id::SchemaId;
pub use cortenql_service::builder::CortenQLBuilder;
pub use cortenql_service::cortenql::CortenQL;
pub use cortenql_service::graphiql_html::{graphiql_html, graphiql_resource, GraphiQLHtmlConfig};
pub use cortenql_service::schema_configuration::{SchemaConfiguration, ScopeConfig};

/// What most services and resolvers need: `use cortenql::prelude::*;`
pub mod prelude {
    pub use cortenql_module::api::access_check::{FieldCheckContext, TypeCheckContext};
    pub use cortenql_module::api::connection::{ConnectionBuilder, OffsetCursor, DEFAULT_PAGE_SIZE};
    pub use cortenql_module::api::context::Context;
    pub use cortenql_module::api::global_id::GlobalId;
    pub use cortenql_module::api::input::{ConnectionArguments, NoArguments};
    pub use cortenql_module::api::resolver::{
        Batch, BatchFieldContext, BatchFieldResult, BatchNodeContext, BatchNodeResult, BatchObjectValues, FieldResult,
        NodeResult, NodeResults, SubscriptionResult,
    };
    pub use cortenql_module::api::resolver_context::{
        FieldContext, NodeContext, ResolverContext, SubscriptionContext, VariablesContext,
    };
    pub use cortenql_module::api::scalars::BackingData;
    pub use cortenql_module::api::variables::Variables;
    // Only the macro. `crate::resolvers` is a module too, which would hide a crate of the service with this name.
    pub use cortenql_module::resolvers;

    pub use crate::{
        access_check, compose, fragment, load_modules, provide, resolver, AccessChecks, CortenQL, CortenQLBuilder,
        Error, ExecutionInput, Module, Resolvers, Result, SchemaConfiguration, SchemaId, ScopeConfig, Services,
    };
}
