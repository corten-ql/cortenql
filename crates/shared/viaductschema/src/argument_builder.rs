// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/ArgumentBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 6
pub struct ArgumentBuilder {
    pub name: String,
    pub type_: TypeExprBuilder,
    pub state: Inferred,
}

impl ArgumentBuilder {
    pub fn new(name: String, type_: TypeExprBuilder) -> Self {
        Self { name, type_, state: BuilderElementState::new(self) }
    }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> ArgumentBuilder { todo!("translate CallExpression at Kotlin line 16") }

    pub fn default_value(&self, default_value: Literal) -> ArgumentBuilder { todo!("translate CallExpression at Kotlin line 21") }

    pub fn description(&self, description: Option<String>) -> ArgumentBuilder { todo!("translate CallExpression at Kotlin line 26") }

    pub fn put<T>(&self, key: Key<T>, value: T) -> ArgumentBuilder { todo!("translate CallExpression at Kotlin line 34") }

    pub fn claim(&self, owner: KotlinAny) -> Inferred { self.state.claim(owner) }
}
