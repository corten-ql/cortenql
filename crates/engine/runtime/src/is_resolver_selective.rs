// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/IsResolverSelective.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;

// Kotlin line 5
pub trait IsResolverSelective {
    fn invoke(&self, coord: Coordinate) -> bool;
    fn or(&self, other: IsResolverSelective) -> IsResolverSelective { todo!("translate CallExpression at Kotlin line 13") }
}

pub struct IsResolverSelective_Companion {
    pub never: IsResolverSelective,
    pub always: IsResolverSelective,
}

impl IsResolverSelective_Companion {
    pub fn new() -> Self {
        Self { never: const_(false), always: const_(true) }
    }

    pub fn const_(&self, value: bool) -> IsResolverSelective { todo!("translate CallExpression at Kotlin line 23") }

    pub fn from_registry(&self, dispatcher_registry: DispatcherRegistry) -> IsResolverSelective { FromRegistry::new(dispatcher_registry) }
}

pub struct IsResolverSelective_FromRegistry {
    registry: DispatcherRegistry,
}

impl IsResolverSelective_FromRegistry {
    pub fn new(registry: DispatcherRegistry) -> Self {
        Self { registry }
    }

    pub fn invoke(&self, coord: Coordinate) -> bool {
        let dispatcher = self.registry.get_field_resolver_dispatcher(coord.first, coord.second);
        return todo!("translate SafeQualifiedExpression at Kotlin line 32") == true;
    }
}
