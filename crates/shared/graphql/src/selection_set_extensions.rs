// Draft only. Source core/shared/graphql/src/main/kotlin/viaduct/graphql/utils/SelectionSetExtensions.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub fn add_type_name(receiver: SelectionSet) -> SelectionSet {
    let mut fields = self.selections.todo!("translate CallExpression at Kotlin line 9");
    if fields.todo!("translate CallExpression at Kotlin line 35") {
        fields = fields + Field::new("__typename".to_owned());
    };
    return self.todo!("translate CallExpression at Kotlin line 39");
}
