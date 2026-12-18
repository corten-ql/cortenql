use std::sync::Arc;

use futures_util::future::{ready, BoxFuture, FutureExt};

use super::{KeyTree, MatPath};
use crate::api::engine_execution_context::ExecutionHandle;
use crate::api::engine_object_data::EngineObjectData;
use crate::deferred::deferred::Outcome;
use crate::runtime::execution::object_engine_result::Key;

/// Fetches the data of an object for the selections that are asked for.
pub trait Mat: Send + Sync {
    /// The result covers everything that was fetched, even what was not asked for. It can also
    /// record that fetching these selections failed.
    fn materialize<'a>(
        &'a self,
        requested: &'a KeyTree,
        selection_handle: &'a Arc<dyn ExecutionHandle>,
    ) -> BoxFuture<'a, Outcome<MatResult>>;
}

/// Always gives null.
#[derive(Debug, Clone, Copy, Default)]
pub struct NullMat;
impl Mat for NullMat {
    fn materialize<'a>(
        &'a self,
        requested: &'a KeyTree,
        _: &'a Arc<dyn ExecutionHandle>,
    ) -> BoxFuture<'a, Outcome<MatResult>> {
        ready(Ok(MatResult::new(requested.clone(), Ok(None)))).boxed()
    }
}

/// The outcome of one materialization.
pub struct MatResult {
    /// The selections that this result is for.
    pub coverage: KeyTree,
    /// The object, or `None` if it is null.
    pub source: Outcome<Option<Arc<dyn EngineObjectData>>>,
    /// Finds out what the object has beyond `coverage`. This goes through all its data, so it is
    /// only used for a read that `coverage` does not include.
    pub returned_coverage: Option<Box<dyn Fn() -> BoxFuture<'static, Outcome<KeyTree>> + Send + Sync>>,
    /// Starts work that reads this result. Called once, after the result was recorded.
    pub launch_after_record: Option<Box<dyn FnOnce() + Send + Sync>>,
}
impl MatResult {
    pub fn new(coverage: KeyTree, source: Outcome<Option<Arc<dyn EngineObjectData>>>) -> Self {
        Self { coverage, source, returned_coverage: None, launch_after_record: None }
    }
}

/// The materializations of one object, and with it of the objects below it. Readers do not need to
/// know which of them supplied a field.
pub trait MatLedger: Send + Sync {
    /// Materializes what is still missing of these selections.
    fn ensure_coverage<'a>(
        &'a self,
        requested: &'a KeyTree,
        selection_handle: &'a Arc<dyn ExecutionHandle>,
    ) -> BoxFuture<'a, Outcome<()>>;

    /// Finds the object at `path` in a materialization that includes the field. Fails if that
    /// materialization failed.
    fn resolve_source<'a>(&'a self, path: &'a MatPath, key: &'a Key) -> BoxFuture<'a, Outcome<LedgerSource>>;

    /// `None` if [`resolve_source`](Self::resolve_source) has to be used, because it must wait.
    fn resolve_source_if_ready(&self, _path: &MatPath, _key: &Key) -> Outcome<Option<LedgerSource>> {
        Ok(None)
    }

    /// The selections of the object at `path` in all materializations together.
    fn subtree_at<'a>(&'a self, path: &'a MatPath) -> BoxFuture<'a, Outcome<KeyTree>>;

    /// Whether these selections are known to be materialized. If this is false they may still be,
    /// which only [`ensure_coverage`](Self::ensure_coverage) finds out.
    fn covers(&self, _requested: &KeyTree) -> bool {
        false
    }
}

/// Where to read a field. Kotlin: `MatLedger.Source`.
#[derive(Clone)]
pub enum LedgerSource {
    /// `None` if an object on the path is null.
    Resolved(Option<Arc<dyn EngineObjectData>>),
    /// The materialization lacks a field on the path, as opposed to having null for it.
    Missing,
}
