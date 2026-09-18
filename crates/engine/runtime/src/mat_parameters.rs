// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/MatParameters.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::resolution_policy::ResolutionPolicy;
use crate::has_resolver::HasResolver;
use crate::mat_source::MatSource;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::key_tree::KeyTree;
use crate::mat_ledger::MatLedger;
use crate::mat_path::MatPath;

// Kotlin line 12
#[derive(Debug, Clone, PartialEq)]
pub struct MatParameters {
    pub ledger: MatLedger,
    pub path: MatPath,
    pub requested_shape: KeyTree,
    pub parameters: ExecutionParameters,
    pub root_node_id: Option<String>,
}

impl MatParameters {
    pub fn new(ledger: MatLedger, path: MatPath, requested_shape: KeyTree, parameters: ExecutionParameters, root_node_id: Option<String>) -> Self {
        Self { ledger, path, requested_shape, parameters, root_node_id }
    }
}

pub struct MatParameters_Companion {
    is_parent_managed: bool,
}

impl MatParameters_Companion {
    pub fn new() -> Self {
        Self { is_parent_managed: todo!("derive property at Kotlin line 55") }
    }

    pub async fn create(&self, object_result: ObjectEngineResultImpl, terminal_shape: KeyTree, terminal_parameters: ExecutionParameters) -> MatParameters {
        todo!("translate DestructuringDeclaration at Kotlin line 35");
        let covered = if object_result.is_parent_managed { source.ledger.subtree_at(path) } else { None };
        return create(source, path, covered, terminal_shape, terminal_parameters);
    }

    pub fn create_without_suspending(&self, object_result: ObjectEngineResultImpl, terminal_shape: KeyTree, terminal_parameters: ExecutionParameters) -> Option<MatParameters> {
        todo!("translate DestructuringDeclaration at Kotlin line 49");
        if object_result.is_parent_managed && source.field_resolution_policy != ResolutionPolicy::parent_managed { return None };
        let prepared = create(source, path, None, terminal_shape, terminal_parameters);
        return if object_result.is_parent_managed && !source.ledger.covers(prepared.requested_shape) { None } else { prepared };
    }

    fn route(&self, object_result: ObjectEngineResultImpl) -> (Ledger, MatPath) {
        let reversed_segments = vec![];
        let mut current = object_result;
        todo!("translate WhileExpression at Kotlin line 62");
    }

    fn create(&self, source: Ledger, path: MatPath, parent_managed_coverage: Option<KeyTree>, terminal_shape: KeyTree, terminal_parameters: ExecutionParameters) -> MatParameters {
        let read_shape = if parent_managed_coverage != None {
            terminal_shape.filter(todo!("translate BinaryExpression at Kotlin line 87"));
        } else {
            terminal_shape.todo!("translate CallExpression at Kotlin line 91");
        };
        return create_from_ledger(source.ledger, path, read_shape.without_empty_type_branches(), terminal_parameters, source.root_node_id);
    }

    fn create_from_ledger(&self, ledger: MatLedger, path: MatPath, terminal_shape: KeyTree, terminal_parameters: ExecutionParameters, root_node_id: Option<String>) -> MatParameters {
        let mut shape = terminal_shape;
        if path.segments.is_empty() {
            return MatParameters::new(ledger, path, shape, terminal_parameters, root_node_id);
        };
        let mut parameters = terminal_parameters;
        let mut selection_set = parameters.selection_set;
        todo!("translate ForExpression at Kotlin line 125");
        return MatParameters::new(ledger, path, shape.without_empty_type_branches(), parameters, root_node_id);
    }
}

// Kotlin line 159
#[derive(Debug, Clone, PartialEq)]
pub struct FieldRoute {
    pub field_parameters: ExecutionParameters,
    pub parent_parameters: ExecutionParameters,
    pub field: CollectedField,
}

impl FieldRoute {
    pub fn new(field_parameters: ExecutionParameters, parent_parameters: ExecutionParameters, field: CollectedField) -> Self {
        Self { field_parameters, parent_parameters, field }
    }
}

// Kotlin line 165
fn route_for(receiver: ExecutionParameters, segment: Segment) -> FieldRoute {
    todo!("translate NamedFunction at Kotlin line 166");
    return loop_(self);
}

// Kotlin line 194
fn matches(receiver: ExecutionParameters, segment: Segment, field: CollectedField) -> bool { FieldExecutionHelpers::build_oer_key_for_field(self, field) == segment.key }

// Kotlin line 199
fn wrapped_in(receiver: SelectionSet, field: CollectedField, field_parameters: ExecutionParameters) -> SelectionSet {
    let closed_field = VariableInliner::new(field_parameters)::shallow_inline(field);
    return QueryPlan::SelectionSet::new(field_parameters.current_object_engine_result.type_, closed_field.occurrences.todo!("translate CallExpression at Kotlin line 208"));
}
