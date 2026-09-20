use std::sync::Arc;

use vd_engine_api::engine_object_data::GraphQLObjectType;
use vd_engine_api::resolution_policy::ResolutionPolicy;

use super::{KeepAll, KeyTreeFilter, MatLedger, MatPath, Segment};

/// How the missing fields of an object can be materialized. Most objects have no source.
pub enum MatSource {
    /// The object was materialized itself.
    Ledger(LedgerMatSource),
    /// The object is part of what was materialized for its parent.
    Embedded {
        parent_type: GraphQLObjectType,
        /// The source of the parent. Upstream refers to the result of the parent. Here that would
        /// keep both results alive forever, because the parent already refers to this object.
        parent: Arc<MatSource>,
        /// The way from the parent to this object.
        segment: Segment,
        field_resolution_policy: ResolutionPolicy,
    },
}

/// Whether the value that a ledger was created for supplies this field on this type.
pub type SuppliedFields = Arc<dyn Fn(&GraphQLObjectType, &str) -> bool + Send + Sync>;

#[derive(Clone)]
pub struct LedgerMatSource {
    pub ledger: Arc<dyn MatLedger>,
    /// Keeps the fields that the ledger is responsible for.
    pub mat_filter: Arc<dyn KeyTreeFilter>,
    /// The global ID if the object is a reference to a node.
    pub root_node_id: Option<String>,
    pub field_resolution_policy: ResolutionPolicy,
    pub supplied_fields: Option<SuppliedFields>,
}
impl LedgerMatSource {
    /// Responsible for all fields.
    pub fn new(ledger: Arc<dyn MatLedger>) -> Self {
        Self {
            ledger,
            mat_filter: Arc::new(KeepAll),
            root_node_id: None,
            field_resolution_policy: ResolutionPolicy::Standard,
            supplied_fields: None,
        }
    }
}

impl MatSource {
    /// How the fields below the object are resolved.
    pub fn field_resolution_policy(&self) -> ResolutionPolicy {
        match self {
            Self::Ledger(source) => source.field_resolution_policy,
            Self::Embedded { field_resolution_policy, .. } => *field_resolution_policy,
        }
    }

    /// The ledger that the object comes from, and the way from its root to the object.
    pub fn route(&self, object_type: &GraphQLObjectType) -> (&LedgerMatSource, MatPath) {
        let (mut source, mut root_type) = (self, &object_type.name);
        let mut segments = Vec::new();
        loop {
            match source {
                Self::Ledger(ledger) => {
                    segments.reverse();
                    return (ledger, MatPath { root_type: root_type.clone(), segments });
                }
                Self::Embedded { parent_type, parent, segment, .. } => {
                    segments.push(segment.clone());
                    source = parent;
                    root_type = &parent_type.name;
                }
            }
        }
    }

    /// Whether the value behind the ledger supplies this field.
    pub fn supplies_field(&self, object_type: &GraphQLObjectType, field_name: &str) -> bool {
        let mut source = self;
        loop {
            match source {
                Self::Ledger(ledger) => {
                    let supplied = ledger.supplied_fields.as_ref();
                    return supplied.is_some_and(|is_supplied| is_supplied(object_type, field_name));
                }
                Self::Embedded { parent, .. } => source = parent,
            }
        }
    }
}
