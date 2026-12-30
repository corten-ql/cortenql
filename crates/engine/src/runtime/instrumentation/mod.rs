//! The places where the engine calls the code of a service. Upstream: `ViaductModernGJInstrumentation`.
//!
//! [`Instrumentation`] has one hook around a request, one around its operation, and one around each call of a resolver.
//! A hook gets the call that the engine is about to make and returns the call that is made instead. It can do something
//! before and after, change the result, fail, or not make the call at all.
//!
//! [`chained::ChainedInstrumentation`] combines several, and `tagged_metric` is one that records timings.
pub mod chained;
pub(crate) mod tagged_metric;

use std::sync::Arc;

use apollo_compiler::ast::OperationType;
use futures_util::future::BoxFuture;

use crate::api::coordinate::CoordinateRef;
use crate::api::engine_value::EngineValue;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::result_path::ResultPath;
use crate::api::ExecutionInput;
use crate::runtime::value::Outcome;

/// A call that the engine is about to make. Nothing happens until it is awaited, and if it is dropped, it stops.
pub type Call<'a, T> = BoxFuture<'a, Outcome<T>>;

/// Executes a request with the input that it gets.
pub type ExecuteRequest<'a> = Box<dyn FnOnce(ExecutionInput) -> Call<'a, EngineExecutionResult> + Send + 'a>;

/// The operation that is executed.
#[derive(Debug, Clone, Copy)]
pub struct OperationCall<'a> {
    /// The name in the document, if it has one.
    pub name: Option<&'a str>,
    /// Whether it is a query, a mutation or a subscription.
    pub operation_type: OperationType,
}

/// The resolver that is called.
#[derive(Debug, Clone, Copy)]
pub struct ResolverCall<'a> {
    /// Its name and module, and whether it resolves a field or a node.
    pub metadata: &'a ResolverMetadata,
    /// The field that the resolver is for. `None` for a node resolver.
    pub coordinate: Option<CoordinateRef<'a>>,
    /// Where the value goes in the response. `None` for a node resolver.
    pub path: Option<&'a ResultPath>,
    /// The name of the operation, if it has one.
    pub operation_name: Option<&'a str>,
}

/// The hooks of a service. By default, each makes the call as it is.
pub trait Instrumentation: Send + Sync {
    /// Whether this does nothing.
    fn is_none(&self) -> bool {
        false
    }
    /// The instrumentation for a request, if it is another one than this. Upstream keeps the state of
    /// a request apart. Here, an instrumentation with state is created for each request.
    fn for_request(&self, _input: &ExecutionInput) -> Outcome<Option<Arc<dyn Instrumentation>>> {
        Ok(None)
    }
    /// A request is executed, from its text to its result. It can get another input.
    ///
    /// Each event of a subscription is a request of its own, after the one that starts it. It has the input that the
    /// start was executed with, but its text and its variables are not read again.
    fn around_request<'a>(
        &'a self,
        input: ExecutionInput,
        execute: ExecuteRequest<'a>,
    ) -> Call<'a, EngineExecutionResult> {
        execute(input)
    }
    /// The operation of a valid request is executed. If parts of the result are deferred, this ends with the first one.
    fn around_operation<'a>(
        &'a self,
        _operation: OperationCall<'a>,
        call: Call<'a, ExecutionResult>,
    ) -> Call<'a, ExecutionResult> {
        call
    }
    /// A resolver is called for one object, or for one node. Other objects of a batch have calls of their own.
    ///
    /// The value of a node resolver is an object, and has to stay one.
    fn around_resolver<'a>(
        &'a self,
        _resolver: ResolverCall<'a>,
        call: Call<'a, EngineValue>,
    ) -> Call<'a, EngineValue> {
        call
    }
}

/// Does nothing.
pub struct NoInstrumentation;
impl Instrumentation for NoInstrumentation {
    fn is_none(&self) -> bool {
        true
    }
}
