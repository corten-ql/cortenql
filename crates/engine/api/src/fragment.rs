use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use apollo_compiler::ast::{Argument, Document, Field, FragmentDefinition, Selection};
use apollo_compiler::collections::IndexSet;
use apollo_compiler::{Name, Node};
use vd_shared_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable, ViaductException};
use vd_shared_graphql::ast_node::AstNode;
use vd_shared_graphql::graph_ql_oss_extensions::add_type_name;

use crate::document_parser::parse_document_cached;
use crate::JsonMap;

/// A single fragment and the values of its variables. It is parsed when it is first needed.
///
/// Its selections cannot spread other fragments, but they can have inline fragments.
#[derive(Debug, Clone)]
pub struct Fragment {
    source: FragmentSource,
    variables: JsonMap,
    definition: OnceLock<Result<Node<FragmentDefinition>, Throwable>>,
}
impl Fragment {
    pub fn new(source: impl Into<FragmentSource>, variables: JsonMap) -> Self {
        Self { source: source.into(), variables, definition: OnceLock::new() }
    }
    /// The text of the fragment.
    pub fn document(&self) -> String {
        self.source.document_string()
    }
    pub fn parsed_document(&self) -> Result<Arc<Document>, Throwable> {
        self.source.document()
    }
    pub fn variables(&self) -> &JsonMap {
        &self.variables
    }
    /// The fragment, with `__typename` added to its selections. Fails if the text is not one
    /// fragment, or if it uses a variable that has no value.
    pub fn definition(&self) -> Result<&Node<FragmentDefinition>, Throwable> {
        let result = self.definition.get_or_init(|| {
            self.find_definition().map_err(|cause| {
                let text = self.document();
                let message = format!("Error when parsing fragment: {}. Fragment string:\n\n=====\n{text}", &*cause);
                FragmentException { message, cause }.into()
            })
        });
        result.as_ref().map_err(Clone::clone)
    }
    /// The top-level fields, grouped by field name and arguments.
    pub fn merged_fields(&self) -> Result<Vec<Vec<Node<Field>>>, Throwable> {
        let mut groups: Vec<Vec<Node<Field>>> = Vec::new();
        let mut by_name: HashMap<&Name, Vec<(&[Node<Argument>], usize)>> = HashMap::new();
        for field in collect_fields(&self.definition()?.selection_set)? {
            let same_name = by_name.entry(&field.name).or_default();
            match same_name.iter().find(|(arguments, _)| *arguments == field.arguments) {
                Some((_, group)) => groups[*group].push(field.clone()),
                None => {
                    same_name.push((&field.arguments, groups.len()));
                    groups.push(vec![field.clone()]);
                }
            }
        }
        Ok(groups)
    }

    fn find_definition(&self) -> Result<Node<FragmentDefinition>, Throwable> {
        let document = self.parsed_document()?;
        let mut fragments = document.definitions.iter().filter_map(|definition| definition.as_fragment_definition());
        let (Some(fragment), None) = (fragments.next(), fragments.next()) else {
            return Err(IllegalArgumentException("Invalid fragment definition".into()).into());
        };
        let references = argument_variable_references(fragment);
        let unbound: Vec<_> = references.iter().filter(|name| !self.variables.contains_key(name.as_str())).collect();
        if !unbound.is_empty() {
            return Err(IllegalStateException(format!(
                "Fragment '{}' has unbound variables:\n{}\n\
                 Ensure they are passed in the `vars` argument when creating this fragment.",
                fragment.name,
                unbound.iter().map(|name| format!("* {name}")).collect::<Vec<_>>().join("\n")
            ))
            .into());
        }
        let mut fragment = fragment.clone();
        let selections = add_type_name(&fragment.selection_set);
        fragment.make_mut().selection_set = selections;
        Ok(fragment)
    }
}
/// Without text, as a placeholder. It has no definition.
impl Default for Fragment {
    fn default() -> Self {
        Self::new(Document::new(), JsonMap::new())
    }
}

/// The variables that are used directly as arguments. As upstream, those inside a list or an object
/// are not found.
fn argument_variable_references(fragment: &Node<FragmentDefinition>) -> IndexSet<Name> {
    let nodes = AstNode::Fragment(fragment).all_children();
    let arguments = nodes.into_iter().filter_map(|node| match node {
        AstNode::Argument(argument) => argument.value.as_variable().cloned(),
        _ => None,
    });
    arguments.collect()
}

fn collect_fields(selections: &[Selection]) -> Result<Vec<&Node<Field>>, Throwable> {
    let mut fields = Vec::new();
    for selection in selections {
        match selection {
            Selection::Field(field) => fields.push(field),
            Selection::InlineFragment(fragment) => fields.extend(collect_fields(&fragment.selection_set)?),
            Selection::FragmentSpread(_) => {
                let message = "Named fragments not supported in required selection sets";
                return Err(IllegalStateException(message.into()).into());
            }
        }
    }
    Ok(fields)
}

/// What a [`Fragment`] is made from.
#[derive(Debug, Clone)]
pub enum FragmentSource {
    Text(Arc<str>),
    Document(Arc<Document>),
}
impl FragmentSource {
    /// The original text, or the document on a single line.
    pub fn document_string(&self) -> String {
        match self {
            Self::Text(text) => text.to_string(),
            Self::Document(document) => document.serialize().no_indent().to_string(),
        }
    }
    pub fn document(&self) -> Result<Arc<Document>, Throwable> {
        match self {
            Self::Text(text) => parse_document_cached(text),
            Self::Document(document) => Ok(document.clone()),
        }
    }
}
impl From<&str> for FragmentSource {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}
impl From<String> for FragmentSource {
    fn from(text: String) -> Self {
        Self::Text(text.into())
    }
}
impl From<Document> for FragmentSource {
    fn from(document: Document) -> Self {
        Self::Document(Arc::new(document))
    }
}

/// A [`Fragment`] has no usable definition. Upstream: an `IllegalStateException` with a cause.
#[derive(Debug, Clone)]
pub struct FragmentException {
    message: String,
    cause: Throwable,
}
impl std::fmt::Display for FragmentException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for FragmentException {}
impl ViaductException for FragmentException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        Some(&self.cause)
    }
}
