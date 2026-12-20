//! Where the missing fields of an object come from.
//!
//! The result store of an object holds a `MatSource` if the object can be materialized. Reads go from there to
//! the ledger and the path that `MatParameters` and `LedgerReader` need.
use std::sync::Arc;

use super::{KeepAll, KeyTreeFilter, MatLedger, MatPath, Segment};
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::resolution_policy::ResolutionPolicy;

/// How the missing fields of an object can be materialized. Most objects have no source.
pub enum MatSource {
    /// The object was materialized itself.
    Ledger(LedgerMatSource),
    /// The object is part of what was materialized for its parent.
    Embedded {
        /// The type of the object around this one.
        parent_type: GraphQLObjectType,
        /// The source of the parent. Upstream refers to the result of the parent. Here that would
        /// keep both results alive forever, because the parent already refers to this object.
        parent: Arc<MatSource>,
        /// The way from the parent to this object.
        segment: Segment,
        /// How the fields of this object are resolved.
        field_resolution_policy: ResolutionPolicy,
    },
}

/// Whether the value that a ledger was created for supplies this field on this type.
pub type SuppliedFields = Arc<dyn Fn(&GraphQLObjectType, &str) -> bool + Send + Sync>;

/// The source of an object that has its own ledger.
#[derive(Clone)]
pub struct LedgerMatSource {
    /// The materializations of the object.
    pub ledger: Arc<dyn MatLedger>,
    /// Keeps the fields that the ledger is responsible for.
    pub mat_filter: Arc<dyn KeyTreeFilter>,
    /// The global ID if the object is a reference to a node.
    pub root_node_id: Option<String>,
    /// How the fields of the object are resolved.
    pub field_resolution_policy: ResolutionPolicy,
    /// The fields that the value supplies although they have a resolver. `None` if there are none.
    pub supplied_fields: Option<SuppliedFields>,
}
impl LedgerMatSource {
    /// A source that is responsible for all fields, with the standard policy, no node ID and no supplied fields.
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
    /// How the fields of the object are resolved.
    pub fn field_resolution_policy(&self) -> ResolutionPolicy {
        match self {
            Self::Ledger(source) => source.field_resolution_policy,
            Self::Embedded { field_resolution_policy, .. } => *field_resolution_policy,
        }
    }

    /// The ledger that the object comes from, and the way from its root to the object.
    ///
    /// `object_type` is the type of this object. It is the root type of the path if the object has the ledger
    /// itself.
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

    /// Forgets what was materialized for the object. An object that is part of another has nothing of its own.
    pub fn clear(&self) {
        if let Self::Ledger(source) = self {
            source.ledger.clear();
        }
    }

    /// Whether the value behind the ledger supplies this field. False if the ledger has no supplied fields.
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
