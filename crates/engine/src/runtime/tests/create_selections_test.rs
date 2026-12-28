// Ported from EngineSelectionSetFactoryImplTest.kt. The tests that create selections from a
// DataFetchingEnvironment need an execution context and come with it.
use cortenql_errors::throwable::IllegalArgumentException;
use serde_json::json;

use super::{failure, map, plain_schema};
use crate::api::engine_schema::EngineSchema;
use crate::api::selections_parser::parse_selections;
use crate::runtime::select::{create_selections, create_selections_from_text};

fn schema() -> EngineSchema {
    plain_schema(
        "type Query { node: Node intField: Int }
         interface Node { id: ID! nodeSelf: Node! }
         type Foo implements Node { id: ID! nodeSelf: Node! fooId: ID! fooSelf: Foo! }",
    )
}

#[test]
fn from_text() {
    let selections = create_selections_from_text(&schema(), "Foo", "id fooSelf { fooId }", map(json!({}))).unwrap();
    assert_eq!("Foo", selections.type_name());
    assert!(selections.contains_field("Foo", "id").unwrap());
    assert!(selections.contains_field("Foo", "fooSelf").unwrap());
    assert!(!selections.contains_field("Foo", "__typename").unwrap());
    let below = selections.selection_set_for_field("Foo", "fooSelf").unwrap();
    assert!(below.contains_field("Foo", "fooId").unwrap());
    assert!(create_selections_from_text(&schema(), "Query", "__typename @skip(if:true)", map(json!({})))
        .unwrap()
        .is_empty());
}

#[test]
fn invalid_text() {
    for (type_name, text) in [("Query", ""), ("UnknownType", "__typename"), ("Query", "{")] {
        failure::<IllegalArgumentException>(create_selections_from_text(&schema(), type_name, text, map(json!({}))));
    }
}

#[test]
fn from_parsed() {
    let parsed = |text| parse_selections("Query", text).unwrap();
    let selections = create_selections(&schema(), parsed("__typename"), map(json!({}))).unwrap();
    assert_eq!("Query", selections.type_name());
    assert!(selections.contains_field("Query", "__typename").unwrap());
    let skipped = parsed("__typename @skip(if:$skipIf)");
    let selections = create_selections(&schema(), skipped, map(json!({ "skipIf": true }))).unwrap();
    assert!(!selections.contains_field("Query", "__typename").unwrap());
    let other = parse_selections("Other", "__typename").unwrap();
    failure::<IllegalArgumentException>(create_selections(&schema(), other, map(json!({}))));
}
