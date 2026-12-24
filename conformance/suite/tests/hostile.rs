//! Section 6.7 of `docs/test-system-design.md`, depth and size: requests that are made to hurt get an answer or an
//! error. A stack overflow ends the process, so each one runs in a process of its own.
use std::collections::BTreeMap;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use cortenql_conformance::corpus::Known;
use cortenql_conformance::runtime::{on_one_thread, Service};
use cortenql_conformance_model::case::{Case, JsonMap, ObjectId, OperationSpec, World, WorldObject, WorldValue};
use cortenql_conformance_model::gen::schemas;
use serde_json::{json, Value as JsonValue};

/// What the threads of a tokio runtime have.
const STACK: usize = 2 << 20;
/// Far more than any of them needs, also without optimization.
const TIME: Duration = Duration::from_secs(60);

const NAMES: &[&str] = &[
    "allowed_depth",
    "deep_fields",
    "deep_inline_fragments",
    "deep_list_literal",
    "deep_object_literal",
    "deep_variable",
    "fragment_chain",
    "fragment_doubling",
    "many_aliases",
    "many_equal_fields",
    "many_operations",
    "many_variables",
    "long_list",
    "long_string",
    "unfinished_nesting",
];

/// The document, its variables, and the items of `Query.list`.
fn request(name: &str) -> (String, JsonMap, usize) {
    let nested =
        |open: &str, depth: usize, middle: &str, close: &str| open.repeat(depth) + middle + &close.repeat(depth);
    let repeated = |count: usize, part: &dyn Fn(usize) -> String| (0..count).map(part).collect::<String>();
    let mut variables = JsonMap::new();
    let document = match name {
        "allowed_depth" => nested("{ q", 600, "{ x }", "}"),
        "deep_fields" => nested("{ q", 100_000, "{ x }", "}"),
        "deep_inline_fragments" => format!("{{ {} }}", nested("... {", 100_000, "x", "}")),
        "deep_list_literal" => format!("{{ a(i: {{ l: {} }}) }}", nested("[", 100_000, "1", "]")),
        "deep_object_literal" => format!("{{ a(i: {}) }}", nested("{ i: ", 100_000, "{}", "}")),
        // `serde_json` reads no more than 128 levels. Its own values overflow the stack long before 5,000.
        "deep_variable" => {
            let deep = (0..125).fold(json!({}), |value, _| json!({ "i": value }));
            variables.insert("i".into(), deep);
            "query($i: I) { a(i: $i) }".into()
        }
        "fragment_chain" => {
            let fragments = repeated(5_000, &|i| format!("fragment F{i} on Query {{ ...F{} }} ", i + 1));
            format!("{{ ...F0 }} {fragments} fragment F5000 on Query {{ x }}")
        }
        // Each fragment spreads the next one twice.
        "fragment_doubling" => {
            let fragments = repeated(60, &|i| {
                format!("fragment F{i} on Query {{ a{i}: q {{ ...F{0} }} b{i}: q {{ ...F{0} }} }} ", i + 1)
            });
            format!(
                "{{ x @skip(if: true) q @include(if: false) {{ ...F0 }} }} {fragments} fragment F60 on Query {{ x }}"
            )
        }
        "many_aliases" => format!("{{ {} }}", repeated(20_000, &|i| format!("a{i}: x "))),
        "many_equal_fields" => format!("{{ {} }}", "q { x } ".repeat(5_000)),
        "many_operations" => {
            format!("query Q {{ x }} {}", repeated(5_000, &|i| format!("query Q{i} {{ x }} ")))
        }
        "many_variables" => {
            let definitions = repeated(3_000, &|i| format!("$v{i}: Int "));
            format!("query({definitions}) {{ {} }}", repeated(3_000, &|i| format!("a{i}: a(n: $v{i}) ")))
        }
        "long_list" => "{ list { x } }".into(),
        "long_string" => format!("{{ a(s: \"{}\") }}", "é😀".repeat(1 << 20)),
        "unfinished_nesting" => "{ q(".repeat(100_000),
        _ => unreachable!("{name} is not in the list"),
    };
    (document, variables, if name == "long_list" { 100_000 } else { 1 })
}

fn case(variables: JsonMap, items: usize, name: &str) -> Case {
    let root = ObjectId::root("Query");
    let object = || WorldValue::Object(root.clone());
    let fields = [
        ("x", WorldValue::Scalar(1.into())),
        ("a", WorldValue::Scalar(1.into())),
        ("q", object()),
        ("list", WorldValue::List(vec![object(); items])),
    ];
    let fields: BTreeMap<_, _> = fields.into_iter().map(|(name, value)| (name.to_owned(), value)).collect();
    let operation_name = (name == "many_operations").then(|| "Q".to_owned());
    Case {
        schema: schemas::parse(
            "input I { i: I, l: [Int] } type Query { x: Int, a(i: I, n: Int, s: String): Int, q: Query, list: [Query] }",
        ),
        world: World { objects: vec![WorldObject { id: root.clone(), fields }] },
        resolvers: Vec::new(),
        nodes: Vec::new(),
        checkers: Vec::new(),
        data: Vec::new(),
        is_by_reference: false,
        events: Vec::new(),
        operation: OperationSpec { operations: Vec::new(), fragments: Vec::new(), operation_name },
        variables,
    }
}

/// Runs one request, as the child process.
fn answer(name: &str) {
    let (document, variables, items) = request(name);
    let case = case(variables, items, name);
    let observed = on_one_thread(async { Service::new(&case)?.answer(&case, &document).await });
    let observed =
        observed.unwrap_or_else(|problem| panic!("{}", problem.to_string().chars().take(300).collect::<String>()));
    assert!(observed.data.as_ref().is_some_and(JsonValue::is_object) || !observed.errors.is_empty(), "no answer");
    // A child does not free what is deep, since that is about the drop of other crates.
    std::process::exit(0);
}

#[test]
fn hostile_requests() {
    if let Ok(name) = std::env::var("CONFORMANCE_HOSTILE") {
        let run = std::thread::Builder::new().stack_size(STACK).spawn(move || answer(&name));
        run.expect("a thread can be started").join().expect("it answers");
        return;
    }
    let mut failures = Vec::new();
    for name in NAMES {
        let started = Instant::now();
        let mut child = Command::new(std::env::current_exe().expect("this is a program"));
        child.args(["--exact", "hostile_requests", "--nocapture"]).env("CONFORMANCE_HOSTILE", name);
        let mut child = child.stdout(Stdio::null()).stderr(Stdio::piped()).spawn().expect("it can be run again");
        let problem = loop {
            match child.try_wait().expect("it is a child") {
                Some(status) if status.success() => break None,
                Some(status) => {
                    let mut text = String::new();
                    std::io::Read::read_to_string(&mut child.stderr.take().expect("it is piped"), &mut text).ok();
                    println!("{name}: {status} {}", text.chars().take(600).collect::<String>());
                    break Some("it ends the process or gives no answer");
                }
                None if started.elapsed() > TIME => {
                    child.kill().expect("it is a child");
                    child.wait().expect("it is a child");
                    break Some("it takes too long");
                }
                None => std::thread::sleep(Duration::from_millis(10)),
            }
        };
        println!("{name}: {:?} {}", started.elapsed(), problem.unwrap_or("ok"));
        failures.extend(problem.map(|problem| ((*name).to_owned(), problem.to_owned())));
    }
    Known::load().compare("hostile: ", &failures);
}
