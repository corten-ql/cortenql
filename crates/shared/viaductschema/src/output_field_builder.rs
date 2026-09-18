// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/OutputFieldBuilder.kt
use std::collections::{HashMap, HashSet};
use vd_shared_utils::h_map::HMap;

// Kotlin line 5
pub trait OutputFieldBuilder {
    fn name(&self) -> String;
    fn type_(&self) -> TypeExprBuilder;
    fn state(&self) -> Inferred { BuilderElementState::new(self) }
    fn arguments(&self) -> Inferred { vec![] }
    fn add_argument(&self, argument: ArgumentBuilder) -> OutputFieldBuilder { todo!("translate CallExpression at Kotlin line 14") }
    fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> OutputFieldBuilder { todo!("translate CallExpression at Kotlin line 20") }
    fn description(&self, description: Option<String>) -> OutputFieldBuilder { todo!("translate CallExpression at Kotlin line 25") }
    fn put<T>(&self, key: Key<T>, value: T) -> OutputFieldBuilder { todo!("translate CallExpression at Kotlin line 33") }
    fn claim(&self, owner: KotlinAny) -> Inferred { self.state.claim(owner) }
}
