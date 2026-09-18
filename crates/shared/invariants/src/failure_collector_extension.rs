// Ported from core/shared/invariants/src/main/kotlin/viaduct/invariants/FailureCollectorExtension.kt
use std::future::Future;

use vd_shared_errors::throwable::{Throwable, ViaductException};

use crate::failure_collector::FailureCollector;
use crate::message_format::MessageSpec;

impl FailureCollector {
    /// [`FailureCollector::does_throw`] for an async body.
    pub async fn does_throw_suspend_version<T: ViaductException>(
        &mut self,
        message: impl MessageSpec,
        body: impl Future<Output = Result<(), Throwable>>,
    ) -> bool {
        let outcome = body.await;
        self.check_thrown::<T>(outcome, message)
    }
}
