//! The codec for global IDs: the strings that identify a node by its type and its local ID.
//!
//! `default_global_id_codec` has the standard format.
use cortenql_errors::error::Error;

/// The parts of a serialized global ID.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DecodedGlobalId {
    /// The GraphQL type, such as `User`.
    pub type_name: String,
    /// The ID of the node within that type.
    pub local_id: String,
}
impl DecodedGlobalId {
    /// The parts of a global ID.
    pub fn new(type_name: impl Into<String>, local_id: impl Into<String>) -> Self {
        Self { type_name: type_name.into(), local_id: local_id.into() }
    }
}

/// Converts global IDs to and from strings. All modules of a CortenQL instance share one codec,
/// so that each can read the IDs written by the others.
pub trait GlobalIdCodec: Send + Sync {
    /// The global ID of the node with this local ID in this type.
    fn serialize(&self, type_name: &str, local_id: &str) -> String;
    /// Fails with an `InvalidArgumentError` if the ID is malformed.
    fn deserialize(&self, global_id: &str) -> Result<DecodedGlobalId, Error>;
}
