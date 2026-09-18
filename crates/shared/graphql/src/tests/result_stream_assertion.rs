// Draft only. Source core/shared/graphql/src/testFixtures/kotlin/viaduct/graphql/test/ResultStreamAssertion.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamErrorComparison {
    EXACT,
    PATHS
}

// Kotlin line 13
pub fn assert_valid_defer_stream(receiver: Vec<HashMap<String, Option<KotlinAny>>>) {
    summarize_stream(todo!("translate CallExpression at Kotlin line 15"), StreamErrorComparison::exact, true);
}

// Kotlin line 18
pub fn assert_json_stream(receiver: Vec<HashMap<String, Option<KotlinAny>>>, expected_json: String, errors: StreamErrorComparison, delivery_order: Vec<(Vec<KotlinAny>, Vec<KotlinAny>)>, shared_fields: HashMap<Vec<KotlinAny>, HashSet<String>>) {
    let expected = todo!("translate TryExpression at Kotlin line 28");
    let expected_stream = summarize_stream(expected.to_list(), errors, false);
    let actual_stream = summarize_stream(todo!("translate CallExpression at Kotlin line 34"), errors, true);
    assert_eq!(expected_stream.summary, actual_stream.summary, "Stream delivery (ignoring batching, sibling order, and IDs)".to_owned());
    assert_delivery_groups(expected_stream, actual_stream, shared_fields);
    delivery_order.todo!("translate CallExpression at Kotlin line 41");
}

// Kotlin line 50
#[derive(Debug, Clone, PartialEq)]
pub struct DeliveryGroup {
    pub path: Vec<KotlinAny>,
    pub label: Option<String>,
    pub initial: bool,
}

impl DeliveryGroup {
    pub fn new(path: Vec<KotlinAny>, label: Option<String>, initial: bool) -> Self {
        Self { path, label, initial }
    }
}

// Kotlin line 52
#[derive(Debug, Clone, PartialEq)]
pub struct DeliveredError {
    pub location: String,
    pub error: JsonNode,
}

impl DeliveredError {
    pub fn new(location: String, error: JsonNode) -> Self {
        Self { location, error }
    }
}

// Kotlin line 54
#[derive(Debug, Clone, PartialEq)]
pub struct GroupObservation {
    pub group: DeliveryGroup,
    pub fields: HashSet<Vec<KotlinAny>>,
    pub errors: HashMap<DeliveredError, i32>,
}

impl GroupObservation {
    pub fn new(group: DeliveryGroup, fields: HashSet<Vec<KotlinAny>>, errors: HashMap<DeliveredError, i32>) -> Self {
        Self { group, fields, errors }
    }
}

// Kotlin line 60
#[derive(Debug, Clone, PartialEq)]
pub struct StreamSummary {
    pub incremental: bool,
    pub initial_data: Option<JsonNode>,
    pub initial_extensions: Option<JsonNode>,
    pub final_data: Option<JsonNode>,
    pub errors: HashMap<DeliveredError, i32>,
}

impl StreamSummary {
    pub fn new(incremental: bool, initial_data: Option<JsonNode>, initial_extensions: Option<JsonNode>, final_data: Option<JsonNode>, errors: HashMap<DeliveredError, i32>) -> Self {
        Self { incremental, initial_data, initial_extensions, final_data, errors }
    }
}

// Kotlin line 68
#[derive(Debug, Clone, PartialEq)]
pub struct StreamObservation {
    pub summary: StreamSummary,
    pub groups: HashMap<String, GroupObservation>,
    pub owners: HashMap<Vec<KotlinAny>, String>,
    pub delivery_positions: HashMap<Vec<KotlinAny>, i32>,
}

impl StreamObservation {
    pub fn new(summary: StreamSummary, groups: HashMap<String, GroupObservation>, owners: HashMap<Vec<KotlinAny>, String>, delivery_positions: HashMap<Vec<KotlinAny>, i32>) -> Self {
        Self { summary, groups, owners, delivery_positions }
    }
}

// Kotlin line 75
fn assert_delivery_groups(expected: StreamObservation, actual: StreamObservation, shared_fields: HashMap<Vec<KotlinAny>, HashSet<String>>) {
    shared_fields.todo!("translate CallExpression at Kotlin line 80");
    todo!("translate NamedFunction at Kotlin line 86");
    let expected_groups = expected.groups.entries.to_list();
    let actual_groups = actual.groups.values.to_list();
    assert_eq!(expected_groups.len(), actual_groups.len(), "Pending group count".to_owned());
    let candidates = expected_groups.todo!("translate CallExpression at Kotlin line 91");
    let matched = HashMap::new();
    todo!("translate NamedFunction at Kotlin line 104");
    expected_groups.indices.todo!("translate CallExpression at Kotlin line 118");
}

// Kotlin line 126
fn summarize_stream(chunks: Vec<JsonNode>, error_comparison: StreamErrorComparison, validate_messages: bool) -> StreamObservation {
    assert!(chunks.is_not_empty(), "Execution must produce a result".to_owned());
    let initial = chunks.first();
    let data = todo!("translate SafeQualifiedExpression at Kotlin line 133");
    let initial_data = todo!("translate SafeQualifiedExpression at Kotlin line 134");
    let active = HashMap::new();
    let groups = HashMap::new();
    let errors = vec![];
    let group_errors = HashMap::new();
    let owners = HashMap::new();
    let positions = HashMap::new();
    let mut position = 0;
    todo!("translate NamedFunction at Kotlin line 143");
    todo!("translate SafeQualifiedExpression at Kotlin line 155");
    todo!("translate NamedFunction at Kotlin line 157");
    todo!("translate NamedFunction at Kotlin line 175");
    read_errors(initial, "initial".to_owned());
    let incremental = initial.has("hasNext".to_owned());
    if !incremental {
        assert_eq!(1, chunks.len(), "A standard response must be the only result".to_owned());
        assert_false(initial.has("pending".to_owned()) || initial.has("incremental".to_owned()) || initial.has("completed".to_owned()));
    } else {
        chunks.todo!("translate CallExpression at Kotlin line 192");
        assert!(active.is_empty(), format!("All pending IDs must complete before the stream closes: {}", active));
    };
    return StreamObservation::new(StreamSummary::new(incremental, initial_data, initial.get("extensions".to_owned()), data, errors.todo!("translate CallExpression at Kotlin line 241").each_count()), groups.todo!("translate CallExpression at Kotlin line 242"), owners, positions);
}

// Kotlin line 250
fn required_id(receiver: JsonNode) -> String {
    assert!(path("id".to_owned()).is_textual, format!("ID must be a string: {}", this));
    return path("id".to_owned()).text_value();
}

// Kotlin line 255
fn response_path(receiver: JsonNode) -> Vec<KotlinAny> {
    assert!(is_array, format!("Path must be an array: {}", this));
    return todo!("translate CallExpression at Kotlin line 257");
}
