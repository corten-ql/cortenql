// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/InputFieldBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 6
pub struct InputFieldBuilder {
    pub name: String,
    pub type_: TypeExprBuilder,
    pub state: Inferred,
}

impl InputFieldBuilder {
    pub fn new(name: String, type_: TypeExprBuilder) -> Self {
        Self { name, type_, state: BuilderElementState::new(self) }
    }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> InputFieldBuilder { todo!("translate CallExpression at Kotlin line 14") }

    pub fn default_value(&self, default_value: Literal) -> InputFieldBuilder { todo!("translate CallExpression at Kotlin line 19") }

    pub fn description(&self, description: Option<String>) -> InputFieldBuilder { todo!("translate CallExpression at Kotlin line 24") }

    pub fn put<T>(&self, key: Key<T>, value: T) -> InputFieldBuilder { todo!("translate CallExpression at Kotlin line 32") }

    pub fn claim(&self, owner: KotlinAny) -> Inferred { self.state.claim(owner) }
}
