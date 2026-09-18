// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/ksp/ResolverParams.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub trait ResolverParams {
    fn impl_fqn(&self) -> String;
    fn type_name(&self) -> String;
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolverParams_Node {
    pub impl_fqn: String,
    pub type_name: String,
    pub resolver_base_class: String,
    pub attribution: String,
    pub is_batching: bool,
    pub is_selective: bool,
}

impl ResolverParams_Node {
    pub fn new(impl_fqn: String, type_name: String, resolver_base_class: String, attribution: String, is_batching: bool, is_selective: bool) -> Self {
        Self { impl_fqn, type_name, resolver_base_class, attribution, is_batching, is_selective }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolverParams_Field {
    pub impl_fqn: String,
    pub type_name: String,
    pub field_name: String,
    pub resolver_base_class: String,
    pub attribution: String,
    pub is_batching: bool,
    pub is_selective: bool,
    pub object_selections: Option<SelectionsBlock>,
    pub query_selections: Option<SelectionsBlock>,
    pub has_arguments: bool,
    pub query_type_name: String,
    pub return_type_name: Option<String>,
}

impl ResolverParams_Field {
    pub fn new(impl_fqn: String, type_name: String, field_name: String, resolver_base_class: String, attribution: String, is_batching: bool, is_selective: bool, object_selections: Option<SelectionsBlock>, query_selections: Option<SelectionsBlock>, has_arguments: bool, query_type_name: String, return_type_name: Option<String>) -> Self {
        Self { impl_fqn, type_name, field_name, resolver_base_class, attribution, is_batching, is_selective, object_selections, query_selections, has_arguments, query_type_name, return_type_name }
    }
}

// Kotlin line 46
#[derive(Debug, Clone, PartialEq)]
pub struct SelectionsBlock {
    pub selections: String,
    pub variables_providers: Vec<VariableProviderDescriptor>,
}

impl SelectionsBlock {
    pub fn new(selections: String, variables_providers: Vec<VariableProviderDescriptor>) -> Self {
        Self { selections, variables_providers }
    }
}

// Kotlin line 51
#[derive(Debug, Clone, PartialEq)]
pub struct VariableProviderDescriptor {
    pub kind: String,
    pub name: String,
    pub path: Option<String>,
    pub provided_variables: HashMap<String, String>,
}

impl VariableProviderDescriptor {
    pub fn new(kind: String, name: String, path: Option<String>, provided_variables: HashMap<String, String>) -> Self {
        Self { kind, name, path, provided_variables }
    }
}

// Kotlin line 58
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationKind {
    QUERY,
    MUTATION
}

// Kotlin line 64
#[derive(Debug, Clone, PartialEq)]
pub struct NamedFragmentDescriptor {
    pub text: String,
    pub grt_type_name: Option<String>,
}

impl NamedFragmentDescriptor {
    pub fn new(text: String, grt_type_name: Option<String>) -> Self {
        Self { text, grt_type_name }
    }
}

// Kotlin line 78
#[derive(Debug, Clone, PartialEq)]
pub struct OperationDescriptor {
    pub text: String,
    pub kind: OperationKind,
    pub impl_fqn: String,
}

impl OperationDescriptor {
    pub fn new(text: String, kind: OperationKind, impl_fqn: String) -> Self {
        Self { text, kind, impl_fqn }
    }
}

// Kotlin line 86
#[derive(Debug, Clone, PartialEq)]
pub struct PerSourceDescriptorFile {
    pub nodes: Vec<Node>,
    pub fields: Vec<Field>,
    pub grt_package_prefix: Option<String>,
    pub bootstrap_class: Option<String>,
    pub named_fragments: Vec<NamedFragmentDescriptor>,
    pub named_operations: Vec<OperationDescriptor>,
}

impl PerSourceDescriptorFile {
    pub fn new(nodes: Vec<Node>, fields: Vec<Field>, grt_package_prefix: Option<String>, bootstrap_class: Option<String>, named_fragments: Vec<NamedFragmentDescriptor>, named_operations: Vec<OperationDescriptor>) -> Self {
        Self { nodes, fields, grt_package_prefix, bootstrap_class, named_fragments, named_operations }
    }

    pub fn is_empty(&self) -> bool { self.nodes.is_empty() && self.fields.is_empty() && self.bootstrap_class == None && self.named_fragments.is_empty() && self.named_operations.is_empty() }
}
