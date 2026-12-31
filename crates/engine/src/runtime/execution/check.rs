//! Runs the access checks of fields and types.
//!
//! A check starts when somebody asks for what it guards, unless that is another check. Its result is kept next to the
//! value, see `object::Cell`.
use std::sync::Arc;

use cortenql_errors::error::Error;
use cortenql_errors::types::result_of_module_call_async;
use futures_util::future::try_join_all;

use crate::api::checker_executor::CheckerType;
use crate::api::checker_result::CheckerResult;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::runtime::execution::demand::PlannedCheck;
use crate::runtime::execution::object::{CheckSlot, FieldValue, Resolved};
use crate::runtime::execution::read::Reader;
use crate::runtime::execution::requirement::RequiringPlace;
use crate::runtime::value::Outcome;

/// A check that somebody wants to know the result of.
pub struct CheckToStart {
    planned: Arc<PlannedCheck>,
    place: RequiringPlace,
    checker_type: CheckerType,
    slot: Arc<CheckSlot>,
}
impl CheckToStart {
    /// The result goes into `slot`.
    pub fn new(
        planned: &Arc<PlannedCheck>,
        place: RequiringPlace,
        checker_type: CheckerType,
        slot: Arc<CheckSlot>,
    ) -> Self {
        Self { planned: planned.clone(), place, checker_type, slot }
    }
    /// Starts it in the background.
    pub fn start(self) {
        let Ok(place) = self.place.context.require_place() else { return };
        let scope = place.operation.scope.clone();
        scope.begin(async move {
            let result = self.run().await;
            let _ = self.slot.set(result);
        });
    }

    /// Reads all that the check requires, and then calls it. An `Err` is a failure to run it, and denies access too. A
    /// panic of the check is such a failure.
    async fn run(&self) -> Outcome<CheckerResult> {
        let Self { planned, place, .. } = self;
        let read = planned.required.iter().map(|(name, required)| async move {
            let message = "missing from checker RSS";
            let data = match required {
                Some(required) => required.read(place, message).await?,
                None => Reader::empty(place.object.object_type(), message),
            };
            Ok::<_, Error>((name.clone(), data))
        });
        let object_data = try_join_all(read).await?.into_iter().collect();
        let context: Arc<dyn EngineExecutionContext> = Arc::new(place.context.clone());
        let executor = &planned.dispatcher.executor;
        // The inner block also covers a checker that panics before it returns its future.
        result_of_module_call_async(async {
            executor.execute(&place.arguments, &object_data, &context, self.checker_type).await
        })
        .await
    }
}

/// The result of the check of a field, or `None` for an item of a list, together with that of the type of the value.
pub async fn combined(check: Option<CheckerResult>, value: &Outcome<FieldValue>) -> Outcome<CheckerResult> {
    let of_type = match value {
        Ok(FieldValue { resolved: Resolved::Object(object), .. }) => object.check().await?,
        _ => None,
    };
    Ok(match (check, of_type) {
        (Some(check), Some(of_type)) => of_type.combine(&check),
        (check, of_type) => check.or(of_type).unwrap_or(CheckerResult::Success),
    })
}
