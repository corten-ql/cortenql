//! Finds cycles in what resolvers and access checkers select.
//!
//! A node is a resolver or a checker at a coordinate, which is a field or a type. The coordinate of
//! a type stands for accessing an instance of it, which may run its type checker: selecting
//! `foo { x }` where `foo: Foo` selects both `Foo` and `Foo.x`, if `x` is a scalar.
//!
//! Every node has the coordinates that it selects. These are edges to the nodes there:
//!
//! - a resolver that selects a field has edges to the resolver and the checker of the field,
//! - a resolver that selects a type has an edge to the checker of the type,
//! - a checker that selects a field has an edge to the resolver of the field, but not to its checker,
//! - a checker that selects a type has no edge.
use std::collections::HashSet;
use std::fmt;

use apollo_compiler::collections::{IndexMap, IndexSet};
use cortenql_errors::throwable::CortenQLException;

use super::TypeOrFieldCoordinate;

/// The coordinates that a node selects.
type Coordinates = IndexSet<TypeOrFieldCoordinate>;

/// Whether a node that selects `selected` has an edge to the resolver or the checker there.
fn has_edge(from_checker: bool, selected: &TypeOrFieldCoordinate, to_checker: bool) -> bool {
    match selected.field_name {
        Some(_) => !(from_checker && to_checker),
        None => !from_checker && to_checker,
    }
}

/// One selection set of a resolver or a checker.
struct GraphNode {
    /// The field or type of the resolver or checker.
    coordinate: TypeOrFieldCoordinate,
    /// Whether it is a checker, which has fewer edges.
    is_checker: bool,
    /// The fields that it selects and the types that it goes through.
    selected: Coordinates,
}

/// The graph of who requires what. See the module for its nodes and edges.
#[derive(Default)]
pub struct RequiredSelectionSetGraph {
    /// All nodes. The maps below refer to them by index.
    nodes: Vec<GraphNode>,
    /// The indexes of the nodes at a coordinate. There are several if a resolver or a checker has
    /// several selection sets.
    resolvers: IndexMap<TypeOrFieldCoordinate, Vec<usize>>,
    /// Like `resolvers`, for the nodes of checkers.
    checkers: IndexMap<TypeOrFieldCoordinate, Vec<usize>>,
    /// Who selects a coordinate, also if there is no node at that coordinate yet. The flag is
    /// whether it is a checker.
    selectors: IndexMap<TypeOrFieldCoordinate, IndexSet<(TypeOrFieldCoordinate, bool)>>,
}
impl RequiredSelectionSetGraph {
    /// Adds a selection set of the resolver of the field at `coordinate`.
    pub fn add_resolver_node(&mut self, coordinate: TypeOrFieldCoordinate, selected: Coordinates) {
        self.add(coordinate, selected, false);
    }
    /// Adds a selection set of a checker.
    ///
    /// The coordinate is a field for a field checker, and a type for a type checker.
    pub fn add_checker_node(&mut self, coordinate: TypeOrFieldCoordinate, selected: Coordinates) {
        self.add(coordinate, selected, true);
    }
    /// Adds a node, unless one of the same kind at the coordinate selects exactly the same.
    fn add(&mut self, coordinate: TypeOrFieldCoordinate, selected: Coordinates, is_checker: bool) {
        let by_coordinate = if is_checker { &mut self.checkers } else { &mut self.resolvers };
        let here = by_coordinate.entry(coordinate.clone()).or_default();
        if here.iter().any(|&node| self.nodes[node].selected == selected) {
            return;
        }
        here.push(self.nodes.len());
        for target in &selected {
            self.selectors.entry(target.clone()).or_default().insert((coordinate.clone(), is_checker));
        }
        self.nodes.push(GraphNode { coordinate, is_checker, selected });
    }

    /// Fails with the first cycle that is found. Its path starts and ends with the same coordinate.
    pub fn assert_acyclic(&self) -> Result<(), RequiredSelectionsCycleException> {
        let mut search = Search { graph: self, path: Vec::new(), visited: HashSet::new() };
        for &node in self.resolvers.values().chain(self.checkers.values()).flatten() {
            if let Some(cycle) = search.find_cycle(node) {
                let path = cycle.into_iter().map(|node| self.nodes[node].coordinate.to_string()).collect();
                return Err(RequiredSelectionsCycleException { path });
            }
        }
        Ok(())
    }

    /// What a new node at `coordinate` must not select if the graph is to stay acyclic.
    ///
    /// This treats all nodes of one kind at a coordinate as one, so it may return too much.
    #[cfg(test)]
    pub(crate) fn blocked_coordinates(&self, coordinate: &TypeOrFieldCoordinate, is_checker: bool) -> Coordinates {
        let itself = (!is_checker).then(|| coordinate.clone());
        // Selecting an ancestor closes a cycle if that gives an edge to it.
        let ancestors = self.ancestors(coordinate, is_checker).into_iter();
        let blocked = ancestors.filter(|(ancestor, by_checker)| has_edge(is_checker, ancestor, *by_checker));
        itself.into_iter().chain(blocked.map(|(ancestor, _)| ancestor)).collect()
    }

    /// Who leads to this node, or would if the node existed. Leaves out the node itself.
    #[cfg(test)]
    fn ancestors(
        &self,
        coordinate: &TypeOrFieldCoordinate,
        is_checker: bool,
    ) -> IndexSet<(TypeOrFieldCoordinate, bool)> {
        let target = (coordinate.clone(), is_checker);
        let mut ancestors = IndexSet::default();
        let mut queue = std::collections::VecDeque::from([target.clone()]);
        while let Some((selected, to_checker)) = queue.pop_front() {
            for selector in self.selectors.get(&selected).into_iter().flatten() {
                let leads_here = *selector != target && has_edge(selector.1, &selected, to_checker);
                if leads_here && ancestors.insert(selector.clone()) {
                    queue.push_back(selector.clone());
                }
            }
        }
        ancestors
    }
}

/// A depth-first search for a cycle.
struct Search<'a> {
    /// The graph to search.
    graph: &'a RequiredSelectionSetGraph,
    /// The nodes from the start of the search to the current one.
    path: Vec<usize>,
    /// Nodes that do not lead to a cycle.
    visited: HashSet<usize>,
}
impl Search<'_> {
    /// The cycle that is reached from `node` along the current path, if there is one.
    ///
    /// It is a list of node indexes, with the first one repeated at the end.
    fn find_cycle(&mut self, node: usize) -> Option<Vec<usize>> {
        if self.visited.contains(&node) {
            return None;
        }
        if let Some(start) = self.path.iter().position(|&other| other == node) {
            return Some(self.path[start..].iter().copied().chain([node]).collect());
        }
        self.path.push(node);
        let graph = self.graph;
        let GraphNode { is_checker, selected, .. } = &graph.nodes[node];
        for target in selected {
            let resolvers = graph.resolvers.get(target).filter(|_| has_edge(*is_checker, target, false));
            let checkers = graph.checkers.get(target).filter(|_| has_edge(*is_checker, target, true));
            for &next in resolvers.into_iter().chain(checkers).flatten() {
                if let Some(cycle) = self.find_cycle(next) {
                    return Some(cycle);
                }
            }
        }
        self.path.pop();
        self.visited.insert(node);
        None
    }
}

/// A resolver or checker requires, directly or through others, its own result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequiredSelectionsCycleException {
    /// The coordinates of the cycle. The first and the last are the same.
    pub path: Vec<String>,
}
impl fmt::Display for RequiredSelectionsCycleException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cyclic @Resolver selections detected in path: {}", self.path.join(" -> "))
    }
}
impl std::error::Error for RequiredSelectionsCycleException {}
impl CortenQLException for RequiredSelectionsCycleException {}
