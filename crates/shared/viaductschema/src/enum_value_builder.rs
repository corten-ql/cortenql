// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/EnumValueBuilder.kt
use std::collections::{HashMap, HashSet};
use vd_shared_utils::h_map::HMap;

// Kotlin line 5
pub struct EnumValueBuilder {
    pub name: String,
    pub state: Inferred,
}

impl EnumValueBuilder {
    pub fn new(name: String) -> Self {
        Self { name, state: BuilderElementState::new(self) }
    }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> EnumValueBuilder { todo!("translate CallExpression at Kotlin line 12") }

    pub fn description(&self, description: Option<String>) -> EnumValueBuilder { todo!("translate CallExpression at Kotlin line 17") }

    pub fn put<T>(&self, key: Key<T>, value: T) -> EnumValueBuilder { todo!("translate CallExpression at Kotlin line 25") }

    pub fn claim(&self, owner: KotlinAny) -> Inferred { self.state.claim(owner) }
}
