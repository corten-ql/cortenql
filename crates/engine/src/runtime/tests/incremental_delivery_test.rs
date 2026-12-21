// Ported from CreateWorkQueueTest.kt, GetIncrementalEntryTest.kt, GetCompletedEntryTest.kt,
// CompleteExecutionGroupTest.kt, DeferTest.kt and
// MapIncrementalWorkEventsToResponseEventTest.kt
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cortenql_errors::throwable::{IllegalStateException, Throwable};
use futures_util::{FutureExt, StreamExt};
use serde_json::{json, Value as JsonValue};
use tokio::sync::oneshot;

use super::map;
use super::work_graph_test::{describe, done, failed, group, group_at, labels};
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::graphql_error::GraphQLError;
use crate::api::result_path::ResultPath;
use crate::runtime::exceptions::FieldCompletionException;
use crate::runtime::execution::field_completer::CompletedValue;
use crate::runtime::execution::group::{retain_for_data, to_result, ExecutionGroupResult, ExecutionGroupTask};
use crate::runtime::incremental::defer::{DeliveryGroup, DeliveryGroups, GroupIds};
use crate::runtime::incremental::delivery::{delivery, pending_entries, to_update, Observing, WorkQueue};
use crate::runtime::value::cancellation;
use crate::runtime::work_graph::{GroupValue, WorkEvent};

type Outcome<T> = Result<T, Throwable>;
type Finish = oneshot::Sender<Outcome<ExecutionGroupResult>>;

/// A task that ends when it is told to. The sender is closed if the task is stopped.
fn task(groups: &[&Arc<DeliveryGroup>]) -> (Finish, Arc<ExecutionGroupTask>) {
    let (send, receive) = oneshot::channel();
    let receive = Mutex::new(Some(receive));
    let groups: DeliveryGroups = groups.iter().map(|group| (*group).clone()).collect();
    let path = groups[0].path.clone();
    let run = move || {
        let receive = receive.lock().unwrap().take().expect("a task runs once");
        async { receive.await.expect("the test finishes the task") }
    };
    (send, ExecutionGroupTask::new(groups, path, run))
}

/// A queue that runs in the background.
struct Running {
    events: Arc<Mutex<Vec<String>>>,
    queue: tokio::task::JoinHandle<Outcome<()>>,
}
impl Running {
    fn new(work: Vec<Arc<ExecutionGroupTask>>) -> Self {
        let events = Arc::<Mutex<Vec<String>>>::default();
        let all = events.clone();
        let on_events = move |events: Vec<WorkEvent>| all.lock().unwrap().push(describe(&events).join("; "));
        Self { events, queue: tokio::spawn(WorkQueue::new(work).run(on_events)) }
    }
    /// What was reported since the last time, once nothing more happens.
    async fn events(&self) -> Vec<String> {
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
        std::mem::take(&mut *self.events.lock().unwrap())
    }
    async fn end(self) -> Outcome<()> {
        tokio::time::timeout(Duration::from_secs(10), self.queue).await.expect("the queue hangs").unwrap()
    }
}
#[track_caller]
fn finish(finish: Finish, result: ExecutionGroupResult) {
    assert!(finish.send(Ok(result)).is_ok(), "the task was stopped");
}

#[tokio::test]
async fn tasks_run_at_the_same_time() {
    let (a, b) = (group("a", None), group("b", None));
    let ((first, one), (second, two)) = (task(&[&a]), task(&[&b]));
    let running = Running::new(vec![one, two]);
    assert!(running.events().await.is_empty());
    finish(second, done("y", vec![]));
    assert_eq!(["b: y; b done"], running.events().await[..]);
    finish(first, done("x", vec![]));
    assert_eq!(["a: x; a done; end"], running.events().await[..]);
    running.end().await.unwrap();

    // What is done at the same time is reported together.
    let ((first, one), (second, two)) = (task(&[&a]), task(&[&b]));
    let running = Running::new(vec![one, two]);
    running.events().await;
    finish(second, done("y", vec![]));
    finish(first, done("x", vec![]));
    assert_eq!(1, running.events().await.len());
    running.end().await.unwrap();

    let queue = WorkQueue::new(vec![]);
    assert!(queue.initial_groups.is_empty());
    let mut events = Vec::new();
    queue.run(|new| events.extend(describe(&new))).await.unwrap();
    assert_eq!(["end"], events[..]);
}

#[tokio::test]
async fn work_found_by_tasks() {
    let a = group("a", None);
    let child = group("child", Some(&a));
    let ((first, one), (more, two), (below, three)) = (task(&[&a]), task(&[&a]), task(&[&child]));
    assert_eq!("a", labels(&WorkQueue::new(vec![one.clone()]).initial_groups));
    let running = Running::new(vec![one]);
    finish(first, done("x", vec![two, three]));
    assert!(running.events().await.is_empty());
    finish(more, done("y", vec![]));
    assert_eq!(["a: x; a: y; a done, child pending"], running.events().await[..]);
    finish(below, done("z", vec![]));
    assert_eq!(["child: z; child done; end"], running.events().await[..]);
    running.end().await.unwrap();
}

#[tokio::test]
async fn failures_stop_what_nobody_needs() {
    let (a, b) = (group("a", None), group("b", None));
    let ((failing, one), (own, two), (shared, three)) = (task(&[&a]), task(&[&a]), task(&[&a, &b]));
    let running = Running::new(vec![one, two, three]);
    running.events().await;
    finish(failing, failed(&["no"]));
    assert_eq!(["a failed: no"], running.events().await[..]);
    assert!(own.is_closed() && !shared.is_closed());
    finish(shared, done("x", vec![]));
    assert_eq!(["b: x; b done; end"], running.events().await[..]);
    running.end().await.unwrap();

    // Nothing waits for a task that was stopped.
    let ((failing, one), (own, two)) = (task(&[&a]), task(&[&a]));
    let running = Running::new(vec![one, two]);
    finish(failing, failed(&["no"]));
    assert_eq!(["a failed: no; end"], running.events().await[..]);
    running.end().await.unwrap();
    assert!(own.is_closed());
}

#[tokio::test]
async fn engine_failures_and_cancellation() {
    let (a, b) = (group("a", None), group("b", None));
    for failure in [IllegalStateException("broken".into()).into(), cancellation("stopped")] {
        let ((broken, one), (other, two)) = (task(&[&a]), task(&[&b]));
        let running = Running::new(vec![one, two]);
        running.events().await;
        broken.send(Err(Throwable::clone(&failure))).unwrap();
        let error = running.end().await.unwrap_err();
        assert_eq!((*failure).to_string(), (*error).to_string());
        assert!(other.is_closed());
    }
    let (finish, one) = task(&[&a]);
    let running = Running::new(vec![one]);
    assert!(running.events().await.is_empty() && !finish.is_closed());
    running.queue.abort();
    assert!(running.events().await.is_empty() && finish.is_closed());
}

/// The client already has the first result, so the failure is the last thing in the stream.
#[tokio::test]
async fn engine_failures_after_the_first_result() {
    let (delivery, delivered) = delivery();
    let (first, one) = task(&[&group("a", None)]);
    let request = async move {
        let result = ExecutionResult::default();
        delivery.deliver(result, vec![one], &GroupIds::default(), &Observing::default()).await?;
        Ok(None)
    };
    let result = delivered.from_request(request.boxed()).await.unwrap();
    let EngineExecutionResult::Incremental(result) = result else { panic!("there is more to come") };
    assert!(first.send(Err(IllegalStateException("broken".into()).into())).is_ok());
    let updates: Vec<_> = result.into_updates().collect().await;
    let [Err(failure)] = &updates[..] else { panic!("{} updates", updates.len()) };
    assert_eq!("broken", (**failure).to_string());
}

fn path(path: &[&str]) -> ResultPath {
    path.iter().fold(ResultPath::root(), |path, key| path.segment(*key))
}

#[test]
fn payloads() {
    let ids = GroupIds::default();
    let hero = group_at("hero", None, &["hero"]);
    let child = group_at("child", Some(&hero), &["hero", "friend"]);
    let other = group("other", None);
    let pending: Vec<_> = pending_entries(&ids, &[hero.clone(), other.clone()]);
    let pending: Vec<_> = pending.iter().map(|entry| (&*entry.id, entry.path.to_string(), &entry.label)).collect();
    let expected = [("0", "/hero".into(), &hero.label), ("1", String::new(), &other.label)];
    assert_eq!(expected, pending[..]);

    let error = GraphQLError { path: Some(path(&["hero", "x"])), ..GraphQLError::new("no") };
    let value = |group: &Arc<DeliveryGroup>, path, data: JsonValue, errors| {
        WorkEvent::GroupValue(group.clone(), GroupValue { path, data: map(data), errors })
    };
    let events = vec![
        value(&hero, path(&["hero"]), json!({ "x": null }), vec![error.clone()]),
        value(&hero, path(&["hero", "friend"]).segment(2), json!({}), vec![]),
        WorkEvent::GroupSuccess { group: hero, new_groups: vec![child] },
        WorkEvent::GroupFailure(other, vec![error]),
    ];
    let update = JsonValue::Object(to_update(&ids, events).to_specification());
    let error = json!({ "message": "no", "locations": [], "path": ["hero", "x"] });
    let errors = update["incremental"][0]["errors"].clone();
    assert_eq!((&error["message"], &error["path"]), (&errors[0]["message"], &errors[0]["path"]));
    let expected = json!({
        "hasNext": true,
        "pending": [{ "id": "2", "path": ["hero", "friend"], "label": "child" }],
        "incremental": [
            { "id": "0", "data": { "x": null }, "errors": errors },
            { "id": "0", "data": {}, "subPath": ["friend", 2] },
        ],
        "completed": [{ "id": "0" }, { "id": "1", "errors": errors }],
    });
    assert_eq!(expected, update);
    assert_eq!(json!({ "hasNext": false }), json!(to_update(&ids, vec![WorkEvent::Terminated]).to_specification()));
}

#[test]
#[should_panic(expected = "below their group's response path")]
fn values_outside_of_their_group() {
    let value = GroupValue { path: path(&["other"]), data: map(json!({})), errors: vec![] };
    to_update(&GroupIds::default(), vec![WorkEvent::GroupValue(group_at("a", None, &["hero"]), value)]);
}

#[test]
fn results_of_groups() {
    let null = || Throwable::from(FieldCompletionException { errors: vec![], cause: None });
    let errors = vec![GraphQLError::new("no")];
    let completed = || CompletedValue { json: json!({ "x": 1 }), work: vec![task(&[&group("a", None)]).1] };
    let result = to_result(Ok(completed()), errors.clone()).unwrap();
    assert_eq!((Some(map(json!({ "x": 1 }))), &errors, 1), (result.data, &result.errors, result.work.len()));
    let result = to_result(Err(null()), errors.clone()).unwrap();
    assert_eq!((None, &errors, 0), (result.data, &result.errors, result.work.len()));
    // Not reported to the client, so something is wrong.
    assert!(to_result(Err(null()), vec![]).is_err());
    let failure = || Throwable::from(IllegalStateException("broken".into()));
    assert!(to_result(Err(failure()), errors.clone()).is_err());
    assert!(to_result(Err(cancellation("stopped")), errors).unwrap_err().is_cancellation());
}

#[test]
fn work_below_removed_data() {
    let (root, hero) = (group("root", None), group_at("hero", None, &["hero"]));
    let friend = group_at("friend", None, &["hero", "friend"]);
    let work = || vec![task(&[&root]).1, task(&[&hero, &root]).1, task(&[&friend]).1];
    let original = map(json!({ "hero": { "friend": { "x": 1 } } }));
    let retained = |data: Option<JsonValue>| {
        let data = data.map(map);
        let work = retain_for_data(work(), Some(&original), data.as_ref(), &ResultPath::root());
        let groups = |task: &Arc<ExecutionGroupTask>| labels(&task.groups.iter().cloned().collect::<Vec<_>>());
        work.iter().map(groups).collect::<Vec<_>>().join(", ")
    };
    assert_eq!("root, hero root, friend", retained(Some(json!({ "hero": { "friend": {} } }))));
    assert_eq!("root, hero root", retained(Some(json!({ "hero": { "friend": null } }))));
    assert_eq!("root, hero root", retained(Some(json!({ "hero": {} }))));
    assert_eq!("root", retained(Some(json!({ "hero": null }))));
    assert_eq!("root", retained(Some(json!({}))));
    assert_eq!("", retained(None));

    // The object is delivered by another group.
    let work = retain_for_data(work(), Some(&map(json!({}))), Some(&map(json!({}))), &ResultPath::root());
    assert_eq!(3, work.len());
    // Items of lists.
    let item = |index: usize| {
        let path = path(&["list"]).segment(index);
        let group = DeliveryGroup { path, label: Some(index.to_string()), parent: None };
        task(&[&Arc::new(group)]).1
    };
    let data = map(json!({ "list": [null, {}] }));
    let original_list = map(json!({ "list": [{}, {}] }));
    let work = retain_for_data(vec![item(0), item(1)], Some(&original_list), Some(&data), &path(&[]));
    assert_eq!(["/list[1]"], work.iter().map(|task| task.path.to_string()).collect::<Vec<_>>()[..]);
    // A group that does not survive leaves its shared task.
    let shared = task(&[&root, &hero]).1;
    let work = retain_for_data(vec![shared], Some(&original), Some(&map(json!({ "hero": null }))), &path(&[]));
    assert_eq!("root", labels(&work[0].groups.iter().cloned().collect::<Vec<_>>()));
}
