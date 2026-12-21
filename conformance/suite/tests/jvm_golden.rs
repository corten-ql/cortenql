//! Oracle D of `docs/test-system-design.md`: the Kotlin engine. `golden/engine.sh` asked it all stored cases and some
//! generated ones. Here the whole response is compared, also the order of keys, messages, places and extensions. Upstream
//! only sorts errors in a later layer, so their order is not compared. Rust has no packages of Java classes.
use std::collections::BTreeSet;
use std::fs;

use apollo_compiler::ast::Document;
use cortenql_conformance::adapter;
use cortenql_conformance::corpus::{directory, load, Known};
use cortenql_conformance::runtime::{on_one_thread, without_panic, Service};
use cortenql_conformance_model::case::{Case, OperationSpec, Requirement};
use cortenql_conformance_model::gen::{mutation, Draw, GenConfig};
use cortenql_conformance_model::normalize::Event;
use cortenql_conformance_model::scalars::canonical;
use serde_json::{json, Value as JsonValue};

/// The cases for the Kotlin engine, by name.
fn cases() -> Vec<(String, Case)> {
    let files =
        fs::read_dir(directory("corpus")).expect("the directory exists").map(|entry| entry.expect("it can be read"));
    let files = files.map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|it| it == "json"));
    let name = |path: &std::path::Path| path.file_stem().expect("it is a file").to_string_lossy().into_owned();
    let mut cases: Vec<_> = files.map(|path| (name(&path), load(&path))).collect();
    cases.sort_by(|(a, _), (b, _)| a.cmp(b));
    let spec = GenConfig { excluded: Known::load().excluded(), ..GenConfig::default() };
    let checked = GenConfig {
        undeclared_field_resolver_weight: 0.35,
        requirement_weight: 0.7,
        batching_weight: 0.4,
        node_weight: 0.3,
        checker_weight: 0.2,
        reference_weight: 0.3,
        ..spec.clone()
    };
    let selective = GenConfig { selective_weight: 0.6, ..checked.clone() };
    for (name, config) in [("spec", spec), ("viaduct", checked), ("selective", selective)] {
        cases.extend((0..60).map(|seed| (format!("{name}-{seed}"), config.generate(seed))));
    }
    // These are mostly wrong, so they are about the messages of validation.
    for seed in 0..200 {
        let mut case = GenConfig { excluded: Known::load().excluded(), ..GenConfig::default() }.generate(1_000 + seed);
        let mut document = Document::parse(case.operation.to_document(), "case").expect("the case is valid");
        mutation::mutate(&mut document, &case.schema, &mut Draw::new(seed));
        let operation_name = case.operation.operation_name.take();
        case.operation = OperationSpec { operation_name, ..OperationSpec::from_ast(&document) };
        cases.push((format!("mistake-{seed}"), case));
    }
    cases
}
/// The case with everything as text that the Kotlin side would have to print.
fn request(name: &str, case: &Case) -> String {
    let texts = |requires: &Requirement| {
        let text = |selections: &[_]| (!selections.is_empty()).then(|| OperationSpec::print(selections));
        let texts = [("object", text(&requires.object)), ("query", text(&requires.query))];
        JsonValue::Object(texts.into_iter().filter_map(|(key, text)| Some((key.to_owned(), text?.into()))).collect())
    };
    let resolvers = case.resolvers.iter().map(|spec| (spec.coordinate.clone(), texts(&spec.requires)));
    let checkers = case.checkers.iter().map(|spec| (format!("check {}", spec.on), texts(&spec.requires)));
    let required = JsonValue::Object(resolvers.chain(checkers).collect());
    let (name, sdl, document) = (json!(name), json!(adapter::sdl(case)), json!(case.operation.to_document()));
    let case = serde_json::to_string(case).expect("a case is JSON");
    // The case comes last, so that it can be copied as it is.
    format!(r#"{{"name":{name},"sdl":{sdl},"document":{document},"required":{required},"case":{case}}}"#)
}

fn answer(case: &Case) -> JsonValue {
    let answer = without_panic(case, || on_one_thread(async { Service::new(case)?.response(case).await }));
    let (response, events) = match answer.and_then(|answer| answer) {
        Ok(answer) => answer,
        Err(problem) => return json!({ "problem": problem.to_string() }),
    };
    let calls = events.iter().filter_map(|event| match event {
        Event::Start { coordinate, arguments, .. } => {
            Some(format!("{coordinate}{}", canonical(&arguments.clone().into())))
        }
        Event::End { .. } => None,
    });
    json!({ "response": response, "calls": calls.collect::<BTreeSet<_>>() })
}

/// The packages of classes that are left out, since the port has none.
const PACKAGES: [&str; 3] = ["java.", "viaduct.", "graphql."];

/// The answer with sorted errors, with classes without their packages, and with only the kind of what is no response.
fn normal(mut answer: JsonValue) -> JsonValue {
    let problem = answer["problem"].as_str().unwrap_or_default();
    if answer.get("hangs").is_some() || problem.starts_with("the engine does not answer") {
        return json!("hangs");
    }
    if answer.get("failure").is_some() || problem.starts_with("the engine gives no response") {
        return json!("no response");
    }
    if let Some(errors) = answer["response"]["errors"].as_array_mut() {
        for error in &mut *errors {
            for text in ["/message", "/extensions/fullyQualifiedErrorClass"] {
                let Some(JsonValue::String(text)) = error.pointer_mut(text) else { continue };
                let words = text.split(' ').map(|word| match word.rsplit_once('.') {
                    Some((package, class)) if PACKAGES.iter().any(|it| package.starts_with(it)) => class,
                    _ => word,
                });
                *text = words.collect::<Vec<_>>().join(" ");
            }
        }
        errors.sort_by_key(canonical);
    }
    answer
}
/// All keys in the order in which they are written.
fn keys(value: &JsonValue) -> Vec<&str> {
    match value {
        JsonValue::Object(fields) => {
            fields.iter().flat_map(|(key, value)| std::iter::once(key.as_str()).chain(keys(value))).collect()
        }
        JsonValue::Array(items) => items.iter().flat_map(keys).collect(),
        _ => Vec::new(),
    }
}

#[test]
fn the_kotlin_engine_answers_the_same() {
    if let Ok(path) = std::env::var("CONFORMANCE_REQUESTS") {
        let requests: String = cases().iter().map(|(name, case)| request(name, case) + "\n").collect();
        fs::write(path, requests).expect("the file can be written");
        return;
    }
    let goldens = fs::read_to_string(directory("golden").join("engine.jsonl")).expect("golden/engine.sh wrote it");
    let mut failures = Vec::new();
    for line in goldens.lines() {
        let golden: JsonValue = serde_json::from_str(line).expect("it is JSON");
        let case: Case = serde_json::from_value(golden["case"].clone()).expect("it is a case");
        let (expected, actual) = (normal(golden["answer"].clone()), normal(answer(&case)));
        let is_in_order = keys(&expected["response"]["data"]) == keys(&actual["response"]["data"]);
        if canonical(&expected) != canonical(&actual) || !is_in_order {
            let name = golden["name"].as_str().expect("it has a name").to_owned();
            failures.push((name, format!("\n  kotlin {expected}\n  rust   {actual}")));
        }
    }
    Known::load().compare("jvm: ", &failures);
}
