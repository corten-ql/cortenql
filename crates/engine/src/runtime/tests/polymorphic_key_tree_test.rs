// Ported from PolymorphicKeyTreeTest.kt.
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use apollo_compiler::Name;
use serde_json::json;

use super::execution_test_helpers::Setup;
use super::mat_parameters_test::capture;
use super::{key, key_with, map};
use crate::runtime::execution::object_engine_result::Key;
use crate::runtime::execution::parameters::{ExecutionParameters, PlanParameters};
use crate::runtime::mat::{filter_plan, key_tree, key_tree_below, FilterResult, KeyTree, OutputFilter, PlanContext};
use crate::runtime::query_plan::{Selection, SelectionSet};

/// Sections within sections. Every level has the same selections for five types of containers.
struct Fixture {
    parameters: Arc<ExecutionParameters>,
    depth: usize,
}
impl Fixture {
    async fn new(depth: usize, section_types: usize, merged: bool) -> Self {
        let mut sdl = "type Query { article: Article }
            type Article { sections: [ISectionDataContainer] }
            interface ISectionDataContainer { sectionId: String sectionData: SectionV2 }
            type NestedSection { sections: [ISectionDataContainer] }
            type TextSection { text(n: Int): String }
            union SectionV2 = NestedSection | TextSection"
            .to_owned();
        let unused = section_types - 2;
        sdl.extend((0..unused).map(|index| format!(" | UnusedSection{index}")));
        sdl.extend((0..unused).map(|index| format!(" type UnusedSection{index} {{ unused: String }}")));
        let container = "implements ISectionDataContainer { sectionId: String sectionData: SectionV2 }";
        sdl.extend((0..5).map(|index| format!(" type Container{index} {container}")));

        let mut query = "query ($includeText: Boolean! = true, $value: Int! = 7) {
            article { sections { ...Selection0 } } }"
            .to_owned();
        for level in 0..depth {
            let nested = match level + 1 < depth {
                true => format!("... on NestedSection {{ sections {{ ...Selection{} }} }}", level + 1),
                false => String::new(),
            };
            let again = if merged { "sectionData { __typename }" } else { "" };
            query += &format!(
                " fragment Selection{level} on ISectionDataContainer {{ __typename sectionId sectionData {{
                    __typename ... on TextSection {{ value: text(n: $value) @include(if: $includeText) }} {nested} }}
                    {again} }}"
            );
        }
        Self { parameters: capture(Setup::new(&sdl), "Query.article", &query).await, depth }
    }
    fn coverage(&self, value: i32, include_text: bool) -> KeyTree {
        let variables = Arc::new(map(json!({ "value": value, "includeText": include_text })));
        let plan = PlanParameters { coerced_variables: variables, ..PlanParameters::clone(&self.parameters.plan) };
        let parameters = self.parameters.with_plan(plan);
        key_tree_below(&parameters, parameters.field().unwrap(), &own_fields()).unwrap()
    }
    #[track_caller]
    fn check(&self, tree: &KeyTree, value: i32, include_text: bool, has_ids: bool) {
        let container_keys = if has_ids { &["sectionId", "sectionData"][..] } else { &["sectionData"] };
        let mut containers = tree.subtree_for_key("Article", &key("sections"));
        for level in 0..self.depth {
            let is_last = level + 1 == self.depth;
            assert_eq!(5, containers.keys_by_type().len());
            let section = containers.subtree_for_key("Container0", &key("sectionData"));
            for index in 0..5 {
                let type_name = format!("Container{index}");
                let keys = containers.response_keys_for_type(&type_name);
                let keys: HashSet<_> = keys.iter().map(Name::as_str).collect();
                assert_eq!(container_keys.iter().copied().collect::<HashSet<_>>(), keys);
                let other = containers.subtree_for_key(&type_name, &key("sectionData"));
                assert!(other.same(&section), "not shared at level {level}");
            }
            let text = key_with("text", Some("value"), json!({ "n": value }));
            assert_eq!(include_text, section.contains_key("TextSection", &text));
            let expected = [include_text.then_some("TextSection"), (!is_last).then_some("NestedSection")];
            let types: HashSet<_> = section.keys_by_type().keys().map(Name::as_str).collect();
            assert_eq!(expected.into_iter().flatten().collect::<HashSet<_>>(), types);
            containers = section.subtree_for_key("NestedSection", &key("sections"));
        }
    }
}
/// No field has a resolver.
fn own_fields() -> OutputFilter {
    OutputFilter::for_field(Arc::new(|_, _| false))
}

/// The number of different trees in this one.
fn trees(tree: &KeyTree) -> usize {
    let mut seen = HashSet::new();
    let mut to_visit = vec![tree];
    while let Some(tree) = to_visit.pop() {
        if seen.insert(tree.address()) {
            to_visit.extend(tree.keys_by_type().values().flat_map(|fields| fields.values()));
        }
    }
    seen.len()
}
fn selection_sets(set: &Arc<SelectionSet>) -> usize {
    let mut seen = HashSet::new();
    let mut to_visit = vec![set];
    while let Some(set) = to_visit.pop() {
        if !seen.insert(Arc::as_ptr(set)) {
            continue;
        }
        for selection in &set.selections {
            match selection {
                Selection::Field(field) => to_visit.extend(&field.selection_set),
                Selection::InlineFragment(fragment) => to_visit.push(&fragment.selection_set),
                Selection::FragmentSpread(_) => panic!("a spread is not expected"),
            }
        }
    }
    seen.len()
}

/// Otherwise the size would grow with every combination of types on the way.
#[tokio::test]
async fn deep_and_wide_trees_stay_shared() {
    let fixture = Fixture::new(7, 916, true).await;
    let (first, second) = (fixture.coverage(7, true), fixture.coverage(9, true));
    fixture.check(&first, 7, true, true);
    assert!(trees(&first) <= 24);
    fixture.check(&first.plus(&first), 7, true, true);
    assert!(first.minus(&first).is_empty());

    let union = first.plus(&second);
    assert!(trees(&union) <= 24);
    fixture.check(&union.minus(&second), 7, true, false);
    fixture.check(&union.intersect(&first), 7, true, true);
    assert_eq!(first, fixture.coverage(7, true));
    assert!(format!("{first:?}").len() < 20000);

    let parameters = &fixture.parameters;
    let source = parameters.field().unwrap().selection_set().unwrap().unwrap().clone();
    let context = PlanContext::new(parameters);
    let projected = Arc::new(filter_plan(&parameters.plan.query_plan, &first, &context, &source, None).unwrap());
    let rebuilt = key_tree(&projected, parameters, &projected.selection_set, None).unwrap();
    let rebuilt = rebuilt.filter(&own_fields()).without_empty_type_branches();
    fixture.check(&rebuilt, 7, true, true);
    assert_eq!(first, rebuilt);
    let variables: HashSet<_> = projected.variable_definitions.iter().map(|variable| variable.name.as_str()).collect();
    assert_eq!(HashSet::from(["value", "includeText"]), variables);
    assert!(selection_sets(&projected.selection_set) < 120);
    assert!(!projected.selection_set.to_ast(parameters.request.active_schema.schema()).is_empty());
}

#[tokio::test]
async fn filters_visit_shared_trees_once() {
    let tree = Fixture::new(7, 8, false).await.coverage(7, true);
    let visits = AtomicUsize::new(0);
    let filter = |_: &Name, _: &Key, top_level: bool| {
        visits.fetch_add(1, Ordering::Relaxed);
        if top_level {
            FilterResult::KeepAndRecurse
        } else {
            FilterResult::KeepWithoutChildren
        }
    };
    let filtered = tree.filter(&filter).without_empty_type_branches();
    assert_eq!(11, visits.load(Ordering::Relaxed));
    assert_eq!(3, trees(&filtered));
}

#[tokio::test]
async fn nested_trees_are_shared() {
    let fixture = Fixture::new(3, 24, false).await;
    let tree = fixture.coverage(7, true);
    fixture.check(&tree, 7, true, true);
    assert!(trees(&tree) <= 12);
}

#[tokio::test]
async fn trees_are_not_reused_for_other_variables() {
    let fixture = Fixture::new(2, 8, false).await;
    let trees = [(7, true), (9, true), (7, false)].map(|(value, text)| (fixture.coverage(value, text), value, text));
    for (tree, value, include_text) in trees {
        fixture.check(&tree, value, include_text, true);
    }
}
