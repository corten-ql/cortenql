// Ported from RequiredSelectionSetGraphTest.kt
use super::at;
use crate::runtime::module_loading::required_selection_set_graph::RequiredSelectionSetGraph;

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
        let expected = format!("in path: {}", path.replace(' ', " -> "));
        assert!(error.to_string().ends_with(&expected), "{nodes}: {error}");
    }
    let error = graph("S.x -> S.x").assert_acyclic().unwrap_err();
    assert_eq!("Cyclic @Resolver selections detected in path: S.x -> S.x", error.to_string());
}
