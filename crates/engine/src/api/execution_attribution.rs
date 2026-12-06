use std::fmt;
use std::sync::Arc;

/// What a required selection set or a query plan is for. Cheap to clone.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ExecutionAttribution {
    attribution_type: Option<AttributionType>,
    name: Option<Arc<str>>,
    tag: Option<Arc<str>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttributionType {
    /// An operation defined by the client.
    Operation,
    /// A field resolver.
    Resolver,
    /// A policy check.
    PolicyCheck,
    /// A variables resolver.
    VariablesResolver,
}
impl fmt::Display for AttributionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Operation => "OPERATION",
            Self::Resolver => "RESOLVER",
            Self::PolicyCheck => "POLICY_CHECK",
            Self::VariablesResolver => "VARIABLES_RESOLVER",
        })
    }
}

/// The default has no type and no name.
impl ExecutionAttribution {
    fn new(attribution_type: AttributionType, name: &str) -> Self {
        Self {
            attribution_type: Some(attribution_type),
            name: Some(name.into()),
            tag: Some(format!("{attribution_type}:{name}").into()),
        }
    }
    /// The default for an operation without a name.
    pub fn from_operation(name: Option<&str>) -> Self {
        name.map(|name| Self::new(AttributionType::Operation, name)).unwrap_or_default()
    }
    pub fn from_resolver(name: &str) -> Self {
        Self::new(AttributionType::Resolver, name)
    }
    #[cfg(test)]
    pub(crate) fn from_policy_check(name: &str) -> Self {
        Self::new(AttributionType::PolicyCheck, name)
    }
    pub fn from_variables_resolver(name: &str) -> Self {
        Self::new(AttributionType::VariablesResolver, name)
    }
    pub fn attribution_type(&self) -> Option<AttributionType> {
        self.attribution_type
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    /// `type:name`, or `None` for the default.
    pub fn to_tag_string(&self) -> Option<&str> {
        self.tag.as_deref()
    }
}
