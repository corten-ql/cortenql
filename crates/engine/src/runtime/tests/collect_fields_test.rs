// Ported from CollectFieldsTest.kt and CollectSubfieldsTest.kt. Most tests compare the collected
// fields as text, see `describe`.
use std::sync::{Arc, Mutex};

use apollo_compiler::Name;
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use cortenql_graphql::ast_node::parse_document;
use serde_json::{json, Value as JsonValue};

use super::defer_usage_test::usage;
use super::mock_registry::MockRegistry;
use super::{failure, map, name, plain_schema};
use crate::api::engine_schema::EngineSchema;
use crate::runtime::execution::collect_fields::{
    CachedCollectFields, CachedCollectSubfields, CollectContext, CollectFields, CollectSubfields, Collected,
    CollectedField, DefaultCollectFields, DefaultCollectSubfields, FieldDetails, KnownFields,
};
use crate::runtime::incremental::defer::{DeferUsage, DeferUsageSet, ExecutionPlan};
use crate::runtime::query_plan::factory::{DefaultQueryPlanFactory, Parameters, QueryPlanFactory};
use crate::runtime::query_plan::{Field, QueryPlan, Selection, SelectionSet};

/// A plan, and what is needed to collect from it.
struct Fixture {
    plan: Arc<QueryPlan>,
    ctx: CollectContext,
}
impl Fixture {
    fn new(sdl: &str, query: &str) -> Self {
        Self::with(sdl, query, MockRegistry::default())
    }
    fn with(sdl: &str, query: &str, registry: MockRegistry) -> Self {
        let schema = plain_schema(sdl);
        let parameters = Parameters::new(query, schema.clone(), Arc::new(registry));
        let document = parse_document(query).unwrap();
        let plan = DefaultQueryPlanFactory.build(&parameters, &document, None, None, false).unwrap();
        let ctx = CollectContext {
            schema,
            variables: Arc::default(),
            fragments: plan.fragments.clone(),
            incremental_execution_enabled: true,
        };
        Self { plan, ctx }
    }
    fn variables(&self, variables: JsonValue) -> CollectContext {
        CollectContext { variables: Arc::new(map(variables)), ..self.ctx.clone() }
    }
    fn not_incremental(mut self) -> Self {
        self.ctx.incremental_execution_enabled = false;
        self
    }
    fn root(&self, collector: &dyn CollectFields, variables: JsonValue) -> Arc<Collected> {
        let set = &self.plan.selection_set;
        collector.collect(&self.variables(variables), set, &set.parent_type, None).unwrap()
    }
    /// Collects the selections of the first field for an object of this type.
    fn below(
        &self,
        collector: &dyn CollectFields,
        object_type: &str,
        variables: JsonValue,
        usage: Option<&Arc<DeferUsage>>,
    ) -> Arc<Collected> {
        let set = self.fields()[0].selection_set.clone().unwrap();
        collector.collect(&self.variables(variables), &set, &name(object_type), usage).unwrap()
    }
    fn fields(&self) -> Vec<Arc<Field>> {
        fields(&self.plan.selection_set)
    }
}
fn fields(set: &SelectionSet) -> Vec<Arc<Field>> {
    let field = |selection: &Selection| match selection {
        Selection::Field(field) => Some(field.clone()),
        _ => None,
    };
    set.selections.iter().filter_map(field).collect()
}

/// Like `a(-) b(A,A/B) | A A/B !`. Each response key has the `@defer` of every occurrence, with `-`
/// for none and `_` for one without a label. New usages follow, and `!` stands for an enabled one.
fn describe(collected: &Collected) -> String {
    let field = |(key, field): (&Name, &Arc<CollectedField>)| {
        let usages: Vec<_> = field.occurrences().iter().map(|one| path(one.defer_usage.as_ref())).collect();
        format!("{key}({})", usages.join(","))
    };
    let mut parts: Vec<_> = collected.fields.iter().map(field).collect();
    if !collected.new_defer_usages.is_empty() {
        parts.push("|".into());
        parts.extend(collected.new_defer_usages.iter().map(|usage| path(Some(usage))));
    }
    parts.extend(collected.enabled_defer.is_some().then(|| "!".into()));
    parts.join(" ")
}
fn path(usage: Option<&Arc<DeferUsage>>) -> String {
    let Some(usage) = usage else { return "-".into() };
    let label = usage.defer.label.as_deref().unwrap_or("_");
    match &usage.parent {
        Some(parent) => format!("{}/{label}", path(Some(parent))),
        None => label.into(),
    }
}
/// Collects at the root, with and without a cache.
#[track_caller]
fn check(sdl: &str, query: &str, variables: JsonValue, expected: &str) {
    let fixture = Fixture::new(sdl, query);
    for collector in collectors() {
        assert_eq!(describe(&fixture.root(&*collector, variables.clone())), expected, "{query}");
    }
}
fn collectors() -> [Arc<dyn CollectFields>; 2] {
    [Arc::new(DefaultCollectFields), Arc::new(CachedCollectFields::default())]
}

/// Remembers the usages it was called with.
#[derive(Default)]
struct Recording(Mutex<Vec<Option<Arc<DeferUsage>>>>);
impl CollectFields for Recording {
    fn collect(
        &self,
        ctx: &CollectContext,
        selection_set: &Arc<SelectionSet>,
        object_type: &Name,
        defer_usage: Option<&Arc<DeferUsage>>,
    ) -> Result<Arc<Collected>, Throwable> {
        self.0.lock().unwrap().push(defer_usage.cloned());
        DefaultCollectFields.collect(ctx, selection_set, object_type, defer_usage)
    }
}
fn recorded_cache() -> (Arc<Recording>, CachedCollectFields) {
    let recording = Arc::new(Recording::default());
    (recording.clone(), CachedCollectFields::new(recording))
}

const XY: &str = "type Query { x(id: ID): Int, y: Int, z: Int, obj: Query }";

#[test]
fn order_and_conditions() {
    let query = "{ z: x ...F y a: x z: x } fragment F on Query { a: x z: x }";
    check(XY, query, json!({}), "z(-,-,-) a(-,-) y(-)");
    check(XY, "{ x @skip(if: $var) }", json!({"var": true}), "");
    check(XY, "{ ... { x } }", json!({}), "x(-)");
    check(XY, "{ ...F, ...F } fragment F on Query { x }", json!({}), "x(-)");

    // The occurrences are those of the document, in order.
    let fixture = Fixture::new(XY, query);
    let root = fixture.fields();
    let in_fragment = fields(&fixture.plan.fragments.get("F").unwrap().selection_set);
    let collected = fixture.root(&DefaultCollectFields, json!({}));
    let occurrences = collected.fields["z"].occurrences();
    for (occurrence, expected) in occurrences.iter().zip([&root[0], &in_fragment[1], &root[3]]) {
        assert!(occurrence.field.field.ptr_eq(&expected.field));
    }
    assert_eq!(collected.fields["z"].response_key(), "z");
    assert_eq!(collected.fields["z"].field_name(), "x");
    assert_eq!(collected.fields["z"].alias().unwrap(), "z");
}

#[test]
fn failures() {
    let fixture = Fixture::new(XY, "{ x @skip(if: $var) }");
    let set = &fixture.plan.selection_set;
    let error = failure::<IllegalStateException>(DefaultCollectFields.collect(&fixture.ctx, set, &name("Query"), None));
    assert_eq!((*error).to_string(), "Could not collect selection: x @skip(if: $var)");

    let mut fixture = Fixture::new(XY, "{ ...F } fragment F on Query { x }");
    fixture.ctx.fragments.map = Arc::default();
    for collector in collectors() {
        let result = collector.collect(&fixture.ctx, &fixture.plan.selection_set, &name("Query"), None);
        let error = failure::<IllegalArgumentException>(result);
        assert_eq!((*error).to_string(), "Fragment `F` is not defined");
    }
}

#[test]
fn merged_selection_sets() {
    let fixture = Fixture::new(XY, "{ obj { x } obj { obj { x } } }");
    let found = fixture.fields();
    let merge = |occurrences: &[&Arc<Field>]| {
        let details = occurrences.iter().map(|field| FieldDetails { field: (*field).clone(), defer_usage: None });
        CollectedField::new(details.collect(), fixture.ctx.schema.clone())
    };
    let set = |field: &Arc<Field>| field.selection_set.clone().unwrap();

    // One set is used as it is, no matter how often it occurs.
    for count in [1, 4096] {
        let merged = merge(&vec![&found[0]; count]);
        assert_eq!(merged.occurrences().len(), count);
        assert!(Arc::ptr_eq(merged.selection_set().unwrap().unwrap(), &set(&found[0])));
    }

    // Different sets are merged once each, even if they are equal.
    let mut copy = Field::clone(&found[0]);
    copy.selection_set = Some(Arc::new(SelectionSet::clone(&set(&found[0]))));
    let merged = merge(&[&found[0], &found[1], &found[0], &Arc::new(copy), &found[1]]);
    let keys: Vec<_> = fields(merged.selection_set().unwrap().unwrap()).iter().map(|f| f.result_key.clone()).collect();
    assert_eq!(keys, ["x", "obj", "x"]);
    let again = merged.selection_set().unwrap().unwrap();
    assert!(Arc::ptr_eq(merged.selection_set().unwrap().unwrap(), again));

    let mut leaf = Field::clone(&found[0]);
    leaf.selection_set = None;
    let leaf = Arc::new(leaf);
    assert!(merge(&[&leaf, &leaf]).selection_set().unwrap().is_none());
    for occurrences in [[&leaf, &found[0]], [&found[0], &leaf]] {
        let error = failure::<IllegalStateException>(merge(&occurrences).selection_set());
        assert_eq!((*error).to_string(), "Cannot merge fields with different subselection flavors");
    }
}

#[test]
fn merges_an_interface_with_its_implementation() {
    let sdl = "type Query { configuration: Sections }
        interface Sections { metadata: SectionsMetadata }
        interface SectionsMetadata { pageTitle: String }
        type MediationSections implements Sections { metadata: MediationMetadata }
        type MediationMetadata implements SectionsMetadata { pageTitle: String, prefillValues: String }";
    let query = "{ configuration {
        ... on Sections { sectionMetadata: metadata { pageTitle } }
        ... on MediationSections { sectionMetadata: metadata { prefillValues } }
    } }";
    let fixture = Fixture::new(sdl, query);
    let collected = fixture.below(&DefaultCollectFields, "MediationSections", json!({}), None);
    let merged = collected.fields["sectionMetadata"].selection_set().unwrap().unwrap();
    assert_eq!(merged.parent_type, "MediationMetadata");
    let names: Vec<_> = fields(merged).iter().map(|field| field.field.name.clone()).collect();
    assert_eq!(names, ["pageTitle", "prefillValues"]);
}

#[test]
fn child_plans() {
    let origins = |collected: &Collected, key: &str| -> Vec<String> {
        let plans = collected.fields[key].child_plans().iter();
        plans
            .map(|plan| format!("{}.{}:{}", plan.origin_coordinate.0, plan.origin_coordinate.1, plan.parent_type))
            .collect()
    };

    let sdl = "type Query { node: Node } interface Node { id: ID! }
        type HiveTable implements Node { id: ID!, urn: String } type OtherNode implements Node { id: ID! }";
    let registry = || {
        let registry = MockRegistry::default();
        let registry = registry.field_checker_on("Query", "OtherNode.id", "node { __typename }", vec![]);
        registry.field_checker("HiveTable.id", "urn", vec![])
    };
    let fixture = Fixture::with(sdl, "{ node { id ... on HiveTable { urn } } }", registry());
    let ids = |fixture: &Fixture, object_type: &str| {
        let mut ids = origins(&fixture.below(&DefaultCollectFields, object_type, json!({}), None), "id");
        ids.sort();
        ids
    };
    assert_eq!(ids(&fixture, "HiveTable"), ["HiveTable.id:HiveTable"]);
    assert_eq!(ids(&fixture, "OtherNode"), ["OtherNode.id:Query"]);

    let registry = MockRegistry::default().field_checker("Query.x", "z", vec![]);
    let fixture = Fixture::with(XY, "{ x }", registry);
    assert_eq!(origins(&fixture.root(&DefaultCollectFields, json!({})), "x"), ["Query.x:Query"]);
}

#[test]
fn defer_usages() {
    let none = json!({});
    for (query, expected) in [
        ("{ ... @defer { x } }", "x(_) | _ !"),
        ("{ ... @defer(label: \"later\") { x } }", "x(later) | later !"),
        ("{ ... @defer { ... @defer { x } } }", "x(_/_) | _ _/_ !"),
        ("{ ... @defer { ... @defer(if: false) { x } } }", "x(_) | _ !"),
        ("{ obj { ... @defer { x } } }", "obj(-)"),
        ("{ ... @defer { x } x }", "x(_,-) | _ !"),
        // Conditions. Only `false` disables a `@defer`.
        ("{ ... @defer(if: true) { x } }", "x(_) | _ !"),
        ("{ ... @defer(if: false) { x } }", "x(-)"),
        ("{ ... @defer(if: null) { x } }", "x(_) | _ !"),
        ("{ ... @defer(if: $enabled) { x } }", "x(_) | _ !"),
        // Fragments that are left out
        ("{ ... @skip(if: true) @defer { x } }", ""),
        ("{ ...F @include(if: false) @defer } fragment F on Query { x }", ""),
        ("{ ...F @include(if: false) @defer ...F } fragment F on Query { x }", "x(-)"),
        // Repeated spreads
        ("{ ... @defer { ...F ...F } } fragment F on Query { x }", "x(_) | _ !"),
        ("{ ... @defer { ...F ... @defer { ...F } } } fragment F on Query { x }", "x(_,_/_) | _ _/_ !"),
        ("{ ... @defer { ...F } ... @defer { ...F } } fragment F on Query { x }", "x(_,_) | _ _ !"),
        ("{ ...F ...F @defer } fragment F on Query { x }", "x(-) !"),
        ("{ ...F @defer ...F } fragment F on Query { x }", "x(_,-) | _ !"),
        ("{ ...F ... @defer { ...F } } fragment F on Query { x }", "x(-) | _ !"),
        ("{ ...F @defer ...F @defer } fragment F on Query { x }", "x(_,_) | _ _ !"),
        // The inner `@defer` is the same one, so it is only visited once.
        (
            "{ ... @defer(label: \"A\") { ...F } ... @defer(label: \"B\") { ...F } }
             fragment F on Query { ...G @defer(label: \"shared\") } fragment G on Query { x }",
            "x(A/shared) | A A/shared B !",
        ),
    ] {
        check(XY, query, none.clone(), expected);
    }
    let query = "{ ... @defer(if: $enabled) { x } }";
    check(XY, query, json!({"enabled": true}), "x(_) | _ !");
    check(XY, query, json!({"enabled": false}), "x(-)");
    check(XY, query, json!({"enabled": null}), "x(_) | _ !");
    let query = "{ ... @skip(if: $skip) @defer { x } }";
    check(XY, query, json!({"skip": true}), "");

    // Two directives without a label are still different.
    let fixture = Fixture::new(XY, "{ ...F @defer ...F @defer } fragment F on Query { x }");
    let usages = &fixture.root(&DefaultCollectFields, json!({})).new_defer_usages;
    assert_ne!(usages[0].defer, usages[1].defer);
}

#[test]
fn defer_on_other_types() {
    let sdl = "type Query { node: Node } interface Node { x: Int }
        type A implements Node { x: Int } type B implements Node { x: Int }";
    for query in ["{ node { ... on A @defer { x } } }", "{ node { ...F @defer } } fragment F on A { x }"] {
        let fixture = Fixture::new(sdl, query);
        assert_eq!(describe(&fixture.below(&DefaultCollectFields, "B", json!({}), None)), "");
        assert_eq!(describe(&fixture.below(&DefaultCollectFields, "A", json!({}), None)), "x(_) | _ !");
    }
}

#[test]
fn inherited_defer() {
    let parent = usage(Some("P"), Some(&usage(Some("A"), None)));
    for (query, expected, not_incremental) in [
        ("{ obj { x ...F ... on Query { z } } } fragment F on Query { y }", "x(A/P) y(A/P) z(A/P)", "x(-) y(-) z(-)"),
        (
            "{ obj { x ... @defer(label: \"I\") { y } ...F @defer(label: \"S\") } } fragment F on Query { z }",
            "x(A/P) y(A/P/I) z(A/P/S) | A/P/I A/P/S !",
            "x(-) y(-) z(-) !",
        ),
        (
            "{ obj { ... @defer(if: false) { x } ...F @defer(if: false) } } fragment F on Query { y }",
            "x(A/P) y(A/P)",
            "x(-) y(-)",
        ),
    ] {
        for collector in collectors() {
            let fixture = Fixture::new(XY, query);
            let collected = fixture.below(&*collector, "Query", json!({}), Some(&parent));
            assert_eq!(describe(&collected), expected);
            let fixture = fixture.not_incremental();
            let collected = fixture.below(&*collector, "Query", json!({}), Some(&parent));
            assert_eq!(describe(&collected), not_incremental);
        }
    }
    let fixture = Fixture::new(XY, "{ ...F @defer ...F @defer } fragment F on Query { x }").not_incremental();
    assert_eq!(describe(&fixture.root(&DefaultCollectFields, json!({}))), "x(-) !");
}

#[test]
fn defer_usages_are_equal_if_the_directive_and_label_are() {
    let fixture = Fixture::new(XY, "{ ... @defer(label: $label) { x y @include(if: $includeY) } }");
    for collector in collectors() {
        let collect = |label: JsonValue, include: bool| {
            let collected = fixture.root(&*collector, json!({"label": label, "includeY": include}));
            (describe(&collected), collected.new_defer_usages[0].clone())
        };
        let first = collect(json!("first"), true);
        let filtered = collect(json!("first"), false);
        let second = collect(json!("second"), true);
        assert_eq!(first.0, "x(first) y(first) | first !");
        assert_eq!(filtered.0, "x(first) | first !");
        assert_eq!(first.1, filtered.1);
        assert_ne!(first.1, second.1);
        assert_eq!(collect(JsonValue::Null, true).0, "x(_) y(_) | _ !");
        assert_eq!(first.1, collect(json!("first"), true).1);
    }
    let fixture = Fixture::new(XY, "{ ... @defer { x } }");
    let [a, b] = collectors().map(|collector| fixture.root(&*collector, json!({})).new_defer_usages[0].clone());
    assert_eq!(a, b);
}

/// Asserts which of these variables give the same result as the first ones.
#[track_caller]
fn check_cache(sdl: &str, query: &str, below: Option<&str>, variables: [(JsonValue, &str); 3], same: [bool; 2]) {
    let fixture = Fixture::new(sdl, query);
    let cache = CachedCollectFields::default();
    let results = variables.map(|(variables, expected)| {
        let collect = || match below {
            Some(object_type) => fixture.below(&cache, object_type, variables.clone(), None),
            None => fixture.root(&cache, variables.clone()),
        };
        let result = collect();
        assert_eq!(describe(&result), expected, "{query}");
        assert!(Arc::ptr_eq(&result, &collect()));
        result
    });
    assert_eq!([&results[1], &results[2]].map(|other| Arc::ptr_eq(&results[0], other)), same, "{query}");
}

#[test]
fn cache_depends_on_the_variables_of_conditions() {
    check_cache(
        XY,
        "{ x(id: $id) @include(if: $on), y @skip(if: $on) }",
        None,
        [
            (json!({"on": true, "id": "1"}), "x(-)"),
            (json!({"on": true, "id": "2"}), "x(-)"),
            (json!({"on": false, "id": "1"}), "y(-)"),
        ],
        [true, false],
    );
    check_cache(
        XY,
        "{ y ...F @skip(if: $spread) } fragment F on Query { x @include(if: $field) }",
        None,
        [
            (json!({"spread": false, "field": true}), "y(-) x(-)"),
            (json!({"spread": false, "field": false}), "y(-)"),
            (json!({"spread": true, "field": true}), "y(-)"),
        ],
        [false, false],
    );
    // A condition on the definition is not valid and has no effect, but the cache does not rely on that.
    check_cache(
        XY,
        "{ ...F } fragment F on Query @include(if: $on) { x }",
        None,
        [(json!({"on": true}), "x(-)"), (json!({"on": true, "id": "1"}), "x(-)"), (json!({"on": false}), "x(-)")],
        [true, false],
    );
    // The condition of the field itself
    check_cache(
        "type Query { user(id: ID): User } type User { id: ID, name: String }",
        "query($on: Boolean!, $id: ID) { user(id: $id) @include(if: $on) { id name } }",
        Some("User"),
        [
            (json!({"on": true, "id": "1"}), "id(-) name(-)"),
            (json!({"on": true, "id": "2"}), "id(-) name(-)"),
            (json!({"on": false, "id": "1"}), ""),
        ],
        [true, false],
    );
    // Fragments of another type do not matter.
    check_cache(
        "type Query { node: Node } interface Node { id: ID }
         type User implements Node { id: ID, name: String } type Listing implements Node { id: ID }",
        "{ node { id ...F } } fragment F on User { name @include(if: $on) }",
        Some("Listing"),
        [(json!({"on": true}), "id(-)"), (json!({"on": false}), "id(-)"), (json!({}), "id(-)")],
        [true, true],
    );
    for query in [
        "{ ...W } fragment W on Query { ...F @defer(if: $on) } fragment F on Query { x }",
        "{ ...F } fragment F on Query { ... @defer(if: $on) { x } }",
    ] {
        let variables =
            [(json!({"on": false}), "x(-)"), (json!({"on": true}), "x(_) | _ !"), (json!({}), "x(_) | _ !")];
        check_cache(XY, query, None, variables, [false, false]);
    }
    check_cache(
        XY,
        "{ ... @defer { x(id: $id) } }",
        None,
        [(json!({"id": "1"}), "x(_) | _ !"), (json!({"id": "2"}), "x(_) | _ !"), (json!({}), "x(_) | _ !")],
        [true, true],
    );
    // A `@defer` below a field only matters there.
    let query = "{ obj { ... @defer(if: $on) { x } } }";
    let variables = [(json!({"on": true}), "obj(-)"), (json!({"on": false}), "obj(-)"), (json!({}), "obj(-)")];
    check_cache(XY, query, None, variables, [true, true]);
    let variables = [(json!({"on": true}), "x(_) | _ !"), (json!({"on": false}), "x(-)"), (json!({}), "x(_) | _ !")];
    check_cache(XY, query, Some("Query"), variables, [false, false]);
}

#[test]
fn cache_depends_on_the_context() {
    let (recording, cache) = recorded_cache();
    let fixture = Fixture::new(XY, "{ obj { x ... @defer(label: \"nested\") { y } } }");
    let a = usage(Some("A"), None);
    // Equal, but not the same one.
    let b = DeferUsage::new(a.defer.clone(), None);
    assert_eq!(a, b);
    let collect = |usage| fixture.below(&cache, "Query", json!({}), usage);
    let [none, in_a, in_b] = [None, Some(&a), Some(&b)].map(collect);
    assert_eq!(describe(&none), "x(-) y(nested) | nested !");
    assert_eq!(describe(&in_a), "x(A) y(A/nested) | A/nested !");
    assert!(Arc::ptr_eq(in_a.fields["x"].occurrences()[0].defer_usage.as_ref().unwrap(), &a));
    assert!(Arc::ptr_eq(in_b.fields["x"].occurrences()[0].defer_usage.as_ref().unwrap(), &b));
    assert!(Arc::ptr_eq(&in_a, &collect(Some(&a))) && Arc::ptr_eq(&in_b, &collect(Some(&b))));
    assert_eq!(recording.0.lock().unwrap().len(), 3);

    // Without incremental execution, the usage does not matter.
    let fixture = fixture.not_incremental();
    let collect = |usage| fixture.below(&cache, "Query", json!({}), usage);
    let results = [Some(&a), Some(&b), None].map(collect);
    assert_eq!(describe(&results[0]), "x(-) y(-) !");
    assert!(results.iter().all(|result| Arc::ptr_eq(result, &results[0])));
    assert_eq!(recording.0.lock().unwrap().len(), 4);
}

/// Collects below these fields, as if they had the same response key.
fn subfields(
    fixture: &Fixture,
    collector: &Arc<dyn CollectFields>,
    occurrences: Vec<FieldDetails>,
    variables: JsonValue,
) -> Arc<Collected> {
    let field = Arc::new(CollectedField::new(occurrences, fixture.ctx.schema.clone()));
    subfields_of(fixture, collector, &field, variables)
}
fn subfields_of(
    fixture: &Fixture,
    collector: &Arc<dyn CollectFields>,
    field: &Arc<CollectedField>,
    variables: JsonValue,
) -> Arc<Collected> {
    let collect = DefaultCollectSubfields(collector.clone());
    collect.collect(&fixture.variables(variables), &name("Obj"), field).unwrap()
}
fn details(field: &Arc<Field>, defer_usage: Option<&Arc<DeferUsage>>) -> FieldDetails {
    FieldDetails { field: field.clone(), defer_usage: defer_usage.cloned() }
}

const OBJ: &str = "type Query { obj: Obj } type Obj { id(value: Int): ID, name: String, bio: String, child: Obj }";

/// Collects at the root, and then below each of these fields.
#[track_caller]
fn check_subfields(query: &str, path: &[&str], expected: &[&str], groups: &str) {
    let fixture = Fixture::new(OBJ, query);
    for collector in collectors() {
        let mut collected = fixture.root(&*collector, json!({}));
        let mut found = vec![describe(&collected)];
        for key in path {
            collected = subfields_of(&fixture, &collector, &collected.fields[*key], json!({}));
            found.push(describe(&collected));
        }
        assert_eq!(found, expected);
        assert_eq!(describe_plan(&collected, &DeferUsageSet::default()), groups);
    }
}
/// Like `id | A:name,child A/B:bio`.
fn describe_plan(collected: &Collected, parent_usages: &DeferUsageSet) -> String {
    let plan = ExecutionPlan::new(&collected.fields, parent_usages);
    let mut text = plan.fields.keys().map(|key| key.as_str()).collect::<Vec<_>>().join(",");
    for (usages, fields) in &plan.new_groups {
        let usages: Vec<_> = usages.iter().map(|usage| path(Some(usage))).collect();
        let keys: Vec<_> = fields.keys().map(|key| key.as_str()).collect();
        text += &format!(" | {}:{}", usages.join("+"), keys.join(","));
    }
    text
}

#[test]
fn subfields_in_their_defer() {
    let query = "{
        obj { ...F }
        ... @defer(label: \"A\") { obj {
            ...F name ... @defer(label: \"B\") { bio } child { ... @defer(label: \"C\") { bio } }
        } }
    } fragment F on Obj { id }";
    check_subfields(
        query,
        &["obj"],
        &["obj(-,A) | A !", "id(-,A) name(A) bio(A/B) child(A) | A/B !"],
        "id | A:name,child | A/B:bio",
    );
    check_subfields(
        query,
        &["obj", "child"],
        &["obj(-,A) | A !", "id(-,A) name(A) bio(A/B) child(A) | A/B !", "bio(A/C) | A/C !"],
        " | A/C:bio",
    );
    // Cases from graphql-js
    check_subfields(
        "{ obj { id ...One ...Two } }
         fragment One on Obj { name child { name deeper: child { name } } }
         fragment Two on Obj { bio child { bio deeper: child { bio } } }",
        &["obj", "child", "deeper"],
        &["obj(-)", "id(-) name(-) child(-,-) bio(-)", "name(-) deeper(-,-) bio(-)", "name(-) bio(-)"],
        "name,bio",
    );
    check_subfields(
        "{ ... @defer(label: \"I\") { obj { id } } ... @defer(label: \"N\") { obj { name } } }",
        &["obj"],
        &["obj(I,N) | I N !", "id(I) name(N)"],
        " | I:id | N:name",
    );
    check_subfields(
        "{ obj { ... @defer(label: \"I\") { id } } ... @defer(label: \"N\") { obj { name } } }",
        &["obj"],
        &["obj(-,N) | N !", "id(I) name(N) | I !"],
        " | I:id | N:name",
    );
    check_subfields(
        "{ ... @defer(label: \"I\") { obj { id } }
           ... @defer(label: \"N\") { obj { name other: name ... @defer(label: \"X\") { other: name } } } }",
        &["obj"],
        &["obj(I,N) | I N !", "id(I) name(N) other(N,N/X) | N/X !"],
        " | I:id | N:name,other",
    );
}

#[test]
fn subfields_of_repeated_fragments() {
    let query = "{ obj { ...F } obj { ...F } } fragment F on Obj { ... @defer(label: \"S\") { name } id }";
    let fixture = Fixture::new(OBJ, query);
    for collector in collectors() {
        let occurrences: Vec<_> = fixture.fields().iter().map(|field| details(field, None)).collect();
        let collected = subfields(&fixture, &collector, occurrences, json!({}));
        assert_eq!(describe(&collected), "name(S) id(-) | S S !");
        assert_eq!(collected.new_defer_usages[0], collected.new_defer_usages[1]);
    }
    let fixture = fixture.not_incremental();
    let occurrences: Vec<_> = fixture.fields().iter().map(|field| details(field, None)).collect();
    let collected = subfields(&fixture, &collectors()[0], occurrences, json!({}));
    assert_eq!(describe(&collected), "name(-) id(-) !");

    // The same selections for different usages
    let fixture = Fixture::new(OBJ, "{ obj { id ... @defer { name } } }");
    let field = &fixture.fields()[0];
    let (a, b) = (usage(Some("A"), None), usage(Some("B"), None));
    for collector in collectors() {
        let occurrences = vec![details(field, Some(&a)), details(field, None), details(field, Some(&b))];
        let collected = subfields(&fixture, &collector, occurrences, json!({}));
        assert_eq!(describe(&collected), "id(A,-,B) name(A/_,_,B/_) | A/_ _ B/_ !");
    }
}

#[test]
fn empty_subfields() {
    let fixture = Fixture::new(OBJ, "{ obj { id } }");
    let mut field = Field::clone(&fixture.fields()[0]);
    field.selection_set = None;
    let leaf = Arc::new(field.clone());
    field.selection_set = Some(Arc::new(SelectionSet::new(name("Obj"), Vec::new())));
    let recording = Arc::new(Recording::default());
    let collector: Arc<dyn CollectFields> = recording.clone();
    let a = usage(Some("A"), None);
    let occurrences = vec![details(&leaf, Some(&a)), details(&Arc::new(field), Some(&a))];
    assert_eq!(describe(&subfields(&fixture, &collector, occurrences, json!({}))), "");
    assert!(recording.0.lock().unwrap().is_empty());
}

#[test]
fn subfields_use_the_cache_of_the_fields() {
    let fixture = Fixture::new(OBJ, "{ obj { id } obj { name } }");
    let (recording, cache) = recorded_cache();
    let cache: Arc<dyn CollectFields> = Arc::new(cache);
    let [id, name] = [0, 1].map(|index| details(&fixture.fields()[index], None));
    for (occurrences, expected) in [
        (vec![id.clone()], "id(-)"),
        (vec![name.clone()], "name(-)"),
        (vec![id.clone(), name.clone()], "id(-) name(-)"),
        (vec![name, id], "name(-) id(-)"),
    ] {
        assert_eq!(describe(&subfields(&fixture, &cache, occurrences, json!({}))), expected);
    }
    assert_eq!(recording.0.lock().unwrap().len(), 2);
}

#[test]
fn cached_subfields() {
    let query = "{ obj { id(value: $value) name @include(if: $show) ... @defer(if: $show, label: \"E\") { bio } } }";
    let fixture = Fixture::new(OBJ, query);
    let cache = CachedCollectSubfields::new(Arc::new(DefaultCollectSubfields(Arc::new(DefaultCollectFields))));
    let field = fixture.root(&DefaultCollectFields, json!({})).fields["obj"].clone();
    let collect = |ctx: &CollectContext| cache.collect(ctx, &name("Obj"), &field).unwrap();
    let (show, hide) = (fixture.variables(json!({"show": true})), fixture.variables(json!({"show": false})));
    let shown = collect(&show);
    assert_eq!(describe(&shown), "id(-) name(-) bio(E) | E !");
    assert_eq!(describe(&collect(&hide)), "id(-) bio(-)");
    assert!(Arc::ptr_eq(&shown, &collect(&show)));
    let not_incremental = CollectContext { incremental_execution_enabled: false, ..show.clone() };
    assert_eq!(describe(&collect(&not_incremental)), "id(-) name(-) bio(-) !");

    // Occurrences in different usages are different fields.
    for label in ["A", "B"] {
        let occurrence = details(&fixture.fields()[0], Some(&usage(Some(label), None)));
        let field = Arc::new(CollectedField::new(vec![occurrence], fixture.ctx.schema.clone()));
        let collected = cache.collect(&show, &name("Obj"), &field).unwrap();
        assert_eq!(describe(&collected), format!("id({label}) name({label}) bio({label}/E) | {label}/E !"));
    }
}

/// A field of `Query` for each of these usages.
pub fn field_in(schema: &EngineSchema, key: &str, usages: &[Option<&Arc<DeferUsage>>]) -> Arc<CollectedField> {
    let parameters = Parameters::new(key, schema.clone(), Arc::new(MockRegistry::default()));
    let document = parse_document(&format!("{{ {key} }}")).unwrap();
    let plan = DefaultQueryPlanFactory.build(&parameters, &document, None, None, false).unwrap();
    let field = &fields(&plan.selection_set)[0];
    Arc::new(CollectedField::new(usages.iter().map(|usage| details(field, *usage)).collect(), schema.clone()))
}
/// See `describe_plan`.
pub fn describe_groups(fields: Vec<Arc<CollectedField>>, parent_usages: &[&Arc<DeferUsage>]) -> String {
    let fields = fields.into_iter().map(|field| (field.response_key().clone(), field)).collect();
    let parent_usages = parent_usages.iter().map(|usage| (*usage).clone()).collect();
    describe_plan(&Collected::new(fields, Vec::new(), None), &parent_usages)
}

#[test]
fn the_fields_are_fixed_if_no_variable_or_defer_decides_about_them() {
    let sdl = "type Query { user(id: Int): User } type User { name: String friend: User }";
    let is_fixed = |query: &str| Fixture::new(sdl, query).plan.has_fixed_fields();
    assert!(is_fixed("query($id: Int) { user(id: $id) { name @skip(if: true) ...F } } fragment F on User { name }"));
    for query in [
        "query($no: Boolean!) { user { name @include(if: $no) } }",
        "query($no: Boolean!) { user @skip(if: $no) { name } }",
        "query($no: Boolean!) { user { ... @include(if: $no) { name } } }",
        "query($no: Boolean!) { user { ...F @include(if: $no) } } fragment F on User { name }",
        "query($no: Boolean!) { user { ...F } } fragment F on User { friend { name @skip(if: $no) } }",
        "{ user { ... @defer { name } } }",
    ] {
        assert!(!is_fixed(query), "{query}");
    }
}

#[test]
fn known_fields_are_collected_once_for_the_first_type() {
    let known = KnownFields::default();
    let get = |ty| known.get_or_collect(&name(ty), || Ok(Arc::default())).unwrap();
    let first = get("User");
    assert!(Arc::ptr_eq(&first, &get("User")));
    assert!(!Arc::ptr_eq(&first, &get("Page")));
    assert!(Arc::ptr_eq(&first, &get("User")));
}
