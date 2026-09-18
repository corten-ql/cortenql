// Draft only. Source core/shared/graphql/src/main/kotlin/viaduct/graphql/utils/DeferUsage.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 10
#[derive(Debug, Clone, PartialEq)]
pub struct DeferUsage {
    pub fragment_name: Option<String>,
    pub source_location: Option<SourceLocation>,
}

impl DeferUsage {
    pub fn new(fragment_name: Option<String>, source_location: Option<SourceLocation>) -> Self {
        Self { fragment_name, source_location }
    }

    pub fn to_string(&self) -> String { todo!("translate CallExpression at Kotlin line 13") }
}

// Kotlin line 20
pub fn find_defer_usages(receiver: ParsedSelections) -> Vec<DeferUsage> {
    let entry_fragment = fragment_map.values.todo!("translate CallExpression at Kotlin line 22");
    return find_defer_usages(entry_fragment.unwrap_or_else(|| selections), fragment_map);
}

// Kotlin line 26
pub fn find_defer_usages(root: Node<KotlinAny>, fragment_map: HashMap<String, FragmentDefinition>) -> Vec<DeferUsage> {
    let usages = vec![];
    let visited_fragments = HashSet::new();
    todo!("translate NamedFunction at Kotlin line 38");
    visit(root, None);
    return usages;
}
