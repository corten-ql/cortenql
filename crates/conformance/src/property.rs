//! Runs a property: first the corpus, then generated cases, and at the end the check that they were interesting.
use std::collections::BTreeSet;
use std::env;
use std::fmt::Display;
use std::sync::{Mutex, OnceLock};

use proptest::prelude::{any, Strategy};
use proptest::test_runner::{Config, RngSeed, TestCaseError, TestError, TestRunner};
use viaduct_conformance_model::case::Case;
use viaduct_conformance_model::coverage::Coverage;
use viaduct_conformance_model::gen::exclusion::shows;
use viaduct_conformance_model::gen::{Cases, GenConfig};
use viaduct_conformance_model::{normalize, reference, validity};

use crate::corpus::{self, Known};
use crate::runtime;

/// The number of cases of a property, unless `CONFORMANCE_CASES` has another one.
const CASES: u32 = 500;

/// The size of the largest cases that are executed, in decisions of oracle A. Nested lists of objects that refer to
/// each other can make a response of many megabytes, for which the engine needs minutes without optimization.
const LARGEST: usize = 20_000;

/// The features that a case exercised, or how the engine's answer differs from the one of oracle A.
pub fn verdict(case: &Case) -> Result<BTreeSet<&'static str>, String> {
    let expected = reference::execute(case);
    if expected.features.values().sum::<usize>() > LARGEST {
        return Ok(BTreeSet::from(["too_large"]));
    }
    let observed = runtime::run(case).map_err(|problem| problem.to_string())?;
    normalize::compare(&expected, &observed)?;
    Ok(expected.features.into_keys().collect())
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
             CONFORMANCE_CASE={file} cargo test -p viaduct_conformance --test spec replay -- --nocapture",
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

/// The case as a person reads it.
pub fn describe(case: &Case) -> String {
    let mut text = case.schema.to_sdl() + &case.operation.to_document();
    let mut line = |label: &str, value: &dyn Display| text += &format!("{label}: {value}\n");
    for object in &case.world.objects {
        let fields: Vec<_> = object.fields.iter().map(|(name, value)| format!("{name}={value:?}")).collect();
        line("object", &format!("{} {}", object.id, fields.join(" ")));
    }
    for resolver in &case.resolvers {
        line("resolver", &format!("{} {:?} {:?}", resolver.coordinate, resolver.result, resolver.timing));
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
