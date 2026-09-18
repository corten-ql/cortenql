// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/fragment/Fragment.kt
use std::collections::{HashMap, HashSet};
use crate::cached_document_parser::CachedDocumentParser;
use vd_shared_graphql::selection_set_extensions::add_type_name;

// Kotlin line 15
#[derive(Debug, Clone, PartialEq)]
pub struct Fragment {
    fragment_source: FragmentSource,
    pub variables: FragmentVariables,
    pub document: String,
    pub parsed_document: Document,
    pub definition: Inferred,
    fields_map: Inferred,
}

impl Fragment {
    pub fn new(fragment_source: FragmentSource, variables: FragmentVariables) -> Self {
        Self { fragment_source, variables, document: todo!("derive property at Kotlin line 59"), parsed_document: todo!("derive property at Kotlin line 62"), definition: todo!("derive property at Kotlin line 65"), fields_map: todo!("derive property at Kotlin line 80") }
    }

    pub fn iterator(&self) -> Iterator<MergedField> {
        return self.fields_map.todo!("translate CallExpression at Kotlin line 85").list_iterator();
    }

    fn merge_fields(&self, selection_set: SelectionSet) -> Vec<MergedField> {
        return collect_fields(selection_set).todo!("translate CallExpression at Kotlin line 89").todo!("translate CallExpression at Kotlin line 91");
    }

    fn collect_fields(&self, selection_set: SelectionSet) -> Vec<Field> {
        return selection_set.selections.todo!("translate CallExpression at Kotlin line 97").flatten();
    }

    fn get_fragment_definition(&self, document: Document, variable_names: HashSet<String>) -> FragmentDefinition {
        let fragment_definitions = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 116").java);
        todo!("translate CallExpression at Kotlin line 118");
        let fragment_definition = fragment_definitions.first();
        let variable_references_by_name = fragment_definitions.all_variable_references_by_name();
        let unbound_variable_names = variable_references_by_name.keys.filter_not(todo!("translate CallableReferenceExpression at Kotlin line 125"));
        if unbound_variable_names.is_not_empty() {
            todo!("map exception to Result at Kotlin line 127");
        };
        return fragment_definition.add_type_name();
    }
}

pub struct Fragment_Companion {
    pub empty: Fragment,
}

impl Fragment_Companion {
    pub fn new() -> Self {
        Self { empty: Fragment::new(FragmentSource::companion::empty) }
    }
}

// Kotlin line 142
pub trait FragmentSource {
    fn document_string(&self) -> String;
    fn document(&self) -> Document;
}

pub struct FragmentSource_Companion {

}

impl FragmentSource_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create(&self, str: String) -> FragmentSource { FromString::new(str) }

    pub fn create(&self, doc: Document) -> FragmentSource { FromDocument::new(doc) }
}

pub struct FragmentSource_Companion_Empty {
    doc: Inferred,
}

impl FragmentSource_Companion_Empty {
    pub fn new() -> Self {
        Self { doc: Document::new_document()::build() }
    }

    pub fn document_string(&self) -> String { "".to_owned() }

    pub fn document(&self) -> Document { self.doc }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FragmentSource_Companion_FromString {
    pub str: String,
    doc: Inferred,
}

impl FragmentSource_Companion_FromString {
    pub fn new(str: String) -> Self {
        Self { str, doc: todo!("derive property at Kotlin line 171") }
    }

    pub fn document_string(&self) -> String { self.str }

    pub fn document(&self) -> Document { self.doc }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FragmentSource_Companion_FromDocument {
    pub doc: Document,
    str: Inferred,
}

impl FragmentSource_Companion_FromDocument {
    pub fn new(doc: Document) -> Self {
        Self { doc, str: todo!("derive property at Kotlin line 182") }
    }

    pub fn document_string(&self) -> String { self.str }

    pub fn document(&self) -> Document { self.doc }
}

// Kotlin line 193
pub fn fragment(fragment: String, vars: FragmentVariables) -> Fragment { Fragment::new(fragment, vars) }

// Kotlin line 198
#[derive(Debug, Clone, PartialEq)]
pub struct FragmentTraversalState {
    pub errors: Vec<Error>,
}

impl FragmentTraversalState {
    pub fn new(errors: Vec<Error>) -> Self {
        Self { errors }
    }
}

// Kotlin line 200
pub fn add_type_name(receiver: FragmentDefinition) -> FragmentDefinition {
    return self.todo!("translate CallExpression at Kotlin line 201");
}

// Kotlin line 207
pub fn to_document_string(receiver: FragmentDefinition) -> String { self.todo!("translate CallExpression at Kotlin line 209").let_(todo!("translate CallableReferenceExpression at Kotlin line 210")) }
