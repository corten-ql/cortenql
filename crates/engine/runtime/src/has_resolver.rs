// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/HasResolver.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub trait HasResolver {
    fn invoke(&self, type_: GraphQLObjectType, field_name: String) -> bool;
    fn or(&self, other: HasResolver) -> HasResolver { Or::new(self, other) }
}

pub struct HasResolver_Companion {
    pub never: HasResolver,
    pub always: HasResolver,
}

impl HasResolver_Companion {
    pub fn new() -> Self {
        Self { never: const_(false), always: const_(true) }
    }

    pub fn const_(&self, value: bool) -> HasResolver { todo!("translate CallExpression at Kotlin line 35") }

    pub fn from_registry(&self, dispatcher_registry: DispatcherRegistry) -> HasResolver { FromDispatcherRegistry::new(dispatcher_registry) }
}

// Kotlin line 46
pub struct Or {
    pub left: HasResolver,
    pub right: HasResolver,
}

impl Or {
    pub fn new(left: HasResolver, right: HasResolver) -> Self {
        Self { left, right }
    }

    pub fn invoke(&self, type_: GraphQLObjectType, field_name: String) -> bool { left(type_, field_name) || right(type_, field_name) }
}

// Kotlin line 53
pub struct FromDispatcherRegistry {
    registry: DispatcherRegistry,
}

impl FromDispatcherRegistry {
    pub fn new(registry: DispatcherRegistry) -> Self {
        Self { registry }
    }

    pub fn invoke(&self, type_: GraphQLObjectType, field_name: String) -> bool { self.registry.get_field_resolver_dispatcher(type_.name, field_name) != None }
}
