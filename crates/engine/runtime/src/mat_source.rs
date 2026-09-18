// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/MatSource.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::resolution_policy::ResolutionPolicy;
use crate::key_tree::KeyTreeFilter;
use crate::mat::Mat;
use crate::mat_ledger::MatLedger;

// Kotlin line 10
pub trait MatSource {
    fn field_resolution_policy(&self) -> ResolutionPolicy;
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatSource_Ledger {
    pub ledger: MatLedger,
    pub mat_filter: KeyTreeFilter,
    pub root_node_id: Option<String>,
    pub field_resolution_policy: ResolutionPolicy,
    pub supplied_fields: Box<dyn Fn(Inferred) -> Option<Inferred>>,
}

impl MatSource_Ledger {
    pub fn new(ledger: MatLedger, mat_filter: KeyTreeFilter, root_node_id: Option<String>, field_resolution_policy: ResolutionPolicy, supplied_fields: Box<dyn Fn(Inferred) -> Option<Inferred>>) -> Self {
        Self { ledger, mat_filter, root_node_id, field_resolution_policy, supplied_fields }
    }
}

pub struct MatSource_Embedded {
    pub parent: ObjectEngineResultImpl,
    pub segment: Segment,
    pub field_resolution_policy: ResolutionPolicy,
}

impl MatSource_Embedded {
    pub fn new(parent: ObjectEngineResultImpl, segment: Segment, field_resolution_policy: ResolutionPolicy) -> Self {
        Self { parent, segment, field_resolution_policy }
    }
}

// Kotlin line 58
pub fn supplies_field(receiver: MatSource, type_: GraphQLObjectType, field_name: String) -> bool { todo!("translate WhenExpression at Kotlin line 63") }
