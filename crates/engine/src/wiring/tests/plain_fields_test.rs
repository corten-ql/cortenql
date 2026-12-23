//! Fields that are only read from memory are written straight into the response (`plain_fields`). The response has to
//! be the same as on the usual way, which an instrumentation that observes fields asks for.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::future::FutureExt;
use serde_json::{json, Value};

use super::harness::*;
use crate::api::engine_value::EngineValue;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::node_resolver_executor::NodeSelector;
use crate::api::resolved_engine_object_data::EngineObjectDataBuilder;
use crate::runtime::execution::field_resolution_result::FieldResolutionResult;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::{Instrumentation, Observation};

const SDL: &str = "extend type Query { threads: [Thread] page: Page }
    type Thread { id: ID! quote: String kind: Kind size: Int! tags: [[String!]] author: Person comments: [Comment!]
        replies: [Thread!] length(unit: String!): Int owner: Owner page: Page secret: Secret guarded: String }
    type Comment { body: String! author: Person! thread: Thread votes: Int summary: String }
    type Person { name: String! avatar: String }
    type Secret { value: String }
    type Page implements Node { id: ID! title: String! author: Person next: Page views: Int }
    enum Kind { OPEN CLOSED }
    union Owner = Person | Page";

/// Does not observe anything, but is asked about each field.
struct EveryField;
impl Instrumentation for EveryField {}

/// Writes down the fields that take the usual way.
#[derive(Clone, Default)]
struct UsualWay(Arc<Mutex<Vec<String>>>);
impl Instrumentation for UsualWay {
    fn observes_fields(&self) -> bool {
        false
    }
    fn begin_field_execution(
        &self,
        parameters: &ExecutionParameters,
    ) -> Outcome<Observation<Arc<FieldResolutionResult>>> {
        self.0.lock().unwrap().push(parameters.path().to_string());
        Ok(None)
    }
}

/// An engine whose field `threads` gives these objects.
fn engine(threads: Value, instrumentation: impl Instrumentation + 'static) -> Runner {
    let schema = schema(SDL);
    let to_object = |fields: &Value| object(&schema, "Thread", fields.clone()).into();
    let threads: Vec<EngineValue> = threads.as_array().unwrap().iter().map(to_object).collect();
    let page = || Resolver::new(|call| async move { Ok(call.node("Page", "1")) });
    let summary = Resolver::new(|call| async move { Ok(json!(format!("{}!", call.object.text("body")?))) });
    let load_page = |_, context: Context| async move {
        Ok(object(context.full_schema(), "Page", json!({"title": "Page", "author": {"name": "Ada"}})))
    };
    Module::of(schema)
        .field("Query.threads", Resolver::value(threads))
        .field("Query.page", page())
        .field("Thread.page", page())
        .field("Comment.summary", summary.object(required("Comment", "body author { name }")))
        .checker("Thread.guarded", Checker::denying("denied"))
        .type_checker("Secret", Checker::denying("denied"))
        .node("Page", NodeResolver::new(load_page))
        .config(|config| config.instrumentation = Arc::new(instrumentation))
        .engine()
}

/// Runs the query on both ways, which must give the same, and returns the result.
async fn run(threads: Value, query: &str, variables: Value) -> ExecutionResult {
    let (usual, plain) = (engine(threads.clone(), EveryField), engine(threads, UsualWay::default()));
    let (usual, plain) = (usual.run_with(query, variables.clone()).await, plain.run_with(query, variables).await);
    assert_eq!(usual.to_specification(), plain.to_specification(), "for {query}");
    plain
}

/// A thread with a value for every field that has no resolver.
fn thread() -> Value {
    json!({
        "id": "1", "quote": "words", "kind": "OPEN", "size": 3, "tags": [["a", "b"], null, []], "secret": {"value": "x"},
        "guarded": "x", "author": {"name": "Ada", "avatar": null}, "owner": {"__typename": "Person", "name": "Bob"},
        "comments": [
            {"body": "one", "votes": 1, "author": {"name": "Ada", "avatar": "a.png"}},
            {"body": "two", "votes": null, "author": {"name": "Bob", "avatar": null}, "thread": null},
        ],
        "replies": [],
    })
}
/// The thread with other values for some fields.
fn thread_with(changes: Value) -> Value {
    let mut thread = thread();
    thread.as_object_mut().unwrap().extend(map(changes));
    thread
}

#[tokio::test]
async fn only_fields_with_something_to_do_take_the_usual_way() {
    let usual_way = UsualWay::default();
    let query = "{ threads { __typename id tags author { name } comments { body author { name } } page { id title author { name } }
        secret { value } guarded owner { ... on Person { name } } } }";
    let result = engine(json!([thread()]), usual_way.clone()).run(query).await;
    assert_eq!(["/threads[0]/guarded", "/threads[0]/secret"], error_paths(&result)[..]);
    let mut fields = usual_way.0.lock().unwrap().clone();
    fields.sort();
    let below = ["guarded", "owner", "page", "page/id", "secret"];
    let expected: Vec<_> = below.iter().map(|field| format!("/threads[0]/{field}")).collect();
    assert_eq!(["/threads".to_owned()], fields[..1]);
    assert_eq!(expected, fields[1..]);
}

#[tokio::test]
async fn an_object_with_a_resolver_below_takes_the_usual_way_only_down_to_it() {
    let usual_way = UsualWay::default();
    let query = "{ threads { quote comments { body summary author { name } } } }";
    engine(json!([thread()]), usual_way.clone()).run(query).await;
    let fields = usual_way.0.lock().unwrap().clone();
    assert!(fields.contains(&"/threads[0]/comments[1]/summary".into()));
    // The resolver requires the `body` and the author, and reads the results of the usual way.
    assert!(!fields.contains(&"/threads[0]/quote".into()));
}

#[tokio::test]
async fn gives_the_same_response_as_the_usual_way() {
    let queries = [
        "{ threads { id quote kind size tags author { name avatar } comments { body votes author { name } thread { id } } replies { id } } }",
        // The same object is traversed several times, with other selections each time.
        "{ threads { a: author { x: name } b: author { x: avatar } author { name } author { avatar } } }",
        "{ a: threads { a: quote } b: threads { a: size ...T } } fragment T on Thread { a: size comments { ...C } }
            fragment C on Comment { __typename body author { ... on Person { n: name __typename } } }",
        "query($no: Boolean = false) { threads { quote @include(if: $no) author @skip(if: $no) { name @include(if: $no) avatar } } }",
        "{ threads { owner { __typename ... on Person { name } } page { id title author { name } } secret { value } guarded quote } }",
        "{ threads { comments { summary body author { name avatar } } } page { __typename id title author { name } } }",
        "{ __schema { queryType { name } } }",
    ];
    for query in queries {
        for variables in [json!({}), json!({"no": true})] {
            let variables = if query.contains("$no") { variables } else { json!({}) };
            let result = run(json!([thread(), thread()]), query, variables).await;
            assert!(result.data.is_some(), "{query}: {:?}", errors(&result));
        }
    }
}

#[tokio::test]
async fn wrong_values_give_the_same_errors_as_on_the_usual_way() {
    let query = "{ threads { id quote kind size tags author { name avatar } comments { body author { name } } replies { size } } }";
    let person = json!({"name": "Ada"});
    let wrong = [
        (json!({"size": null}), "/threads[0]/size"),
        (json!({"size": "many"}), "/threads[0]/size"),
        (json!({"kind": "UNKNOWN"}), "/threads[0]/kind"),
        (json!({"kind": 1}), "/threads[0]/kind"),
        (json!({"tags": "a"}), "/threads[0]/tags"),
        (json!({"tags": [["a"], ["b", null]]}), "/threads[0]/tags[1][1]"),
        (json!({"author": {"name": null, "avatar": null}}), "/threads[0]/author/name"),
        (json!({"author": {"avatar": "a.png"}}), "/threads[0]/author/name"),
        (json!({"comments": [{"body": "a", "author": person}, null]}), "/threads[0]/comments[1]"),
        (json!({"comments": [{"body": "a", "author": null}]}), "/threads[0]/comments[0]/author"),
        (json!({"comments": [{"body": "a", "author": person}, {"author": person}]}), "/threads[0]/comments[1]/body"),
        (json!({"replies": [{"size": 1}, {"size": null}]}), "/threads[0]/replies[1]/size"),
    ];
    for (changes, path) in wrong {
        let result = run(json!([thread_with(changes.clone()), thread()]), query, json!({})).await;
        assert_eq!([path], error_paths(&result)[..], "for {changes}");
        assert_eq!(json!(3), data(&result)["threads"][1]["size"]);
    }
}

#[tokio::test]
async fn wrong_arguments_give_the_same_errors_as_on_the_usual_way() {
    let query = "query($unit: String = \"m\") { threads { quote length(unit: $unit) } }";
    let thread = json!([thread_with(json!({"length": 5}))]);
    let result = run(thread.clone(), query, json!({})).await;
    assert_eq!(json!({"threads": [{"quote": "words", "length": 5}]}), data(&result));
    let result = run(thread, query, json!({"unit": null})).await;
    assert_eq!(json!({"threads": [{"quote": "words", "length": null}]}), data(&result));
    assert_eq!(["/threads[0]/length"], error_paths(&result)[..]);
}

#[tokio::test]
async fn a_nullable_field_without_a_value_is_null() {
    let result = run(json!([{"size": 3}]), "{ threads { quote size } }", json!({})).await;
    assert_eq!(json!({"threads": [{"quote": null, "size": 3}]}), data(&result));
}

#[tokio::test]
async fn deep_queries_give_the_same_response() {
    let (levels, mut innermost) = (100, json!({"size": 0}));
    for _ in 0..levels {
        innermost = json!({"size": 1, "replies": [innermost]});
    }
    let query = format!("{{ threads {{ {} size {} }} }}", "size replies { ".repeat(levels), "}".repeat(levels));
    let result = run(json!([innermost]), &query, json!({})).await;
    assert_eq!(levels, data(&result).to_string().matches("replies").count());
}

/// A client that accepts parts gets the only result as fast as others, if there is no `@defer`.
#[tokio::test]
async fn accepting_parts_changes_nothing_without_a_defer() {
    let query = "{ threads { quote author { name } comments { body } } }";
    let usual_way = UsualWay::default();
    let engine = engine(json!([thread()]), usual_way.clone());
    let EngineExecutionResult::Complete(result) = engine.run_incrementally(query, json!({})).await else {
        panic!("there is no `@defer`")
    };
    assert_eq!(["/threads".to_owned()], usual_way.0.lock().unwrap()[..]);
    assert_eq!(engine.run(query).await.to_specification(), result.to_specification());

    let deferred = "{ threads { quote ... @defer { author { name } } } }";
    let result = engine.run_incrementally(deferred, json!({})).await;
    assert!(matches!(result, EngineExecutionResult::Incremental(_)));
}

/// An engine keeps the plan of a query, with the fields that are the same for each request.
#[tokio::test]
async fn later_requests_get_the_same_response() {
    let people = json!([
        thread_with(json!({"owner": {"__typename": "Person", "name": "Ada"}})),
        thread_with(json!({"owner": {"__typename": "Page", "id": "1", "title": "Home"}})),
    ]);
    let engine = engine(people, UsualWay::default());
    let fixed = "{ threads { quote owner { __typename ... on Person { name } ... on Page { title } } } }";
    let first = engine.run(fixed).await.to_specification();
    assert_eq!(json!({"__typename": "Page", "title": "Home"}), first["data"]["threads"][1]["owner"]);
    assert_eq!(first, engine.run(fixed).await.to_specification());

    let chosen = "query($no: Boolean!) { threads { size author { name @skip(if: $no) avatar @include(if: $no) } } }";
    for (no, author) in
        [(false, json!({"name": "Ada"})), (true, json!({"avatar": null})), (false, json!({"name": "Ada"}))]
    {
        let result = engine.run_with(chosen, json!({"no": no})).await.to_specification();
        assert_eq!(author, result["data"]["threads"][0]["author"]);
    }
}

#[tokio::test]
async fn a_node_that_refers_to_itself_does_not_keep_the_response_waiting() {
    // The page is its own next page. It is loaded once, so all of its `next` are the same reference, which is
    // resolved again before the fields above are completed: those wait for `views`.
    let load = |selector: NodeSelector, context: Context| async move {
        let page = context.full_schema().schema().get_object("Page").unwrap();
        let mut data = EngineObjectDataBuilder::from(page.clone());
        data.put("title", json!("Page")).put("next", node_reference(&context, "Page", &selector.id));
        Ok(data.build())
    };
    let engine = Module::of(schema(SDL))
        .field("Query.page", Resolver::new(|call| async move { Ok(call.node("Page", "1")) }))
        .field("Page.views", Resolver::new(|_| tokio::time::sleep(Duration::from_millis(20)).map(|()| Ok(json!(7)))))
        .node("Page", NodeResolver::new(load))
        .engine();
    let expected = json!({"page": {"views": 7, "next": {"title": "Page", "next": {"title": "Page"}}}});
    engine.assert_data("{ page { views next { title next { title } } } }", expected).await;
}

/// Writes down the objects that are completed on their own, and not as a part of a list.
#[derive(Clone, Default)]
struct Objects(Arc<Mutex<Vec<String>>>);
impl Instrumentation for Objects {
    fn observes_fields(&self) -> bool {
        false
    }
    fn begin_complete_object(&self, parameters: &ExecutionParameters) -> Outcome<Observation<Value>> {
        self.0.lock().unwrap().push(parameters.path().to_string());
        Ok(None)
    }
}

/// An engine whose resolvers return lists, some with wrong items.
fn engine_with_lists(instrumentation: impl Instrumentation + 'static) -> Runner {
    let schema = schema(
        "extend type Query { people: [Person] wrong: [Person] strict: [Person!] rows: [[Person!]] words: [String!]
            kinds: [Kind] notList: [Person] names: String }
        type Person { name: String! friends: [Person!] shout: String }
        enum Kind { OPEN CLOSED }",
    );
    let person = |fields: Value| EngineValue::from(object(&schema, "Person", fields));
    let ada = || person(json!({"name": "Ada", "friends": [{"name": "Bob"}]}));
    let nameless = || person(json!({"name": null, "friends": [{"name": "Bob"}, {"name": null}]}));
    let shout = Resolver::new(|call| async move { Ok(json!(format!("{}!", call.object.text("name")?))) });
    let names = Resolver::new(|call| async move {
        let EngineValue::List(people) = call.query.get("people")? else { return Err(failure("not a list")) };
        let EngineValue::Object(first) = &people[0] else { return Err(failure("not an object")) };
        Ok(json!(format!("{} of {}", sync(first).unwrap().text("name")?, people.len())))
    });
    let rows: Vec<EngineValue> = vec![vec![ada()].into(), EngineValue::Null, vec![ada(), nameless()].into()];
    Module::of(schema.clone())
        .field("Query.people", Resolver::value(vec![ada(), EngineValue::Null, ada()]))
        .field("Query.wrong", Resolver::value(vec![ada(), EngineValue::Null, nameless(), ada()]))
        .field("Query.strict", Resolver::value(vec![ada(), EngineValue::Null]))
        .field("Query.rows", Resolver::value(rows))
        .field("Query.words", Resolver::value(json!(["a", null])))
        .field("Query.kinds", Resolver::value(json!(["OPEN", null, "WRONG"])))
        .field("Query.notList", Resolver::value(ada()))
        .field("Query.names", names.query(required("Query", "people { name }")))
        .field("Person.shout", shout.object(required("Person", "name")))
        .config(|config| config.instrumentation = Arc::new(instrumentation))
        .engine()
}

#[tokio::test]
async fn the_list_of_a_resolver_is_written_in_one_go() {
    let objects = Objects::default();
    let result = engine_with_lists(objects.clone()).run("{ people { name friends { name } } }").await;
    let ada = json!({"name": "Ada", "friends": [{"name": "Bob"}]});
    assert_eq!(json!({"people": [ada, null, ada]}), data(&result));
    assert_eq!(1, objects.0.lock().unwrap().len(), "only the root is completed");
}

#[tokio::test]
async fn the_list_of_a_resolver_gives_the_same_response_as_on_the_usual_way() {
    // Each with the number of errors.
    let queries = [
        ("{ people { __typename name friends { n: name } } }", 0),
        ("{ people { name shout } }", 0),
        // A resolver reads the list, before and after it is written.
        ("{ names people { name friends { name } } }", 0),
        ("{ people { friends { name } } names }", 0),
        ("{ people { name } other: people { shout } people { friends { name } } }", 0),
        ("{ wrong { name } }", 1),
        ("{ wrong { friends { name } } people { name } }", 1),
        ("{ wrong { name shout } }", 2),
        ("{ strict { name } }", 1),
        ("{ rows { name friends { name } } }", 2),
        ("{ words kinds }", 2),
        ("{ notList { name } people { name } }", 1),
    ];
    for (query, count) in queries {
        let (usual, plain) = (engine_with_lists(EveryField), engine_with_lists(UsualWay::default()));
        let (usual, plain) = (usual.run(query).await, plain.run(query).await);
        assert_eq!(usual.to_specification(), plain.to_specification(), "for {query}");
        assert_eq!(count, plain.errors.len(), "for {query}: {:?}", errors(&plain));
    }
}
