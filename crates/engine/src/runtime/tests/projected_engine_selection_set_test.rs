// Ported from ProjectedEngineSelectionSetTest.kt. The index must give the same answers as the
// selection set behind it, so most cases compare the two.
use std::any::Any;
use std::sync::Arc;

use cortenql_errors::throwable::IllegalArgumentException;
use serde_json::json;

use super::selection_set_test::SDL;
use super::{failure, map, schema, select, selection};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::runtime::select::{EngineSelectionSetImpl, ProjectedEngineSelectionSet};

fn node(selections: &str) -> EngineSelectionSetImpl {
    select(&schema(&format!("{SDL} directive @test(flag: Boolean) on FIELD")), "Node", selections, json!({}))
}
fn foo(selections: &str) -> Arc<dyn EngineSelectionSet> {
    let projected = node(selections).selection_set_for_type("Foo").unwrap();
    as_projected(&*projected);
    projected
}
#[track_caller]
fn as_projected(selections: &dyn EngineSelectionSet) -> &ProjectedEngineSelectionSet {
    let selections: &dyn Any = selections;
    selections.downcast_ref().expect("a projected selection set")
}

#[test]
fn only_object_types_are_projected() {
    assert_eq!("Foo", foo("id").type_name());
    let interface: Arc<dyn Any + Send + Sync> =
        select(&schema(SDL), "Foo", "id ... on Node { __typename }", json!({})).selection_set_for_type("Node").unwrap();
    assert!(interface.is::<EngineSelectionSetImpl>());
    let same: Arc<dyn Any + Send + Sync> =
        select(&schema(SDL), "Foo", "id", json!({})).selection_set_for_type("Foo").unwrap();
    assert!(same.is::<EngineSelectionSetImpl>());
}

#[test]
fn same_answers_as_the_source() {
    let projected = foo("id aliased:id ... on Foo { id int bar @test(flag: true) foo { int } struct { int } }");
    let source = as_projected(&*projected).source();
    let names = ["id", "aliased", "int", "bar", "foo", "struct", "__typename", "unknown"];
    for name in names {
        for on in ["Foo", "Node"] {
            assert_eq!(source.contains_field(on, name).unwrap(), projected.contains_field(on, name).unwrap());
            let is_selected = source.contains_selection(on, name).unwrap();
            assert_eq!(is_selected, projected.contains_selection(on, name).unwrap());
            assert_eq!(source.resolve_selection(on, name).ok(), projected.resolve_selection(on, name).ok());
            assert_eq!(is_selected, projected.field_directives_of_selection(on, name).unwrap().is_some());
            assert_eq!(
                source.arguments_of_selection(on, name).unwrap(),
                projected.arguments_of_selection(on, name).unwrap()
            );
        }
    }
    // The first selection of a name wins.
    assert_eq!(selection("Node", "id", "id"), projected.resolve_selection("Foo", "id").unwrap());
    assert!(projected.contains_selection("Foo", "aliased").unwrap());
    assert!(!projected.contains_field("Foo", "aliased").unwrap());
    failure::<IllegalArgumentException>(projected.resolve_selection("Foo", "unknown"));

    let directives = projected.field_directives_of_selection("Foo", "bar").unwrap().unwrap();
    assert!(directives.has_directive("test", Some(&|args| args["flag"] == true)).unwrap());
    assert!(!directives.has_directive("missing", None).unwrap());

    assert_eq!(source.selections(), projected.selections());
    let traversable = vec![selection("Foo", "foo", "foo"), selection("Foo", "struct", "struct")];
    assert_eq!(traversable, projected.traversable_selections());
    for name in ["Foo", "Node", "Baz"] {
        assert_eq!(source.requests_type(name).unwrap(), projected.requests_type(name).unwrap());
    }
    assert!(!projected.is_empty() && !projected.is_transitively_empty().unwrap());
    assert!(foo("__typename @skip(if:true)").is_empty());
}

#[test]
fn foreign_type_conditions() {
    let union = select(&schema(SDL), "FooOrStruct", "__typename ... on Foo { id } ... on Struct { int }", json!({}));
    let projected = union.selection_set_for_type("Foo").unwrap();
    assert!(!projected.contains_field("Struct", "int").unwrap());
    assert!(!projected.contains_selection("Struct", "int").unwrap());
}

#[test]
fn equality() {
    let source = node("id ... on Foo { int }");
    let (first, second) =
        (source.selection_set_for_type("Foo").unwrap(), source.selection_set_for_type("Foo").unwrap());
    let sibling = source.selection_set_for_type("Baz").unwrap();
    assert!(*first == *second);
    let backing: &dyn EngineSelectionSet = as_projected(&*first).source();
    assert!(*first == *backing && *backing == *first);
    assert!(*first != *sibling && *sibling != *backing);
    assert!(!first.is_equal(&source) && !source.is_equal(&*first));
}

#[test]
fn selection_set_for_type() {
    let projected = foo("id");
    assert!(*projected == *projected.selection_set_for_type("Foo").unwrap());
    assert_eq!("Node", projected.selection_set_for_type("Node").unwrap().type_name());
    failure::<IllegalArgumentException>(projected.selection_set_for_type("TypeThatDoesNotExist"));
    failure::<IllegalArgumentException>(projected.selection_set_for_type("Bar"));
}

#[test]
fn subselections_are_merged() {
    let projected = foo("... on Foo { struct { __typename } struct { int } a:foo { int } foo { id } }");
    let structs = projected.selection_set_for_field("Foo", "struct").unwrap();
    assert!(
        structs.contains_field("Struct", "__typename").unwrap() && structs.contains_field("Struct", "int").unwrap()
    );
    let aliased = projected.selection_set_for_selection("Foo", "a").unwrap();
    assert!(aliased.contains_field("Foo", "int").unwrap() && !aliased.contains_field("Foo", "id").unwrap());
    let plain = projected.selection_set_for_selection("Foo", "foo").unwrap();
    assert!(plain.contains_field("Foo", "id").unwrap() && !plain.contains_field("Foo", "int").unwrap());
}

#[test]
fn add_variables_keeps_the_projection() {
    let projected = foo("... on Foo { id @skip(if:$var) int }");
    assert!(projected.contains_selection("Foo", "id").unwrap());
    let updated = projected.add_variables(&map(json!({ "var": true }))).unwrap();
    as_projected(&*updated);
    assert!(!updated.contains_selection("Foo", "id").unwrap());
    assert!(updated.contains_field("Foo", "int").unwrap());
    assert!(updated.conditionally_excluded_result_keys().contains("id"));
}
