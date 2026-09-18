// Ported from core/shared/scoping/src/main/kotlin/viaduct/scoping/SchemaScoping.kt
use std::collections::{BTreeMap, BTreeSet};

/// Build-to-runtime contract describing an application's schema scope definitions.
/// The collections are sorted, so equal definitions always iterate identically.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaScoping {
    /// Every scope ID declared as valid. Empty when the application is unscoped.
    pub scope_universe: BTreeSet<String>,
    /// Declared scoped-schema ID to its scope set. The unscoped schema is not declarable.
    pub scoped_schemas: BTreeMap<String, BTreeSet<String>>,
    /// Definition format version.
    pub version: String,
}

impl SchemaScoping {
    pub const CURRENT_VERSION: &'static str = "1";

    pub fn new(
        scope_universe: BTreeSet<String>,
        scoped_schemas: BTreeMap<String, BTreeSet<String>>,
    ) -> Self {
        Self { scope_universe, scoped_schemas, version: Self::CURRENT_VERSION.to_owned() }
    }

    /// The "no scoping declared" state. Kotlin: `SchemaScoping.EMPTY`.
    pub fn empty() -> Self {
        Self::new(BTreeSet::new(), BTreeMap::new())
    }

    /// Whether the application opts into scoping. The declared universe decides,
    /// not the contents of `scoped_schemas`.
    pub fn is_scoped(&self) -> bool {
        !self.scope_universe.is_empty()
    }
}
