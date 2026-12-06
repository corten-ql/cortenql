use apollo_compiler::parser::{SourceMap, SourceSpan};

use crate::default_schema_factory::SDL_FILENAME;

/// A location in a GraphQL document. Lines and columns start at 1.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SourceLocation {
    pub line: i32,
    pub column: i32,
    pub source_name: Option<String>,
}

impl SourceLocation {
    pub fn new(line: i32, column: i32, source_name: Option<String>) -> Self {
        Self { line, column, source_name }
    }

    /// Definitions supplied by the framework have no real position, so they report -1:-1.
    pub fn from_span(span: SourceSpan, sources: &SourceMap) -> Option<Self> {
        let source_name = sources.get(&span.file_id())?.path().to_string_lossy().into_owned();
        if source_name == SDL_FILENAME {
            return Some(Self::new(-1, -1, Some(source_name)));
        }
        let position = span.line_column(sources)?;
        Some(Self::new(position.line as i32, position.column as i32, Some(source_name)))
    }
}
