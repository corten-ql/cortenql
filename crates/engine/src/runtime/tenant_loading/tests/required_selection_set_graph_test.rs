// Ported from RequiredSelectionSetGraphTest.kt
use super::at;
use crate::runtime::tenant_loading::required_selection_set_graph::RequiredSelectionSetGraph;

/// Each line is like `T.x -> T.y T` for a resolver, or `check T.x -> T.y` for a checker.
fn graph(nodes: &str) -> RequiredSelectionSetGraph {
    let mut graph = RequiredSelectionSetGraph::default();
    for line in nodes.split(',').map(str::trim).filter(|line| !line.is_empty()) {
        let (node, selected) = line.split_once("->").unwrap();
        let selected = selected.split_whitespace().map(at).collect();
        match node.trim().strip_prefix("check ") {
            Some(checker) => graph.add_checker_node(at(checker), selected),
            None => graph.add_resolver_node(at(node.trim()), selected),
        }
    }
    graph
}

#[test]
fn acyclic_graphs() {
    for nodes in [
        "",
        "S.x ->",
        "S.x -> S.y",
        "T.a -> T.b, T.b -> T.c",
        // Checkers do not check what they select, so this is no cycle.
        "check S.x -> S.x",
        "check S.x -> S.y, check S.y -> S.x",
        "check S.x -> S.y, S.y -> S.z",
        // There is no type checker.
        "T.x -> T T.y",
        "check S.x -> S, check S -> S.x",
        "S.x -> S.y, S.x -> S.y",
        "T.x -> T.y, T.x -> T.y, T.y -> T.z, T.y -> T.z",
        "T.x -> T.y, T.x -> T.y T.z",
        "check T.x -> T.x, T.x -> T.y",
        "check T.x -> T.y T.z",
        "check T.x -> T.y, check T.x -> T.z",
        "check T.x -> T.y, T.z -> T.y",
    ] {
        graph(nodes).assert_acyclic().unwrap_or_else(|error| panic!("{nodes}: {error}"));
    }
}

#[test]
fn cycles() {
    for (nodes, path) in [
        ("S.x -> S.x", "S.x S.x"),
        ("S.x -> S.y, S.y -> S.x", "S.x S.y S.x"),
        ("T.a -> T.b, T.b -> T.c, T.c -> T.d, T.d -> T.a", "T.a T.b T.c T.d T.a"),
        ("check S.x -> S.y, S.y -> S.x", "S.y S.x S.y"),
        ("T.x -> T, check T -> T.x", "T.x T T.x"),
        ("S.x -> S.y, S.x -> S.y, S.y -> S.x", "S.x S.y S.x"),
        ("Foo.x -> Bar Bar.x, Bar.x -> Foo Foo.x", "Foo.x Bar.x Foo.x"),
        // The path starts where the cycle does.
        ("T.a -> T.b, T.b -> T.c, T.c -> T.b", "T.b T.c T.b"),
    ] {
        let error = graph(nodes).assert_acyclic().expect_err(nodes);
        assert_eq!(path.split(' ').collect::<Vec<_>>(), error.path, "{nodes}");
    }
    let error = graph("S.x -> S.x").assert_acyclic().unwrap_err();
    assert_eq!("Cyclic @Resolver selections detected in path: S.x -> S.x", error.to_string());
}

#[track_caller]
fn assert_blocked(nodes: &str, node: &str, expected: &str) {
    let (coordinate, is_checker) = match node.strip_prefix("check ") {
        Some(checker) => (checker, true),
        None => (node, false),
    };
    let blocked = graph(nodes).blocked_coordinates(&at(coordinate), is_checker);
    let mut blocked: Vec<_> = blocked.iter().map(ToString::to_string).collect();
    blocked.sort();
    assert_eq!(expected, blocked.join(" "));
}

#[test]
fn blocked_coordinates() {
    assert_blocked("", "S.x", "S.x");
    assert_blocked("", "check S.x", "");
    assert_blocked("S.x -> S.y", "S.y", "S.x S.y");
    assert_blocked("S.x -> S.y", "check S.y", "S.x");
    assert_blocked("check S -> S.x, S.x -> S", "S.x", "S S.x");
    // Checkers have no edges to checkers.
    assert_blocked("check T.x -> T.y", "check T.y", "");
    assert_blocked("check S -> S.x", "check S.x", "");
    assert_blocked("T.a -> T.b, check T.b -> T.c", "check T.b", "T.a");
    assert_blocked("T.a -> T.b, T.b -> T.c", "T.c", "T.a T.b T.c");
    assert_blocked("T.x -> T.y", "check T", "");
    assert_blocked("T.a -> T.b, T.a -> T.c", "T.b", "T.a T.b");
    assert_blocked("T.a -> T.b, T.a -> T.c", "T.c", "T.a T.c");
    assert_blocked("T.x -> T.y, check T -> T.y", "T.y", "T T.x T.y");
    assert_blocked("T.a -> T.b", "T.c", "T.c");
}

/// The example in the documentation of the Kotlin class.
#[test]
fn blocked_coordinates_of_the_example() {
    let nodes = "Query.foo ->, Foo.x -> Foo.y, Foo.y ->,
        check Foo -> Foo.x, check Foo.x -> Foo.parent Foo, check Foo.y ->";
    graph(nodes).assert_acyclic().unwrap();
    assert_blocked(nodes, "Foo.y", "Foo Foo.x Foo.y");
    assert_blocked(nodes, "check Foo.y", "Foo.x");
}

#[test]
fn registering_a_blocked_coordinate_closes_a_cycle() {
    let nodes = "T.a -> T.b, T.b -> T.c";
    graph(&format!("{nodes}, T.c -> T.b")).assert_acyclic().unwrap_err();
    graph(&format!("{nodes}, T.c -> T.d")).assert_acyclic().unwrap();
}
