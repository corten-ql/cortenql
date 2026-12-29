//! Identifies the schema that a request runs against. The service has a schema for each.
use std::collections::BTreeSet;
use std::fmt;

use cortenql_errors::error::{Error, InvalidArgumentError};

/// Identifies which variant of the schema an operation runs against.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum SchemaId {
    /// The default external schema.
    #[default]
    Base,
    /// A part of the base schema, limited to a set of scopes.
    Scoped(ScopedSchemaId),
    /// Everything, also inaccessible fields. For requests of the service itself, never for those of clients.
    Full,
    /// A schema that does not exist.
    None,
}

/// The id of a scoped schema: a name and the scopes that the schema is limited to.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ScopedSchemaId {
    id: String,
    scope_ids: BTreeSet<String>,
}
impl ScopedSchemaId {
    /// The name that the schema is registered under.
    pub fn id(&self) -> &str {
        &self.id
    }
    /// Never empty.
    pub fn scope_ids(&self) -> &BTreeSet<String> {
        &self.scope_ids
    }
}

impl SchemaId {
    /// Fails if there are no scopes.
    pub fn scoped(
        id: impl Into<String>,
        scope_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Result<Self, Error> {
        let scope_ids: BTreeSet<String> = scope_ids.into_iter().map(Into::into).collect();
        if scope_ids.is_empty() {
            let message = "Scoped schema IDs must contain at least one scope ID.";
            return Err(InvalidArgumentError::new(message).into());
        }
        Ok(Self::Scoped(ScopedSchemaId { id: id.into(), scope_ids }))
    }
    /// The name of the schema: `BASE`, `FULL`, `NONE`, or the id of a scoped schema.
    pub fn id(&self) -> &str {
        match self {
            Self::Base => "BASE",
            Self::Scoped(scoped) => scoped.id(),
            Self::Full => "FULL",
            Self::None => "NONE",
        }
    }
}

impl fmt::Display for SchemaId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scoped(scoped) => {
                let scopes: Vec<&str> = scoped.scope_ids.iter().map(String::as_str).collect();
                write!(f, "Scoped(id={}, scopeIds=[{}])", scoped.id, scopes.join(", "))
            }
            _ => write!(f, "SchemaId(id='{}')", self.id()),
        }
    }
}
