//! One engine and many requests. Oracle A knows every answer, and
//! the runtime makes sure that nothing is left of a request.
use std::sync::Arc;
use std::time::Duration;

use apollo_compiler::ast::{Definition, Directive, Document, InlineFragment, OperationType, Selection};
use apollo_compiler::{Name, Node};
use cortenql_conformance::corpus::{self, Known};
use cortenql_conformance::property::check_by;
use cortenql_conformance::runtime::{on_one_thread, stopped, without_panic, NoAnswer, Service};
use cortenql_conformance_model::case::{Case, MUTATION};
use cortenql_conformance_model::gen::exclusion::shows;
use cortenql_conformance_model::gen::{self, Draw, GenConfig};
use cortenql_conformance_model::normalize::{compare, compare_parts};
use cortenql_conformance_model::reference;
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use cortenql_graphql::query_size::Measure;
use futures_util::future::join_all;

/// An operation with more fragments with `@defer` is refused, see `site/src/concepts/limits.md`.
const MAX_DEFERRED_FRAGMENTS: usize = 100;

fn config() -> GenConfig {
    GenConfig {
        undeclared_field_resolver_weight: 0.3,
        requirement_weight: 0.4,
        batching_weight: 0.4,
        node_weight: 0.3,
        checker_weight: 0.1,
        reference_weight: 0.2,
        selective_weight: 0.1,
        latency_weight: 0.5,
        ..GenConfig::default()
    }
}

/// The case, and the same with other variables where that cannot lead to a known finding.
fn variants(case: &Case, draw: &mut Draw) -> Vec<Case> {
    let excluded = Known::load().excluded();
    let definitions = case.operation.selected().map(|operation| &operation.variables[..]).unwrap_or_default();
    let mut variants = vec![case.clone()];
    for _ in 0..3 {
        let variables = gen::variables(&GenConfig::default(), &case.schema, definitions, draw);
        let other = Case { variables, ..case.clone() };
        let has_null = serde_json::to_string(&other.variables).expect("it is JSON").contains("null");
        let is_known = has_null || excluded.iter().any(|feature| shows(&other, feature));
        variants.push(if is_known { case.clone() } else { other });
    }
    variants
}
async fn judge_answer(service: &Service, case: &Case) -> Result<(), String> {
    let observed = service.answer(case, &case.operation.to_document()).await.map_err(|problem| problem.to_string())?;
    compare(&reference::execute(case), &observed)
}

/// An engine keeps plans, so each request is also sent again, with other variables, after one that was given up, and
/// while others run. Then the runtime is stopped in the middle of one.
#[test]
fn many_requests() {
    let judge = |case: &Case, number: u64| {
        let mut draw = Draw::new(number);
        let variants = variants(case, &mut draw);
        if variants.iter().any(|case| reference::execute(case).is_too_large()) {
            return Ok(vec!["too_large"]);
        }
        let mut features = vec!["answered"];
        if variants.iter().any(|other| other.variables != case.variables) {
            features.push("other_variables");
        }
        let most = 1 << draw.below(6);
        let polls = draw.below(most);
        let on_engine = |problem: NoAnswer| problem.to_string();
        let in_order = async {
            let service = Service::new(case)?;
            let document = case.operation.to_document();
            let first = service.answer(case, &document).await?;
            let is_stopped = service.cancel(case, polls).await?;
            let results = join_all(variants.iter().map(|case| judge_answer(&service, case))).await;
            // Nothing random, such as the order of a hash map, may be in the answer of another engine.
            let again = Service::new(case)?.answer(case, &document).await?;
            Ok((first, again, is_stopped, results))
        };
        let result = without_panic(case, || on_one_thread(in_order)).and_then(|result| result);
        let (first, again, is_stopped, results) = result.map_err(on_engine)?;
        without_panic(case, || stopped(case, polls)).and_then(|result| result).map_err(on_engine)?;
        compare(&reference::execute(case), &first)?;
        results.into_iter().collect::<Result<(), _>>().map_err(|problem| format!("after others: {problem}"))?;
        if (&first.data, &first.messages) != (&again.data, &again.messages) {
            return Err(format!("another engine answers differently:\n{first:?}\n{again:?}"));
        }
        features.extend(is_stopped.then_some("given_up"));
        if number.is_multiple_of(8) {
            features.push("threads");
            without_panic(case, || on_threads(case, variants))
                .map_err(on_engine)?
                .map_err(|problem| format!("on several threads: {problem}"))?;
        }
        Ok(features)
    };
    let required = [("answered", 90), ("given_up", 25), ("other_variables", 10), ("threads", 6)];
    check_by("many_requests", config(), &required, judge, |_| String::new());
}
fn threads() -> tokio::runtime::Runtime {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(3).enable_time().build();
    runtime.expect("a runtime can be created")
}
fn on_threads(case: &Case, variants: Vec<Case>) -> Result<(), String> {
    threads().block_on(async {
        let service = Arc::new(Service::new(case).map_err(|problem| problem.to_string())?);
        let requests = variants.into_iter().map(|case| {
            let service = service.clone();
            tokio::spawn(async move { judge_answer(&service, &case).await })
        });
        let results = join_all(requests.collect::<Vec<_>>()).await;
        results.into_iter().try_for_each(|result| result.expect("it does not panic"))
    })
}

/// The document with `@defer` in some places, and how many deferred fragments an operation of it has. At the root of a
/// mutation that is not allowed.
fn with_defer(case: &Case, draw: &mut Draw) -> (String, usize) {
    let mut document = Document::parse(case.operation.to_document(), "case").expect("the case is valid");
    let mut count = 0;
    for definition in &mut document.definitions {
        let (is_root, selections) = match definition {
            Definition::OperationDefinition(operation) => {
                let operation = operation.make_mut();
                (operation.operation_type == OperationType::Mutation, &mut operation.selection_set)
            }
            Definition::FragmentDefinition(fragment) => {
                let fragment = fragment.make_mut();
                (fragment.type_condition == MUTATION, &mut fragment.selection_set)
            }
            _ => continue,
        };
        defer(selections, is_root, &mut count, draw);
    }
    (document.to_string(), deferred_fragments(&document))
}
/// The most of one operation. A fragment counts wherever it is spread, so this can be more than what the text has.
fn deferred_fragments(document: &Document) -> usize {
    let fragments = FragmentDefinitions::of_document(document);
    let mut measure = Measure::new(&fragments);
    let operations = document.definitions.iter().filter_map(Definition::as_operation_definition);
    operations.map(|operation| measure.selections(&operation.selection_set).deferred_fragments).max().unwrap_or(0)
}
fn defer(selections: &mut [Selection], is_root: bool, count: &mut usize, draw: &mut Draw) {
    let directive = |chance: f64, count: &mut usize, draw: &mut Draw| {
        (!is_root && draw.chance(chance)).then(|| {
            *count += 1;
            let label = Node::new(apollo_compiler::ast::Argument {
                name: Name::new_static_unchecked("label"),
                value: Node::new(format!("d{count}").as_str().into()),
            });
            let arguments = if draw.chance(0.7) { vec![label] } else { Vec::new() };
            Node::new(Directive { name: Name::new_static_unchecked("defer"), arguments })
        })
    };
    for selection in selections {
        match selection {
            Selection::Field(field) => {
                let directive = directive(0.2, count, draw);
                defer(&mut field.make_mut().selection_set, false, count, draw);
                if let Some(directive) = directive {
                    let directives = [directive].into_iter().collect();
                    let selection_set = vec![Selection::Field(field.clone())];
                    let fragment = InlineFragment { type_condition: None, directives, selection_set };
                    *selection = Selection::InlineFragment(Node::new(fragment));
                }
            }
            Selection::FragmentSpread(spread) => {
                spread.make_mut().directives.extend(directive(0.4, count, draw));
            }
            Selection::InlineFragment(fragment) => {
                let fragment = fragment.make_mut();
                fragment.directives.extend(directive(0.4, count, draw));
                defer(&mut fragment.selection_set, is_root, count, draw);
            }
        }
    }
}

/// The parts of a deferred response are the whole one.
#[test]
fn deferred_parts() {
    let judge = |case: &Case, number: u64| {
        let mut draw = Draw::new(number);
        let expected = reference::execute(case);
        let (document, deferred_fragments) = with_defer(case, &mut draw);
        if expected.is_too_large() || !(1..=MAX_DEFERRED_FRAGMENTS).contains(&deferred_fragments) {
            return Ok(vec![]);
        }
        let payloads = draw.below(3);
        let result = without_panic(case, || {
            on_one_thread(async {
                let service = Service::new(case)?;
                let whole = service.deferred(case, &document, None).await?;
                service.deferred(case, &document, Some(payloads)).await?;
                Ok(whole)
            })
        });
        let result = result.and_then(|result| result);
        let (observed, parts) = result.map_err(|problem| format!("{problem}\n{document}"))?;
        // A null that the schema excludes goes no further than the deferred part, so the parts have more.
        if expected.nulled.is_empty() {
            compare_parts(&expected, &observed).map_err(|problem| format!("{problem}\n{document}"))?;
        }
        Ok(match parts {
            0 => vec!["deferred"],
            1 => vec!["deferred", "parts"],
            _ => vec!["deferred", "parts", "several_parts"],
        })
    };
    let required = [("deferred", 50), ("parts", 30), ("several_parts", 8)];
    check_by("deferred", config(), &required, judge, |_| String::new());
}

/// The runtime looks for leaks after every request of every property. Finding 023 was about selective resolvers, and
/// finding 028 about several threads.
#[test]
fn requests_are_freed() {
    let excluded = Known::load().excluded();
    let schemas = vec!["merge_unions", "merge_interfaces", "star_wars"];
    let config = GenConfig { node_weight: 1.0, random_schema_weight: 0.0, schemas, excluded, ..GenConfig::default() };
    let mut requests = 0;
    for mut case in (0..60).map(|seed| config.generate(seed)) {
        for is_selective in [false, true] {
            case.nodes.iter_mut().for_each(|node| node.is_selective = is_selective);
            let frees = || on_one_thread(async { Ok(Service::new(&case)?.frees(&case, Duration::ZERO).await) });
            let is_freed = without_panic(&case, frees).and_then(|result| result).expect("it answers");
            assert!(is_freed, "a request is not freed. Its resolvers are selective: {is_selective}");
            requests += usize::from(is_selective && !case.nodes.is_empty());
        }
    }
    assert!(requests > 30, "only {requests} requests have selective resolvers");
    let case = corpus::load(&corpus::directory("corpus/threads").join("028-failing-field.json"));
    assert!(frees_on_threads(&case), "a request with a failing field is not freed on several threads");
}
/// Whether each of many requests is freed. It depends on chance how many are not.
fn frees_on_threads(case: &Case) -> bool {
    threads().block_on(async {
        let service = Arc::new(Service::new(case).expect("the case is valid"));
        let clients = (0..4).map(|_| {
            let (service, case) = (service.clone(), case.clone());
            tokio::spawn(async move {
                for _ in 0..1_000 {
                    if !service.frees(&case, Duration::from_secs(1)).await {
                        return false;
                    }
                }
                true
            })
        });
        let results = join_all(clients.collect::<Vec<_>>()).await;
        results.into_iter().all(|is_freed| is_freed.expect("it does not panic"))
    })
}
