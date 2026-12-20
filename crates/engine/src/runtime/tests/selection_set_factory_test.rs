// Ported from EngineSelectionSetFactoryImplTest.kt. The tests that create selections from a
// DataFetchingEnvironment need an execution context and come with it.
use cortenql_errors::throwable::IllegalArgumentException;
use serde_json::json;

use super::{failure, map, plain_schema};
use crate::api::engine_selection_set::EngineSelectionSetFactory;
use crate::api::selections_parser::parse_selections;
use crate::runtime::select::EngineSelectionSetFactoryImpl;

fn factory() -> EngineSelectionSetFactoryImpl {
    EngineSelectionSetFactoryImpl::new(plain_schema(
        "type Query { node: Node intField: Int }
         interface Node { id: ID! nodeSelf: Node! }
         type Foo implements Node { id: ID! nodeSelf: Node! fooId: ID! fooSelf: Foo! }",
    ))
}

#[test]
fn from_text() {
    let selections = factory().from_text("Foo", "id fooSelf { fooId }", map(json!({}))).unwrap();
    assert_eq!("Foo", selections.type_name());
    assert!(selections.contains_field("Foo", "id").unwrap());
    assert!(selections.contains_field("Foo", "fooSelf").unwrap());
    assert!(!selections.contains_field("Foo", "__typename").unwrap());
    let below = selections.selection_set_for_field("Foo", "fooSelf").unwrap();
    assert!(below.contains_field("Foo", "fooId").unwrap());
    assert!(factory().from_text("Query", "__typename @skip(if:true)", map(json!({}))).unwrap().is_empty());
}

#[test]
fn invalid_text() {
    for (type_name, text) in [("Query", ""), ("UnknownType", "__typename"), ("Query", "{")] {
        failure::<IllegalArgumentException>(factory().from_text(type_name, text, map(json!({}))));
    }
}

#[test]
fn from_parsed() {
    let parsed = |text| parse_selections("Query", text).unwrap();
    let selections = factory().from_parsed(parsed("__typename"), map(json!({}))).unwrap();
    assert_eq!("Query", selections.type_name());
    assert!(selections.contains_field("Query", "__typename").unwrap());
    let skipped = parsed("__typename @skip(if:$skipIf)");
    let selections = factory().from_parsed(skipped, map(json!({ "skipIf": true }))).unwrap();
    assert!(!selections.contains_field("Query", "__typename").unwrap());
    let other = parse_selections("Other", "__typename").unwrap();
    failure::<IllegalArgumentException>(factory().from_parsed(other, map(json!({}))));
}
