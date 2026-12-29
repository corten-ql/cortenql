//! The comparison of what the engine answered with what an oracle expects.
//!
//! The data has to be the same text, so the order of keys counts. Errors are compared by path and kind. Their
//! messages are not, since only the original engine can say what they should be.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value as JsonValue;

use crate::reference::{Call, ErrorKind, Path, Response};
use crate::scalars::canonical;

/// What the engine did with a case.
#[derive(Debug, Clone, Default)]
pub struct Observed {
    /// `None` if the response has no `data` entry.
    pub data: Option<JsonValue>,
    /// The errors of the response. An error without a path has the empty one.
    pub errors: Vec<(Path, ErrorKind)>,
    /// The messages of the errors, which are not compared but shown when something differs.
    pub messages: Vec<String>,
    /// What happened to the resolvers, in this order.
    pub journal: Vec<Event>,
}
/// The start or the end of a resolver call.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The call begins.
    Start {
        /// Tells the calls of a request apart.
        call: usize,
        /// `Type.field`
        coordinate: String,
        /// The arguments that the engine passed.
        arguments: serde_json::Map<String, JsonValue>,
    },
    /// The call returned, or it was dropped.
    End {
        /// The call that began earlier.
        call: usize,
    },
}

/// Says how the observed response differs from the expected one.
pub fn compare(expected: &Response, observed: &Observed) -> Result<(), String> {
    compare_data(expected, observed)?;
    compare_errors(expected, observed)?;
    compare_calls(expected, observed)?;
    check_order_of_mutation(expected, observed)
}

/// The same for a response that was put together from parts. It has no order of keys, and parts of a mutation can be
/// resolved after the next field has begun.
pub fn compare_parts(expected: &Response, observed: &Observed) -> Result<(), String> {
    let data = |data: &Option<JsonValue>| data.as_ref().map(canonical);
    if data(&expected.data) != data(&observed.data) {
        // This one says what differs.
        compare_data(expected, observed)?;
    }
    compare_errors(expected, observed)?;
    compare_calls(expected, observed)
}
fn compare_data(expected: &Response, observed: &Observed) -> Result<(), String> {
    let print = |data: &Option<JsonValue>| data.as_ref().map_or("no data".to_owned(), JsonValue::to_string);
    let messages = &observed.messages;
    let (expected, observed) = (print(&expected.data), print(&observed.data));
    if expected != observed {
        return Err(format!("the data differs\n  expected: {expected}\n  observed: {observed}, {messages:?}"));
    }
    Ok(())
}

/// If a value is null because of one below it, the engine need not wait for the others below it. Their errors can
/// be missing, but there is at least one.
fn compare_errors(expected: &Response, observed: &Observed) -> Result<(), String> {
    let print = |(path, kind): &(Path, ErrorKind)| format!("{kind:?} at {:?}", path.to_string());
    let mut seen = BTreeSet::new();
    for error in &observed.errors {
        if !expected.errors.contains(error) {
            let expected: Vec<_> = expected.errors.iter().map(print).collect();
            return Err(format!("an unexpected error\n  expected: {expected:?}\n  observed: {}", print(error)));
        }
        if !seen.insert(error) {
            return Err(format!("an error twice\n  observed: {}", print(error)));
        }
    }
    let is_dropped = |path: &Path| expected.nulled.iter().any(|nulled| path.is_below(nulled));
    for error in expected.errors.iter().filter(|error| !seen.contains(error)) {
        if !is_dropped(&error.0) {
            return Err(format!("an error is missing\n  expected: {}", print(error)));
        }
    }
    for nulled in expected.nulled.iter().filter(|path| !is_dropped(path)) {
        if !observed.errors.iter().any(|(path, _)| path.is_below(nulled)) {
            return Err(format!("no error says why {:?} is null", nulled.to_string()));
        }
    }
    Ok(())
}

/// Every resolver is called once for each place in the response, with the right arguments. Calls below a place that
/// became null can be missing. Places can share a call, see [`Call::shared_for`].
fn compare_calls(expected: &Response, observed: &Observed) -> Result<(), String> {
    let key = |coordinate: &str, arguments: &serde_json::Map<String, JsonValue>| {
        format!("{coordinate} {}", canonical(&JsonValue::Object(arguments.clone())))
    };
    // How many calls are required, and how many are allowed.
    let mut counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut shared = BTreeSet::new();
    let is_kept = |path: &Path| !expected.nulled.iter().any(|nulled| path.is_below(nulled));
    for call in &expected.calls {
        let Call { paths, coordinate, arguments, is_optional, is_repeatable, shared_for, generation, .. } = call;
        let key = key(coordinate, arguments);
        let is_required = !is_optional && paths.iter().any(is_kept);
        // Of those that can share a call, only the first one is required.
        let is_first = !is_required || shared_for.is_none() || shared.insert((key.clone(), shared_for));
        let required = usize::from(is_required && is_first);
        let count = counts.entry(key).or_default();
        let is_node = !coordinate.contains('.') && !coordinate.starts_with("check ");
        if is_node {
            // A node is loaded at most once until a mutation makes the engine forget it. What nothing waits for can go
            // on during later mutations, so it is open in which of these times it is loaded.
            *count = (count.0.max(required), count.1.max(expected.generation - generation + 1));
        } else {
            *count = (count.0 + required, count.1.saturating_add(1));
        }
        if *is_repeatable {
            count.1 = usize::MAX;
        }
    }
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for event in &observed.journal {
        if let Event::Start { coordinate, arguments, .. } = event {
            *seen.entry(key(coordinate, arguments)).or_default() += 1;
        }
    }
    for (call, count) in &seen {
        let (_, allowed) = counts.get(call).copied().unwrap_or_default();
        if *count > allowed {
            return Err(format!("too many calls of {call}\n  expected: {allowed}\n  observed: {count}"));
        }
    }
    for (call, (required, _)) in &counts {
        let count = seen.get(call).copied().unwrap_or_default();
        if count < *required {
            return Err(format!("too few calls of {call}\n  expected: {required}\n  observed: {count}"));
        }
    }
    Ok(())
}

/// The fields of a mutation are executed in their order, and each one only after everything below the one before
/// it has finished.
fn check_order_of_mutation(expected: &Response, observed: &Observed) -> Result<(), String> {
    // The engine does not wait for what nothing needs, if that is a node or a required selection. See finding
    // 012. A node with a selective resolver can be loaded again for such a thing.
    let is_detached = |coordinate: &str, arguments: &serde_json::Map<String, JsonValue>| {
        let is_it = |call: &&Call| call.coordinate == coordinate && call.arguments == *arguments;
        expected.calls.iter().filter(is_it).any(|call| call.is_detached || call.is_repeatable)
    };
    let is_of_root = |coordinate: &str| coordinate.starts_with("Mutation.");
    let next = expected.calls.iter().filter(|call| !call.is_optional && is_of_root(&call.coordinate));
    let mut next = next.map(|call| call.coordinate.as_str());
    let mut running = BTreeSet::new();
    for event in &observed.journal {
        match event {
            Event::Start { call, coordinate, arguments } => {
                if is_of_root(coordinate) {
                    if !running.is_empty() {
                        return Err(format!("{coordinate} starts before the field before it has finished"));
                    }
                    let next = next.next();
                    if next != Some(coordinate.as_str()) {
                        return Err(format!("{coordinate} starts instead of {next:?}"));
                    }
                }
                if !is_detached(coordinate, arguments) {
                    running.insert(call);
                }
            }
            Event::End { call } => {
                running.remove(call);
            }
        }
    }
    Ok(())
}
