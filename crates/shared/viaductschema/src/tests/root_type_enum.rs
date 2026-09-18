// Draft only. Source core/shared/viaductschema/src/testFixtures/kotlin/viaduct/graphql/schema/cli/RootTypeEnum.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootTypeEnum {
    QUERY,
    MUTATION,
    SUBSCRIPTION
}

// Kotlin line 14
pub fn root_type_def(receiver: ViaductSchema, root_type: RootTypeEnum) -> Option<Object> { todo!("translate WhenExpression at Kotlin line 18") }

// Kotlin line 24
pub fn roots(receiver: ViaductSchema, root_type: RootTypeEnum) -> Iterator<Vec<String>> { todo!("translate ObjectLiteralExpression at Kotlin line 33") }

// Kotlin line 99
pub fn collect_all_root_fields(receiver: ViaductSchema) -> HashSet<Field> {
    let roots = HashSet::new();
    todo!("translate ForExpression at Kotlin line 106");
    return roots;
}
