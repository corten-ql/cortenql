// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/RequiredSelectionSetGraph.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct RequiredSelectionSetGraph {
    resolver_nodes: Inferred,
    checker_nodes: Inferred,
    cached_reverse_edges: Option<HashMap<(TypeOrFieldCoordinate, bool), HashSet<(TypeOrFieldCoordinate, bool)>>>,
    selectors_by_selected_coord: Inferred,
}

impl RequiredSelectionSetGraph {
    pub fn new() -> Self {
        Self { resolver_nodes: HashMap::new(), checker_nodes: HashMap::new(), cached_reverse_edges: None, selectors_by_selected_coord: HashMap::new() }
    }

    pub fn add_resolver_node(&self, coord: TypeOrFieldCoordinate, selected_coords: HashSet<TypeOrFieldCoordinate>) -> Inferred { add_node(self.resolver_nodes, coord, selected_coords, false) }

    pub fn add_checker_node(&self, coord: TypeOrFieldCoordinate, selected_coords: HashSet<TypeOrFieldCoordinate>) -> Inferred { add_node(self.checker_nodes, coord, selected_coords, true) }

    fn add_node(&self, nodes: HashMap<TypeOrFieldCoordinate, HashSet<GraphNode>>, coord: TypeOrFieldCoordinate, selected_coords: HashSet<TypeOrFieldCoordinate>, is_checker: bool) {
        self.cached_reverse_edges = None;
        nodes.todo!("translate CallExpression at Kotlin line 148").add(GraphNode::new(coord, is_checker, selected_coords));
        selected_coords.todo!("translate CallExpression at Kotlin line 149");
    }

    pub fn assert_acyclic(&self) {
        let visited = HashSet::new();
        let all_nodes = (self.resolver_nodes.values + self.checker_nodes.values).flatten();
        todo!("translate ForExpression at Kotlin line 165");
    }

    pub fn get_blocked_coordinates(&self, coord: TypeOrFieldCoordinate, is_checker: bool) -> HashSet<TypeOrFieldCoordinate> {
        let blocked = HashSet::new();
        if !is_checker { blocked.add(coord) };
        let ancestors = compute_ancestors(coord, is_checker);
        todo!("translate ForExpression at Kotlin line 217");
        return blocked;
    }

    fn compute_ancestors(&self, target_coord: TypeOrFieldCoordinate, target_is_checker: bool) -> HashSet<(TypeOrFieldCoordinate, bool)> {
        let base_reverse_edges = get_reverse_edges();
        let seed_parents = HashSet::new();
        todo!("translate ForExpression at Kotlin line 260");
        let ancestors = HashSet::new();
        let queue = ArrayDeque::new();
        queue.add(todo!("translate BinaryExpression at Kotlin line 277"));
        todo!("translate WhileExpression at Kotlin line 278");
        ancestors.remove(todo!("translate BinaryExpression at Kotlin line 288"));
        return ancestors;
    }

    fn get_reverse_edges(&self) -> HashMap<(TypeOrFieldCoordinate, bool), HashSet<(TypeOrFieldCoordinate, bool)>> {
        if self.cached_reverse_edges != None {
            return todo!("translate PostfixExpression at Kotlin line 300");
        };
        let result = HashMap::new();
        todo!("translate ForExpression at Kotlin line 306");
        todo!("translate ForExpression at Kotlin line 311");
        self.cached_reverse_edges = result;
        return result;
    }

    fn get_abstract_edges(&self, coord: TypeOrFieldCoordinate, is_checker: bool) -> Vec<(TypeOrFieldCoordinate, bool)> {
        let all_selected_coords = todo!("translate SafeQualifiedExpression at Kotlin line 330").unwrap_or_else(|| return vec![]);
        return todo!("translate CallExpression at Kotlin line 335");
    }

    fn dfs(&self, node: GraphNode, path: Vec<GraphNode>, visiting: HashSet<GraphNode>, visited: HashSet<GraphNode>) -> Option<Vec<GraphNode>> {
        if todo!("translate BinaryExpression at Kotlin line 369") {
            let cycle_start = path.index_of(node);
            return path.sub_list(cycle_start, path.len()) + node;
        };
        path.add(node);
        visiting.add(node);
        todo!("translate ForExpression at Kotlin line 377");
        path.remove_last();
        visiting.remove(node);
        visited.add(node);
        return None;
    }

    fn get_edges(&self, node: GraphNode) -> Vec<GraphNode> { todo!("translate CallExpression at Kotlin line 401") }

    fn to_path(&self) -> String {
        todo!("translate DestructuringDeclaration at Kotlin line 420");
        return if field_name == None { type_name } else { format!("{}.{}", type_name, field_name) };
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RequiredSelectionSetGraph_GraphNode {
    pub coord: TypeOrFieldCoordinate,
    pub is_checker: bool,
    pub selected_coords: HashSet<TypeOrFieldCoordinate>,
}

impl RequiredSelectionSetGraph_GraphNode {
    pub fn new(coord: TypeOrFieldCoordinate, is_checker: bool, selected_coords: HashSet<TypeOrFieldCoordinate>) -> Self {
        Self { coord, is_checker, selected_coords }
    }
}

// Kotlin line 425
pub struct RequiredSelectionsCycleException {
    pub path: Vec<String>,
    pub message: String,
}

impl RequiredSelectionsCycleException {
    pub fn new(path: Vec<String>) -> Self {
        Self { path, message: todo!("derive property at Kotlin line 427") }
    }
}
