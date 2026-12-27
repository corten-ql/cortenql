//! Finds access checks and root fields that wait for each other through references.
//!
//! A reference to a root field gives the object only after its access check. That check, or the root field, can require
//! a field with another reference, and so on. If one of them leads back to an object that is still on its way, none of
//! them would ever finish. So it is noted what waits for what, and a reference that would close such a circle is an
//! error.
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::runtime::execution::field_helpers::{illegal_state, result_key};
use crate::runtime::execution::object_engine_result::Key;
use crate::runtime::execution::parameters::{ChildQueryPlanTarget, ExecutionOrigin, ExecutionParameters};
use crate::runtime::value::Outcome;

/// A part of the result of a field that others can wait for.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Awaited {
    /// The address of the object that the field is in. It stays there as long as something waits.
    object: usize,
    key: Key,
    part: Part,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Part {
    Value,
    Check {
        /// Whether the check needs the object, and not only the field.
        of_object: bool,
    },
}
impl Awaited {
    fn of(field: &ExecutionParameters, part: Part) -> Outcome<Self> {
        let object = field.current_object_engine_result.address();
        Ok(Self { object, key: result_key(field, field.field()?)?, part })
    }
    /// The value of the field that the parameters are for.
    pub fn value(field: &ExecutionParameters) -> Outcome<Self> {
        Self::of(field, Part::Value)
    }
    /// The access check of the field that the parameters are for.
    pub fn check(field: &ExecutionParameters) -> Outcome<Self> {
        // Fails for a leaf, which has no object to check.
        let types = field.schema().rels().possible_object_types(field.step_info.ty.inner_named_type());
        let is_checked = |name| field.request.dispatcher_registry.type_checker(name).is_some();
        let of_object = types.is_ok_and(|types| types.iter().any(|name| is_checked(name)));
        Self::of(field, Part::Check { of_object })
    }
    /// The root field of a reference that requires what is executed at `place`, with its check. Empty if there is none.
    pub fn reference_around(place: &Arc<ExecutionParameters>) -> Outcome<Vec<Self>> {
        use ChildQueryPlanTarget::{ExplicitObjectResult, IsolatedRootResults};
        let (mut place, mut field) = (place, None);
        loop {
            place = match &place.origin {
                ExecutionOrigin::Field(parent) => {
                    field = Some(place);
                    parent
                }
                ExecutionOrigin::ObjectTraversal(parent) => parent,
                ExecutionOrigin::ChildQueryPlan(_, ExplicitObjectResult(_)) => {
                    return field.map_or(Ok(vec![]), |field| Ok(vec![Self::value(field)?, Self::check(field)?]));
                }
                // The results of a query that a resolver runs are not shared with anybody.
                ExecutionOrigin::Root | ExecutionOrigin::ChildQueryPlan(_, IsolatedRootResults { .. }) => {
                    return Ok(vec![])
                }
                // What a check requires is the matter of `checks_around`.
                ExecutionOrigin::ChildQueryPlan(..) if place.plan.query_plan.is_for_checker => return Ok(vec![]),
                ExecutionOrigin::ChildQueryPlan(parent, _) => parent,
            };
        }
    }
    /// The access checks that require what is executed at `place`.
    pub fn checks_around(place: &Arc<ExecutionParameters>) -> Outcome<Vec<Self>> {
        let (mut place, mut checks) = (place, Vec::new());
        loop {
            place = match &place.origin {
                ExecutionOrigin::Root => return Ok(checks),
                ExecutionOrigin::Field(parent) | ExecutionOrigin::ObjectTraversal(parent) => parent,
                ExecutionOrigin::ChildQueryPlan(parent, _) => {
                    if place.plan.query_plan.is_for_checker {
                        checks.push(Self::check(parent)?);
                    }
                    parent
                }
            };
        }
    }
}

/// What waits for what in a request, as far as references to root fields are concerned.
#[derive(Default)]
pub struct CheckWaits(Mutex<HashMap<Awaited, Vec<Awaited>>>);

/// Some that wait. They stop to do so when this is dropped.
pub struct Waiting {
    waits: Arc<CheckWaits>,
    waiting: Vec<Awaited>,
    target: Awaited,
}

impl CheckWaits {
    /// Notes that all of `waiting` wait for `target`. Fails if that waits for one of them, directly or through others.
    pub fn wait(self: &Arc<Self>, waiting: Vec<Awaited>, target: Awaited) -> Outcome<Waiting> {
        // The lock is held for both steps, so that two cannot close a circle at the same time.
        let mut waits = self.lock();
        let (mut open, mut seen) = (vec![target.clone()], HashSet::new());
        while let Some(next) = open.pop() {
            if waiting.contains(&next) {
                let message =
                    "A reference leads to itself: a field or an access check needs an object that is only there after the \
                     same check or field";
                return Err(illegal_state(message));
            }
            if !seen.contains(&next) {
                open.extend(waits.get(&next).into_iter().flatten().cloned());
                if let Part::Check { of_object: true } = next.part {
                    open.push(Awaited { part: Part::Value, ..next.clone() });
                }
                seen.insert(next);
            }
        }
        for one in &waiting {
            waits.entry(one.clone()).or_default().push(target.clone());
        }
        Ok(Waiting { waits: self.clone(), waiting, target })
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Awaited, Vec<Awaited>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        let mut waits = self.waits.lock();
        for one in &self.waiting {
            let Some(targets) = waits.get_mut(one) else { continue };
            if let Some(at) = targets.iter().position(|target| *target == self.target) {
                targets.swap_remove(at);
            }
            if targets.is_empty() {
                waits.remove(one);
            }
        }
    }
}
