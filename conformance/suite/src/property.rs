//! Runs a property: first the corpus, then generated cases, and at the end the check that they were interesting.
use std::collections::BTreeSet;
use std::env;
use std::fmt::Display;
use std::sync::{Mutex, OnceLock};

use cortenql_conformance_model::case::{Case, OperationSpec, Requirement};
use cortenql_conformance_model::coverage::Coverage;
use cortenql_conformance_model::gen::exclusion::shows;
use cortenql_conformance_model::gen::{Cases, GenConfig};
use cortenql_conformance_model::normalize::{self, Observed};
use cortenql_conformance_model::reference::{self, Response};
use cortenql_conformance_model::validity;
use proptest::prelude::{any, Strategy};
use proptest::test_runner::{Config, RngSeed, TestCaseError, TestError, TestRunner};

use crate::corpus::{self, Known};
use crate::runtime::{self, on_one_thread, without_panic, Service, Subscription};

/// The number of cases of a property, unless `CONFORMANCE_CASES` has another one.
const CASES: u32 = 500;

/// The features that a case exercised, or how the engine's answer differs from the one of oracle A.
pub fn verdict(case: &Case) -> Result<BTreeSet<&'static str>, String> {
    // A stack overflow ends the process at once, and then this file has the case.
    if let Ok(path) = env::var("CONFORMANCE_LAST") {
        std::fs::write(path, case.to_json()).expect("the file can be written");
    }
    if case.is_subscription() {
        return verdict_of_subscription(case);
    }
    let expected = reference::execute(case);
    if expected.is_too_large() {
        return Ok(BTreeSet::from(["too_large"]));
    }
    let observed = runtime::run(case).map_err(|problem| problem.to_string())?;
    normalize::compare(&expected, &observed)?;
    Ok(expected.features.into_keys().collect())
}

/// The same for a subscription: how it starts, and the response to each event. A client that leaves after the first half
/// gets the same until then.
fn verdict_of_subscription(case: &Case) -> Result<BTreeSet<&'static str>, String> {
    let expected = reference::subscribe(case);
    let responses = expected.as_ref().map_or_else(|refused| std::slice::from_ref(&**refused), |it| &it.responses[..]);
    if responses.iter().any(Response::is_too_large) {
        return Ok(BTreeSet::from(["too_large"]));
    }
    let mut features: BTreeSet<_> = responses.iter().flat_map(|response| response.features.keys().copied()).collect();
    for count in [usize::MAX, case.events.len() / 2] {
        let run = || on_one_thread(async { Service::new(case)?.subscribe(case, count).await });
        let observed = without_panic(case, run).and_then(|result| result).map_err(|problem| problem.to_string())?;
        match (&expected, observed) {
            (Err(expected), Subscription::Refused(observed)) => {
                normalize::compare(expected, &observed)?;
                features.insert("subscription.refused");
            }
            (Ok(expected), Subscription::Started { start, responses }) => {
                let calls = Response { calls: expected.start.clone(), ..Response::default() };
                normalize::compare(&calls, &Observed { journal: start, ..Observed::default() })
                    .map_err(|problem| format!("at the start: {problem}"))?;
                let (count, given) = (expected.responses.len().min(count), responses.len());
                if given != count {
                    return Err(format!("{given} events have a response and not {count}"));
                }
                for (number, (expected, observed)) in expected.responses.iter().zip(&responses).enumerate() {
                    normalize::compare(expected, observed).map_err(|problem| format!("event {number}: {problem}"))?;
                }
                features.insert("subscription.started");
                features.extend((count > 1).then_some("subscription.several_events"));
                features.extend((expected.responses.len() < case.events.len()).then_some("subscription.ends_early"));
            }
            (expected, observed) => return Err(format!("expected: {expected:?}\nobserved: {observed:?}")),
        }
    }
    Ok(features)
}

/// Checks that the engine agrees with oracle A on the cases of a generator.
///
/// `required` has the features that make the property worth its name, and how many percent of the cases must have
/// exercised each of them. The seed is fixed unless `CONFORMANCE_SEED` has another one, so a run is repeatable and
/// a larger search is asked for explicitly.
pub fn check(name: &str, config: GenConfig, required: &[(&str, usize)]) {
    static REPLAYED: OnceLock<Result<(), String>> = OnceLock::new();
    if let Err(problems) = REPLAYED.get_or_init(corpus::replay) {
        panic!("the corpus is not as expected:\n{problems}");
    }
    let hint = |case: &Case| {
        let path = corpus::save(name, case);
        let file = path.file_name().expect("it is a file").to_string_lossy();
        format!(
            "The case is in {}. Replay it with\n  \
             CONFORMANCE_CASE={file} cargo test -p cortenql_conformance --test spec replay -- --nocapture",
            path.display(),
        )
    };
    check_by(name, config, required, |case, _| verdict(case), hint);
}

/// Checks something else about the cases of a generator. `judge` also gets a number for decisions of its own, which
/// stays the same while the case is shrunk. `hint` is added to the message about a case that fails.
pub fn check_by<F: IntoIterator<Item = &'static str>>(
    name: &str,
    mut config: GenConfig,
    required: &[(&str, usize)],
    judge: impl Fn(&Case, u64) -> Result<F, String>,
    hint: impl Fn(&Case) -> String,
) {
    assert!(!required.is_empty(), "{name} does not say what it covers");
    config.excluded = Known::load().excluded();
    let cases = number("CONFORMANCE_CASES").map_or(CASES, |cases| cases as u32);
    let seed = number("CONFORMANCE_SEED").unwrap_or(0);
    // Properties with the same seed must not see the same cases.
    let salt = name.bytes().fold(0u64, |salt, byte| salt.wrapping_mul(31).wrapping_add(byte.into()));
    let mut runner = TestRunner::new(Config {
        cases,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ salt),
        max_shrink_iters: 20_000,
        // Each step can wait seconds for a leak.
        max_shrink_time: 120_000,
        ..Config::default()
    });
    let coverage = Mutex::new(Coverage::default());
    let excluded = config.excluded.clone();
    let result = runner.run(&(Cases(config), any::<u64>().no_shrink()), |(case, number)| {
        if excluded.iter().any(|feature| shows(&case, feature)) {
            return Ok(());
        }
        let features = judge(&case, number).map_err(TestCaseError::fail)?;
        coverage.lock().expect("nothing panics while it has the lock").add(features);
        Ok(())
    });
    match result {
        Ok(()) => {}
        Err(TestError::Abort(reason)) => panic!("{name} gave up: {reason}"),
        Err(TestError::Fail(reason, (case, _))) => {
            if let Err(problem) = validity::check(&case) {
                panic!("{name}: the generator made a case that is not valid: {problem}");
            }
            panic!(
                "{name} fails with CONFORMANCE_SEED={seed} CONFORMANCE_CASES={cases}\n{}\n{reason}\n{}",
                describe(&case),
                hint(&case)
            );
        }
    }
    let coverage = coverage.into_inner().expect("nothing panicked");
    println!("{name}: {coverage}");
    if let Err(missing) = coverage.check(required) {
        panic!("{name}: {missing}");
    }
}
fn number(variable: &str) -> Option<u64> {
    let text = env::var(variable).ok()?;
    Some(text.parse().unwrap_or_else(|_| panic!("{variable}={text} is not a number")))
}

fn how(is_batching: bool, is_selective: bool) -> &'static str {
    match (is_batching, is_selective) {
        (false, false) => "",
        (true, false) => " in batches",
        (false, true) => " selectively",
        (true, true) => " in batches, selectively",
    }
}
fn requirement(requires: &Requirement, line: &mut impl FnMut(&str, &dyn Display)) {
    for (on, selections) in [("its object", &requires.object), ("Query", &requires.query)] {
        if !selections.is_empty() {
            line("  requires", &format!("on {on}\n{}", OperationSpec::print(selections).trim_end()));
        }
    }
    for variable in &requires.variables {
        line("  with", &format!("${}: {} from {:?}", variable.name, variable.ty, variable.from));
    }
}

/// The case as a person reads it.
pub fn describe(case: &Case) -> String {
    let mut text = case.schema.to_sdl() + &case.operation.to_document();
    let mut line = |label: &str, value: &dyn Display| text += &format!("{label}: {value}\n");
    for object in &case.world.objects {
        let fields: Vec<_> = object.fields.iter().map(|(name, value)| format!("{name}={value:?}")).collect();
        line("object", &format!("{} {}", object.id, fields.join(" ")));
    }
    for resolver in &case.resolvers {
        let batching = how(resolver.is_batching, resolver.is_selective);
        line("resolver", &format!("{} {:?} {:?}{batching}", resolver.coordinate, resolver.result, resolver.timing));
        requirement(&resolver.requires, &mut line);
    }
    for node in &case.nodes {
        let batching = how(node.is_batching, node.is_selective);
        line("node", &format!("{} without {:?} {:?}{batching}", node.type_name, node.missing, node.timing));
    }
    for checker in &case.checkers {
        let clients = if checker.is_for_clients_only { " but not to resolvers" } else { "" };
        line("checker", &format!("{} denies {:?}{clients} {:?}", checker.on, checker.denies, checker.timing));
        requirement(&checker.requires, &mut line);
    }
    for event in &case.events {
        line("event", &format!("{:?} {:?} {:?}", event.value, event.result, event.timing));
    }
    for data in &case.data {
        line("data", &format!("{}.{} {:?} {:?}", data.object, data.field, data.result, data.timing));
    }
    if let Some(name) = &case.operation.operation_name {
        line("operationName", name);
    }
    line("variables", &serde_json::Value::Object(case.variables.clone()));
    text
}
