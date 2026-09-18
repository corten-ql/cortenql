// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/ProxyResolverFactory.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait ProxyResolverFactory {
    fn proxy_field(&self, executor: FieldResolverExecutor) -> Option<FieldResolverExecutor>;
    fn proxy_node(&self, executor: NodeResolverExecutor) -> Option<NodeResolverExecutor>;
}

pub struct ProxyResolverFactory_Companion {
    pub no_op: Inferred,
}

impl ProxyResolverFactory_Companion {
    pub fn new() -> Self {
        Self { no_op: todo!("translate ObjectLiteralExpression at Kotlin line 47") }
    }
}
