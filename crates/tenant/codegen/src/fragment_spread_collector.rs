// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/FragmentSpreadCollector.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::document_parser::DocumentParser;

// Kotlin line 12
pub struct FragmentSpreadCollector {

}

impl FragmentSpreadCollector {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn append_reachable_external_fragments(&self, document: Document, known_fragments: HashMap<String, String>) -> Document {
        if known_fragments.is_empty() { return document };
        let local_names = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 26").java).todo!("translate CallExpression at Kotlin line 26").to_set();
        let reachable = collect_reachable_external_fragments(document.definitions.todo!("translate CallExpression at Kotlin line 28"), known_fragments, local_names);
        if reachable.is_empty() { return document };
        let builder = Document::new_document();
        document.definitions.for_each(todo!("translate CallableReferenceExpression at Kotlin line 41"));
        reachable.todo!("translate CallExpression at Kotlin line 42");
        return builder.build();
    }

    pub fn collect_reachable_external_fragments(&self, roots: Vec<SelectionSet>, known_fragments: HashMap<String, String>, already_defined: HashSet<String>) -> Vec<String> {
        let visited = HashSet::new();
        let result = vec![];
        let queue = ArrayDeque::new();
        roots.todo!("translate CallExpression at Kotlin line 62");
        todo!("translate WhileExpression at Kotlin line 64");
        return result;
    }
}
