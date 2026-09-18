// Draft only. Source core/shared/graphql/src/main/kotlin/viaduct/graphql/utils/ParsedSelections.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 15
pub struct ParsedSelections {
    pub type_name: String,
    pub selections: GJSelectionSet,
    pub fragment_map: HashMap<String, FragmentDefinition>,
}

impl ParsedSelections {
    pub fn new(type_name: String, selections: GJSelectionSet, fragment_map: HashMap<String, FragmentDefinition>) -> Self {
        Self { type_name, selections, fragment_map }
    }

    pub fn to_document(&self) -> Document { Document::new_document()::definitions(self.fragment_map.values.to_list())::build() }

    pub fn filter_to_path(&self, path: Vec<String>) -> Option<ParsedSelections> { PathFilter::new(self)::filter(path) }

    pub fn to_string(&self) -> String { AstPrinter::print_ast(to_document()) }
}

pub struct ParsedSelections_Companion {

}

impl ParsedSelections_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn equals(&self, parsed_selections: Option<ParsedSelections>, other: Option<KotlinAny>) -> bool {
        if todo!("translate BinaryExpression at Kotlin line 68") { return true };
        if parsed_selections == None || todo!("translate IsExpression at Kotlin line 69") { return false };
        if parsed_selections.type_name != other.type_name { return false };
        if parsed_selections.fragment_map.len() != other.fragment_map.len() { return false };
        if parsed_selections.fragment_map.keys != other.fragment_map.keys { return false };
        if !nodes_equal(parsed_selections.selections, other.selections) { return false };
        return parsed_selections.fragment_map.todo!("translate CallExpression at Kotlin line 78");
    }

    pub fn empty(&self, type_name: String) -> ParsedSelections { ParsedSelections::new(type_name, GJSelectionSet::new(vec![]), HashMap::new()) }

    pub fn from_document(&self, type_name: String, document: Document) -> ParsedSelections {
        let fragments = document.definitions.todo!("translate CallExpression at Kotlin line 94");
        let fragment_map = fragments.todo!("translate CallExpression at Kotlin line 99").todo!("translate CallExpression at Kotlin line 99");
        let entry_fragment = SelectionsParserUtils::find_entry_point_fragment(fragments);
        todo!("translate CallExpression at Kotlin line 107");
        return ParsedSelections::new(type_name, entry_fragment.selection_set, fragment_map);
    }

    fn nodes_equal(&self, a: Node<KotlinAny>, b: Node<KotlinAny>) -> bool { AstPrinter::print_ast_compact(a) == AstPrinter::print_ast_compact(b) }
}

// Kotlin line 121
pub struct PathFilter {
    pub parsed_selections: ParsedSelections,
}

impl PathFilter {
    pub fn new(parsed_selections: ParsedSelections) -> Self {
        Self { parsed_selections }
    }

    pub fn filter(&self, path: Vec<String>) -> Option<ParsedSelections> { todo!("translate SafeQualifiedExpression at Kotlin line 123") }

    fn filter_to_path(&self, selection_set: GJSelectionSet, path: Vec<String>) -> Option<GJSelectionSet> {
        return todo!("translate SafeQualifiedExpression at Kotlin line 141");
    }

    fn filter_to_path(&self, selection: GJSelection<KotlinAny>, path: Vec<String>) -> Option<GJSelection<KotlinAny>> {
        let segment = path.first_or_null();
        return todo!("translate WhenExpression at Kotlin line 152");
    }
}
