// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/graphql/schema/ViaductSchemaExtensions.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub fn is_in_scope(receiver: Def, scope: String) -> bool {
    return todo!("translate WhenExpression at Kotlin line 6");
}

// Kotlin line 24
fn includes_scope(receiver: Vec<AppliedDirective<KotlinAny>>, scope: String) -> bool {
    let scopes = if scope.ends_with(":private".to_owned()) {
        set_of(scope, scope.remove_suffix(":private".to_owned()));
    } else {
        set_of(scope);
    };
    self.todo!("translate CallExpression at Kotlin line 33").todo!("translate CallExpression at Kotlin line 33");
    return false;
}

// Kotlin line 42
pub fn scopes() -> Option<Vec<String>> { todo!("property initialization at Kotlin line 42") }
