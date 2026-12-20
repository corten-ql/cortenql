//! Section 6.2 of `docs/test-system-design.md`: the validation of documents agrees with the one of `apollo-compiler`
//! about what is valid, for valid documents and for such with one mistake. Only the verdicts are compared, since the
//! messages are those of graphql-java.
use std::collections::BTreeSet;
use std::fs;
use std::time::{Duration, Instant};

use apollo_compiler::ast::Document;
use serde_json::Value as JsonValue;
use viaduct_conformance::corpus::{directory, Known};
use viaduct_conformance::property::check_by;
use viaduct_conformance::{adapter, runtime};
use viaduct_conformance_model::case::{Case, InputValue, OperationSpec};
use viaduct_conformance_model::gen::exclusion::{shows, NULL_FOR_CONDITION, NULL_FOR_NON_NULL_POSITION};
use viaduct_conformance_model::gen::{mutation, schemas, Draw, GenConfig};
use viaduct_conformance_model::reference::ErrorKind;
use viaduct_conformance_model::validity;
use viaduct_engine::api::engine_schema::EngineSchema;
use viaduct_graphql::validation::validate_document;

/// More than enough for a small document, also without optimization and on a busy machine.
const TIME: Duration = Duration::from_secs(10);

/// What the engine finds wrong with a document. `Err` if it does not answer properly.
fn mistakes(case: &Case, schema: &EngineSchema, document: &str) -> Result<Vec<String>, String> {
    let parsed = match Document::parse(document, "document") {
        Ok(parsed) => parsed,
        // The engine has the parser of `apollo-compiler`, so there is nothing to compare.
        Err(error) => return Ok(vec![validity::messages(&error.errors)]),
    };
    let started = Instant::now();
    let errors = runtime::without_panic(case, || validate_document(schema.schema(), &parsed));
    let errors = errors.map_err(|problem| problem.to_string())?;
    if started.elapsed() > TIME {
        return Err(format!("validation takes {:?}", started.elapsed()));
    }
    Ok(errors.into_iter().map(|error| error.message).collect())
}

/// The verdict that both judges have about a document, or how they differ.
fn compare(case: &Case, schema: &EngineSchema, document: &str) -> Result<&'static str, String> {
    let expected = validity::check_document(&case.schema, document);
    match (expected, &mistakes(case, schema, document)?[..]) {
        (Ok(()), []) => Ok("valid"),
        (Err(_), [_, ..]) => Ok("invalid"),
        (Ok(()), errors) => Err(format!("only the engine rejects it: {errors:#?}")),
        (Err(why), []) => Err(format!("the engine accepts it, but: {why}")),
    }
}

/// Both judges agree, and what they accept can be executed.
fn judge(case: &Case, number: u64, excluded: &BTreeSet<String>) -> Result<BTreeSet<&'static str>, String> {
    let schema = adapter::schema(case).map_err(|error| error.to_string())?;
    let mut draw = Draw::new(number);
    // The schema is most of the work, so it is used for several documents.
    let results: Result<Vec<_>, _> = (0..8).map(|_| judge_mutation(case, &schema, &mut draw, excluded)).collect();
    Ok(results?.into_iter().flatten().collect())
}
fn judge_mutation(
    case: &Case,
    schema: &EngineSchema,
    draw: &mut Draw,
    excluded: &BTreeSet<String>,
) -> Result<[&'static str; 2], String> {
    let mut document = Document::parse(case.operation.to_document(), "document").expect("the case is valid");
    let mutation = mutation::mutate(&mut document, &case.schema, draw);
    let document = document.to_string();
    let with_document = |problem: String| format!("after the mutation '{mutation}': {problem}\n{document}");
    let verdict = match compare(case, schema, &document) {
        Err(problem) if excluded.iter().any(|feature| problem.contains(feature)) => "known difference",
        verdict => verdict.map_err(with_document)?,
    };
    if verdict == "valid" {
        execute(case, &document, excluded).map_err(with_document)?;
    }
    Ok([mutation, verdict])
}
/// The mutation can change what a resolver gets and what is selected, so there is no expected response. But none of
/// the errors is one of the engine itself.
fn execute(case: &Case, document: &str, excluded: &BTreeSet<String>) -> Result<(), String> {
    let mut spec = OperationSpec::from_ast(&Document::parse(document, "document").expect("it is valid"));
    spec.operation_name = case.operation.operation_name.clone();
    let case = Case { operation: spec, ..case.clone() };
    let is_ambiguous = case.operation.selected().is_none();
    if is_ambiguous || excluded.iter().any(|feature| shows(&case, feature)) || may_show_null_findings(&case, excluded) {
        return Ok(());
    }
    let observed = runtime::run_document(&case, document).map_err(|problem| problem.to_string())?;
    for (path, kind) in &observed.errors {
        if matches!(kind, ErrorKind::Other(_)) {
            return Err(format!("{kind:?} at {path}"));
        }
    }
    Ok(())
}
/// The generator knows where a variable must not be null because of a finding. After a mutation nobody does, so
/// then no variable may be null.
fn may_show_null_findings(case: &Case, excluded: &BTreeSet<String>) -> bool {
    let is_excluded = excluded.contains(NULL_FOR_CONDITION) || excluded.contains(NULL_FOR_NON_NULL_POSITION);
    let mut definitions = case.operation.operations.iter().flat_map(|operation| &operation.variables);
    let has_null = case.variables.values().any(JsonValue::is_null);
    is_excluded && (has_null || definitions.any(|variable| variable.default == Some(InputValue::Null)))
}

#[test]
fn verdicts() {
    let required: Vec<_> = mutation::names().map(|name| (name, 10)).chain([("valid", 60), ("invalid", 90)]).collect();
    let excluded = Known::load().excluded();
    let judge = |case: &Case, number| judge(case, number, &excluded);
    check_by("verdicts", GenConfig::default(), &required, judge, |_| String::new());
}

/// Documents that showed a difference once: the schema, a line `# document`, and the document.
#[test]
fn stored_documents() {
    let mut differences = Vec::new();
    for entry in fs::read_dir(directory("corpus/validation")).expect("the directory exists") {
        let path = entry.expect("it can be read").path();
        let text = fs::read_to_string(&path).expect("it can be read");
        let (sdl, document) = text.split_once("# document\n").expect("it has both parts");
        let mut case = GenConfig::default().generate(0);
        case.schema = schemas::parse(sdl);
        let name = path.file_name().expect("it is a file").to_string_lossy().into_owned();
        differences.extend(
            compare(&case, &adapter::schema(&case).expect("it is valid"), document).err().map(|why| (name, why)),
        );
    }
    Known::load().compare("validation: ", &differences);
}

/// Fields that are merged at every level double at each one if a check follows them one by one.
#[test]
fn deep_merging_is_fast() {
    const DEPTH: usize = 40;
    let mut case = GenConfig::default().generate(0);
    case.schema = schemas::parse("type Query { a: Query b: Int }");
    let fragment = |level: usize| {
        let next = if level + 1 < DEPTH { format!("...F{}", level + 1) } else { "b".to_owned() };
        format!("fragment F{level} on Query {{ a {{ {next} }} a {{ {next} }} }}\n")
    };
    let spreads = "{ ...F0 ...F0 a { ...F1 } }\n".to_owned() + &(0..DEPTH).map(fragment).collect::<String>();
    let nested = (0..10).fold("b".to_owned(), |inner, _| format!("a {{ {inner} }} a {{ {inner} }}"));
    let schema = adapter::schema(&case).expect("it is valid");
    for document in [spreads, format!("{{ {nested} }}")] {
        assert_eq!(Ok(Vec::new()), mistakes(&case, &schema, &document));
    }
}
