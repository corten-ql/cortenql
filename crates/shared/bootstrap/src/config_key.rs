// Ported from core/shared/bootstrap/src/main/kotlin/viaduct/bootstrap/ConfigKey.kt
use std::fmt;

/// Identity of one execution registry configuration: the tenant module that owns it
/// plus the tenant API that produced it. The executor factory is deliberately absent,
/// because it selects how a configuration is materialized, not which one it is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConfigKey {
    pub tenant_name: String,
    pub api_name: String,
}

impl ConfigKey {
    pub fn new(tenant_name: impl Into<String>, api_name: impl Into<String>) -> Self {
        Self { tenant_name: tenant_name.into(), api_name: api_name.into() }
    }
}

impl fmt::Display for ConfigKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}, {}>", self.tenant_name, self.api_name)
    }
}

#[cfg(test)]
mod tests {
    use super::ConfigKey;
    use std::collections::HashMap;

    #[test]
    fn equality_uses_both_halves() {
        let mut map = HashMap::new();
        map.insert(ConfigKey::new("t", "a"), 1);
        assert_eq!(Some(1), map.insert(ConfigKey::new("t", "a"), 2));
        map.insert(ConfigKey::new("t", "b"), 3);
        map.insert(ConfigKey::new("u", "a"), 4);
        assert_eq!(3, map.len());
        assert_eq!(2, map[&ConfigKey::new("t", "a")]);
    }
}
