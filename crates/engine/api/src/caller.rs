/// The resolver that caused an execution to run.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Caller {
    /// `None` when the resolver has no tenant metadata.
    pub tenant_name: Option<String>,
    /// The parent type of a field resolver, or the type of a node resolver.
    pub type_name: String,
    /// `None` for a node resolver, which resolves a whole type.
    pub field_name: Option<String>,
}
