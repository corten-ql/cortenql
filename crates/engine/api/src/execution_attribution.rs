// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/ExecutionAttribution.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionAttribution {
    pub type_: Option<Type>,
    pub name: Option<String>,
    tag_string: Option<String>,
}

impl ExecutionAttribution {
    pub fn new(type_: Option<Type>, name: Option<String>) -> Self {
        Self { type_, name, tag_string: if type_ != None && name != None { format!("{}:{}", type_, name) } else { None } }
    }

    pub fn to_tag_string(&self) -> Option<String> { self.tag_string }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionAttribution_Type {
    OPERATION,
    RESOLVER,
    POLICY_CHECK,
    VARIABLES_RESOLVER
}

pub struct ExecutionAttribution_Companion {
    pub default: ExecutionAttribution,
}

impl ExecutionAttribution_Companion {
    pub fn new() -> Self {
        Self { default: ExecutionAttribution::new(None, None) }
    }

    pub fn from_operation(&self, name: Option<String>) -> ExecutionAttribution { todo!("translate SafeQualifiedExpression at Kotlin line 30").unwrap_or_else(|| self.default) }

    pub fn from_resolver(&self, name: String) -> ExecutionAttribution { ExecutionAttribution::new(Type::resolver, name) }

    pub fn from_policy_check(&self, name: String) -> ExecutionAttribution { ExecutionAttribution::new(Type::policy_check, name) }

    pub fn from_variables_resolver(&self, name: String) -> ExecutionAttribution { ExecutionAttribution::new(Type::variables_resolver, name) }
}
