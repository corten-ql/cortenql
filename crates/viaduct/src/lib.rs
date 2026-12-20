//! Cortenql: a GraphQL framework for one schema that many teams contribute to.
//!
//! Each team writes a *tenant module*: a part of the schema and the resolvers for it. Cortenql plans
//! each operation, runs the resolvers that it needs, batches them and puts the response together.
//!
//! Install the `cortenql` package and import the library as `cortenql`. If you rename the dependency
//! to `graph`, put `extern crate graph as cortenql;` at your crate root so generated code can find it.
//!
//! # A service in four steps
//!
//! 1. Write the schema, with `@resolver` on the fields and node types that have code.
//! 2. Generate the Rust types and SDL with [`schema!`].
//! 3. Implement [`FieldResolver`](prelude::FieldResolver) or one of its siblings, with
//!    [`#[resolver]`](macro@resolver) on the `impl`.
//! 4. Build the service and execute operations:
//!
//! ```ignore
//! use cortenql::prelude::*;
//!
//! mod generated {
//!     cortenql::schema!("schema/query.graphqls");
//! }
//! use generated::query;
//!
//! struct Greeting;
//! #[resolver]
//! impl FieldResolver<query::Greeting> for Greeting {
//!     async fn resolve(&self, _: FieldContext<query::Greeting>) -> Result<Option<String>> {
//!         Ok(Some("Hello, World!".into()))
//!     }
//! }
//!
//! let tenant = Tenant::new(generated::SDL, tenant_module!("hello")?);
//! let cortenql = compose([tenant])?.build().await?;
//! let result = cortenql.execute(ExecutionInput::new("{ greeting }"), &SchemaId::Base).await?;
//! ```
//!
//! # Main entry points
//!
//! - [`Cortenql`]: the service. [`Cortenql::builder`](StandardViaduct::builder) takes a [`SchemaConfiguration`] and the
//!   modules, and `build()` validates both.
//! - [`Viaduct`]: the trait with `execute` and `reactive_execute`. A request is an [`ExecutionInput`] and the
//!   [`SchemaId`] of the schema it runs against.
//! - [`ScopeConfig`]: a schema for clients that has only some scopes of the full schema.
//! - [`schema!`]: generates the types of schema files at compile time, with their text as `SDL`.
//! - [`Tenant`] and [`compose`]: a tenant with its schema and its resolvers, and the service made of the
//!   tenants that a host selects. For types that tenants share, one crate generates the schema and the host
//!   uses the builder directly.
//! - [`TenantModule`], [`tenant_module!`], [`Services`] and [`load_modules`]: the resolvers of a tenant and
//!   what they share.
//! - [`FieldResolver`](prelude::FieldResolver), [`BatchFieldResolver`](prelude::BatchFieldResolver),
//!   [`NodeResolver`](prelude::NodeResolver) and [`BatchNodeResolver`](prelude::BatchNodeResolver): the traits
//!   that resolvers implement, with [`Requirements`](prelude::Requirements) for the fields they need first.
//! - [`FieldContext`](prelude::FieldContext) and [`NodeContext`](prelude::NodeContext): what a resolver gets.
//! - [`GlobalID`](prelude::GlobalID) and [`ConnectionBuilder`](prelude::ConnectionBuilder): IDs of nodes, and
//!   lists with pages.
//! - [`Throwable`] and [`Result`]: the error of every fallible call. A failed resolver fails its field, not
//!   the request.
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

pub use cortenql_engine::runtime::mat::MatSettings;
pub use cortenql_macros::schema;
pub use cortenql_service::api::execution_input::ExecutionInput;
pub use cortenql_service::api::schema_id::SchemaId;
pub use cortenql_service::api::viaduct::Viaduct;
pub use cortenql_service::graphiql_html::{graphiql_html, graphiql_resource, GraphiQLHtmlConfig};
pub use cortenql_service::schema_configuration::{SchemaConfiguration, ScopeConfig};
pub use cortenql_service::standard_viaduct::StandardViaduct;
pub use cortenql_tenant_api::{Result, Throwable};
pub use cortenql_tenant_runtime::registration::Services;
/// Registers a resolver, so that [`tenant_module!`] finds it.
pub use cortenql_tenant_runtime::resolver;
pub use cortenql_tenant_runtime::tenant_module;
pub use cortenql_tenant_runtime::tenant_module::{load_modules, TenantModule};
pub use tenant::{compose, Tenant};

/// The service that executes operations, under the name of this project. [`StandardViaduct`] is what upstream calls
/// it; both are the same type.
pub type Cortenql = StandardViaduct;

/// What most services and resolvers need: `use cortenql::prelude::*;`
pub mod prelude {
    pub use cortenql_tenant_api::connection::{ConnectionBuilder, OffsetCursor, DEFAULT_PAGE_SIZE};
    pub use cortenql_tenant_api::context::Context;
    pub use cortenql_tenant_api::global_id::GlobalID;
    pub use cortenql_tenant_api::input::{ConnectionArguments, NoArguments};
    pub use cortenql_tenant_api::resolver::{
        BatchFieldResolver, BatchNodeResolver, FieldResolver, NodeResolver, NodeResults, Requirements, Variable,
        VariablesProvider,
    };
    pub use cortenql_tenant_api::resolver_context::{FieldContext, NodeContext, VariablesContext};
    pub use cortenql_tenant_api::scalars::BackingData;
    pub use cortenql_tenant_api::variables::Variables;

    pub use crate::{
        compose, load_modules, resolver, tenant_module, Cortenql, ExecutionInput, MatSettings, Result,
        SchemaConfiguration, SchemaId, ScopeConfig, Services, StandardViaduct, Tenant, TenantModule, Throwable,
        Viaduct,
    };
}
