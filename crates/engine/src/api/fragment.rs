//! A fragment with the values of its variables: the form in which selections go back to tenant code
//! as text.
use std::sync::{Arc, OnceLock};

use apollo_compiler::ast::{Document, FragmentDefinition};
use apollo_compiler::collections::IndexSet;
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{CortenQLException, IllegalArgumentException, IllegalStateException, Throwable};
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::extensions::add_type_name;

use crate::api::document_parser::parse_document_cached;
use crate::api::JsonMap;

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
    /// Does not parse or check anything yet. See [`definition`](Self::definition).
    pub fn new(source: impl Into<FragmentSource>, variables: JsonMap) -> Self {
        Self { source: source.into(), variables, definition: OnceLock::new() }
    }
    /// The text of the fragment.
    pub fn document(&self) -> String {
        self.source.document_string()
    }
    /// The whole document. Text is parsed here, through the document cache. Fails if it is not valid syntax.
    pub fn parsed_document(&self) -> Result<Arc<Document>, Throwable> {
        self.source.document()
    }
    /// The values of the variables that the fragment uses.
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

    /// Finds the single fragment of the document, checks its variables and adds `__typename`.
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

/// What a [`Fragment`] is made from.
#[derive(Debug, Clone)]
pub enum FragmentSource {
    /// The text of a document. Parsed on demand.
    Text(Arc<str>),
    /// A document that is already parsed.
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
    /// The parsed document. Fails for text that is not valid syntax.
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
impl CortenQLException for FragmentException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        Some(&self.cause)
    }
}
