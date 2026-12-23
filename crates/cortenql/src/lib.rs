#![doc = include_str!("../README.md")]
//!
//! If you rename the dependency to `graph`, put `extern crate graph as cortenql;` at your crate root so that
//! generated code can find it.
//!
//! # Main entry points
//!
//! - [`CortenQL`]: the service. [`CortenQL::builder`] gives a [`CortenQLBuilder`], which takes a
//!   [`SchemaConfiguration`] and the modules, and `build()` validates both. It executes requests with `execute` and
//!   `reactive_execute`. A request is an [`ExecutionInput`] and the [`SchemaId`] of the schema it runs against.
//! - [`ScopeConfig`]: a schema for clients that has only some scopes of the full schema.
//! - [`module!`]: makes a crate a module of the service, with the schema in its folder `schema` and all its
//!   resolvers.
//! - [`Tenant`] and [`compose`]: a module with its schema and its resolvers, and the service made of the modules
//!   that a host selects.
//! - [`schema!`]: generates the types of schema files at compile time, with their text as `SDL`. `module!` uses it.
//! - [`build`]: for a build script. It generates the same into a file, which `module!` includes and an IDE can open.
//! - [`TenantModule`], [`tenant_module!`], [`Services`] and [`load_modules`]: the parts of a tenant, to put together
//!   by hand, for example several in one crate.
//! - [`resolver`]: the attribute that makes an async function the resolver of a field or a node. It also names the
//!   fields that the resolver needs before it runs. The services it needs are its parameters.
//! - [`FieldResolver`](prelude::FieldResolver), [`BatchFieldResolver`](prelude::BatchFieldResolver),
//!   [`NodeResolver`](prelude::NodeResolver) and [`BatchNodeResolver`](prelude::BatchNodeResolver): the traits
//!   that `resolver` implements for a function.
//! - [`provide`]: the attribute on a struct or a function that makes a service of the module.
//! - [`fragment`]: the attribute on a constant with GraphQL fragments, which the resolvers of the module can then
//!   spread by name.
//! - [`FieldContext`](prelude::FieldContext) and [`NodeContext`](prelude::NodeContext): what a resolver gets. It returns
//!   a [`FieldResult`](prelude::FieldResult) or a [`NodeResult`](prelude::NodeResult). For a batch, each of the four has
//!   `Batch` in front of its name, and [`Batch`](prelude::Batch) makes the results.
//! - [`GlobalID`](prelude::GlobalID) and [`ConnectionBuilder`](prelude::ConnectionBuilder): IDs of nodes, and
//!   lists with pages.
//! - [`Throwable`] and [`Result`]: the error of every fallible call. A failed resolver fails its field, not
//!   the request.
//! - [`FieldError`] in an [`ErroneousFieldException`]: an error whose message and extensions reach the client as
//!   they are. For any other error, the message starts with the name of its type.
//! - [`AccessChecks`]: who may use which field.
//!
//! [`prelude`] has what most services need. The modules below give access to everything else.

/// The engine: plans and executes operations. Services rarely use it directly.
pub use cortenql_engine as engine;
/// The errors that all parts share.
pub use cortenql_errors as errors;
/// GraphQL documents and schemas.
pub use cortenql_graphql as graphql;
/// Setting up a service and executing operations.
pub use cortenql_service as service;
/// What resolvers are written with. Generated code refers to this.
pub use cortenql_tenant_api as tenant_api;
/// Tenant modules and the registration of resolvers. `#[resolver]` refers to this.
pub use cortenql_tenant_runtime as tenant_runtime;

mod tenant;

pub use cortenql_codegen::build;
pub use cortenql_engine::runtime::mat::MatSettings;
pub use cortenql_errors::exceptions::{ErroneousFieldException, FieldError};
pub use cortenql_errors::throwable::{CortenQLException, IllegalArgumentException};
#[doc(hidden)]
pub use cortenql_macros::__module_types;
pub use cortenql_macros::schema;
pub use cortenql_service::api::execution_input::ExecutionInput;
pub use cortenql_service::api::global_id_codec::GlobalIDCodec;
pub use cortenql_service::api::global_id_codec_default::GlobalIDCodecDefault;
pub use cortenql_service::api::schema_id::SchemaId;
pub use cortenql_service::builder::CortenQLBuilder;
pub use cortenql_service::cortenql::CortenQL;
pub use cortenql_service::graphiql_html::{graphiql_html, graphiql_resource, GraphiQLHtmlConfig};
pub use cortenql_service::schema_configuration::{SchemaConfiguration, ScopeConfig};
pub use cortenql_tenant_api::{batching, Result, Throwable};
pub use cortenql_tenant_runtime::access_checks::AccessChecks;
/// Makes the fragments in a constant known to its module, so that resolvers can spread them by name.
pub use cortenql_tenant_runtime::fragment;
/// Names the fields of a resolver that are services, if it is a struct. Goes together with [`resolver`].
pub use cortenql_tenant_runtime::inject;
/// Makes a service that the resolvers of its module can inject. Goes on a struct or a function.
pub use cortenql_tenant_runtime::provide;
pub use cortenql_tenant_runtime::registration::Services;
/// Makes a function a resolver that [`module!`] and [`tenant_module!`] find, and declares the fields it needs first.
pub use cortenql_tenant_runtime::resolver;
pub use cortenql_tenant_runtime::tenant_module;
pub use cortenql_tenant_runtime::tenant_module::{load_modules, TenantModule};
pub use tenant::{compose, Tenant};

/// What most services and resolvers need: `use cortenql::prelude::*;`
pub mod prelude {
    pub use cortenql_tenant_api::connection::{ConnectionBuilder, OffsetCursor, DEFAULT_PAGE_SIZE};
    pub use cortenql_tenant_api::context::Context;
    pub use cortenql_tenant_api::global_id::GlobalID;
    pub use cortenql_tenant_api::input::{ConnectionArguments, NoArguments};
    pub use cortenql_tenant_api::resolver::{
        Batch, BatchFieldContext, BatchFieldResolver, BatchFieldResult, BatchNodeContext, BatchNodeResolver,
        BatchNodeResult, BatchObjectValues, FieldResolver, FieldResult, NodeResolver, NodeResult, NodeResults,
        Requirements, Variable, VariablesProvider,
    };
    pub use cortenql_tenant_api::resolver_context::{FieldContext, NodeContext, ResolverContext, VariablesContext};
    pub use cortenql_tenant_api::scalars::BackingData;
    pub use cortenql_tenant_api::variables::Variables;

    pub use crate::{
        compose, fragment, inject, load_modules, provide, resolver, tenant_module, AccessChecks, CortenQL,
        CortenQLBuilder, ExecutionInput, MatSettings, Result, SchemaConfiguration, SchemaId, ScopeConfig, Services,
        Tenant, TenantModule, Throwable,
    };
}
