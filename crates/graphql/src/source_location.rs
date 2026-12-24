//! Positions in GraphQL source text, as error messages and results report them.
//!
//! [`SourceLocation`] is the crate's own position type, converted from the spans of `apollo-compiler`.
//! `parsed_selections`, `defer_usage` and the scope validation errors all carry it.
use apollo_compiler::parser::{SourceMap, SourceSpan};

use crate::default_schema_factory::SDL_FILENAME;

/// A location in a GraphQL document. Lines and columns start at 1.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SourceLocation {
    /// The line, starting at 1, or -1 for definitions supplied by the framework.
    pub line: i32,
    /// The column, starting at 1, or -1 for definitions supplied by the framework.
    pub column: i32,
    /// The name of the source file or document the location is in, when known.
    pub source_name: Option<String>,
}

impl SourceLocation {
    /// A location from its parts, without checking them.
    pub fn new(line: i32, column: i32, source_name: Option<String>) -> Self {
        Self { line, column, source_name }
    }

    /// The location of the start of `span`.
    ///
    /// Definitions supplied by the framework have no real position, so they report -1:-1. Returns `None`
    /// when the span's file is not in `sources` or its position cannot be computed.
    pub fn from_span(span: SourceSpan, sources: &SourceMap) -> Option<Self> {
        let source_name = sources.get(&span.file_id())?.path().to_string_lossy().into_owned();
        if source_name == SDL_FILENAME {
            return Some(Self::new(-1, -1, Some(source_name)));
        }
        let (line, column) = line_and_column(span, sources)?;
        Some(Self::new(line, column, Some(source_name)))
    }
}

/// The line and column of the start of `span`, as graphql-java counts them: only a line feed starts a new line, and
/// the column counts characters. `SourceSpan::line_column` counts bytes, so a letter like `ü` moves what is behind it.
pub(crate) fn line_and_column(span: SourceSpan, sources: &SourceMap) -> Option<(i32, i32)> {
    let before = sources.get(&span.file_id())?.source_text().get(..span.offset())?;
    let line_start = before.rfind('\n').map_or(0, |at| at + 1);
    let line = before.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let column = before[line_start..].chars().count() + 1;
    Some((line as i32, column as i32))
}

/// Where the span starts, for the end of an error message: ` at film.graphqls:3:1`. Empty if that is not known.
pub(crate) fn at(span: Option<SourceSpan>, sources: &SourceMap) -> String {
    let place = span.and_then(|span| {
        let (line, column) = line_and_column(span, sources)?;
        Some(format!(" at {}:{line}:{column}", sources.get(&span.file_id())?.path().display()))
    });
    place.unwrap_or_default()
}
