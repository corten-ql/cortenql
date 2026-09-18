// Draft only. Source core/tenant/ksp/src/main/kotlin/viaduct/ksp/validation/ResolverFragmentSpec.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::document_parser::DocumentParser;
use crate::resolver_symbol_extensions::convert_to_full_fragment;
use crate::resolver_symbol_extensions::extract_type_name_from_base_class;

// Kotlin line 11
#[derive(Debug, Clone, PartialEq)]
pub struct ResolverFragmentSpec {
    pub fragment: String,
    pub metadata: Metadata,
}

impl ResolverFragmentSpec {
    pub fn new(fragment: String, metadata: Metadata) -> Self {
        Self { fragment, metadata }
    }

    pub fn to_string(&self) -> String {
        let json = object_mapper.write_value_as_string(self.metadata);
        return todo!("translate CallExpression at Kotlin line 40");
    }

    pub fn fragment_document(&self) -> Inferred { DocumentParser::parse(self.fragment) }
}

pub struct ResolverFragmentSpec_Companion {
    metadata_start: String,
    metadata_end: String,
    metadata_pattern: Inferred,
    pub block_split_pattern: Inferred,
    object_mapper: Inferred,
}

impl ResolverFragmentSpec_Companion {
    pub fn new() -> Self {
        Self { metadata_start: "<METADATA>".to_owned(), metadata_end: "</METADATA>".to_owned(), metadata_pattern: Regex::new(todo!("translate StringTemplateExpression at Kotlin line 51")), block_split_pattern: Regex::new(todo!("translate StringTemplateExpression at Kotlin line 54")), object_mapper: jackson_object_mapper() }
    }

    pub fn from_string(&self, fragment_block: String) -> ResolverFragmentSpec {
        let match_ = todo!("translate CallExpression at Kotlin line 69");
        let json = match_.group_values[1];
        let metadata = self.object_mapper.read_value(json);
        let fragment = fragment_block.substring_after(self.metadata_end).trim();
        todo!("translate CallExpression at Kotlin line 77");
        return ResolverFragmentSpec::new(fragment, metadata);
    }

    pub fn from_resolver_annotation_argument(&self, fragment_type: ResolverFragmentType, argument_value: Option<KotlinAny>, ksclass: KSClassDeclaration, source_file_name: String) -> Option<ResolverFragmentSpec> {
        let fragment_string = todo!("translate SafeQualifiedExpression at Kotlin line 88").unwrap_or_else(|| return None);
        let type_name = ksclass.extract_type_name_from_base_class();
        let fragment_type_name = todo!("translate WhenExpression at Kotlin line 92");
        let full_fragment = convert_to_full_fragment(fragment_string, fragment_type_name);
        return ResolverFragmentSpec::new(full_fragment, Metadata::new(ksclass.package_name.as_string(), ksclass.simple_name.as_string(), source_file_name, type_name, fragment_type));
    }
}

// Kotlin line 112
#[derive(Debug, Clone, PartialEq)]
pub struct Metadata {
    pub package_name: String,
    pub class_name: String,
    pub source_file_name: String,
    pub type_name: String,
    pub fragment_type: ResolverFragmentType,
    pub full_class_name: String,
}

impl Metadata {
    pub fn new(package_name: String, class_name: String, source_file_name: String, type_name: String, fragment_type: ResolverFragmentType) -> Self {
        Self { package_name, class_name, source_file_name, type_name, fragment_type, full_class_name: todo!("derive property at Kotlin line 131") }
    }
}

// Kotlin line 135
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolverFragmentType {
    OBJECT,
    QUERY
}
