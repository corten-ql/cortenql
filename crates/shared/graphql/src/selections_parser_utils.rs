// Draft only. Source core/shared/graphql/src/main/kotlin/viaduct/graphql/utils/SelectionsParserUtils.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 12
pub struct SelectionsParserUtils {
    pub entry_point_fragment_name: String,
    fragment_regex: Inferred,
    operation_regex: Inferred,
}

impl SelectionsParserUtils {
    pub fn new() -> Self {
        Self { entry_point_fragment_name: "Main".to_owned(), fragment_regex: Regex::new("^\\s*fragment\\s+".to_owned(), RegexOption::multiline), operation_regex: Regex::new("\\A(?:\\s*#[^\\n]*\\n)*\\s*(?:\\{|query\\b|mutation\\b|subscription\\b)".to_owned()) }
    }

    pub fn classify(&self, s: String) -> SelectionsForm { todo!("translate WhenExpression at Kotlin line 33") }

    pub fn is_shorthand_form(&self, s: String) -> bool { !s.contains(self.fragment_regex) }

    pub fn wrap_shorthand_as_fragment(&self, selections: String, type_name: String) -> String { todo!("translate StringTemplateExpression at Kotlin line 57").trim_indent() }

    pub fn normalize_to_fragment_document(&self, selections: String, type_name: String, parse: Box<dyn Fn(String) -> Document>) -> Document { todo!("translate WhenExpression at Kotlin line 74") }

    pub fn parse_operation_selections(&self, type_name: String, operation_text: String, known_fragments: HashMap<String, FragmentDefinition>, parse: Box<dyn Fn(String) -> Document>) -> ParsedSelections {
        let normalized = normalize_to_fragment_document(operation_text, type_name, parse);
        let self_contained = inline_reachable_fragments(normalized, known_fragments);
        return ParsedSelections::from_document(type_name, self_contained);
    }

    fn operation_document_as_fragment_document(&self, document: Document, type_name: String) -> Document {
        let operations = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 96").java);
        todo!("translate CallExpression at Kotlin line 97");
        let entry_fragment = FragmentDefinition::new_fragment_definition()::name(self.entry_point_fragment_name)::type_condition(TypeName::new(type_name))::selection_set(operations.single().selection_set)::build();
        let builder = Document::new_document()::definition(entry_fragment);
        document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 106").java).for_each(todo!("translate CallableReferenceExpression at Kotlin line 106"));
        return builder.build();
    }

    pub fn inline_reachable_fragments(&self, document: Document, known_fragments: HashMap<String, FragmentDefinition>) -> Document {
        if known_fragments.is_empty() { return document };
        let local_fragments = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 120").java);
        let already_defined = local_fragments.todo!("translate CallExpression at Kotlin line 121");
        let reachable = vec![];
        let queue = ArrayDeque::new();
        local_fragments.todo!("translate CallExpression at Kotlin line 124");
        todo!("translate WhileExpression at Kotlin line 126");
        if reachable.is_empty() { return document };
        let builder = Document::new_document();
        document.definitions.for_each(todo!("translate CallableReferenceExpression at Kotlin line 139"));
        reachable.for_each(todo!("translate CallableReferenceExpression at Kotlin line 140"));
        return builder.build();
    }

    fn collect_spread_names(&self, selection_set: SelectionSet, on_spread: Box<dyn Fn(String) -> ()>) {
        selection_set.selections.todo!("translate CallExpression at Kotlin line 148");
    }

    pub fn find_entry_point_fragment(&self, fragments: Vec<FragmentDefinition>) -> FragmentDefinition {
        let entry = if fragments.len() == 1 {
            fragments.first();
        } else {
            fragments.todo!("translate CallExpression at Kotlin line 167");
        };
        todo!("translate CallExpression at Kotlin line 169");
        return entry;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectionsParserUtils_SelectionsForm {
    SHORTHAND,
    FRAGMENTS,
    OPERATION
}
