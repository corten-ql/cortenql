//! Parses and validates the documents of clients.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use apollo_compiler::ast::{Definition, Document, OperationDefinition, OperationType, Selection};
use apollo_compiler::diagnostic::ToCliReport;
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::source_location::SourceLocation;
use cortenql_graphql::validation::{validate_document, ValidationError, ValidationErrorType};

use crate::api::engine_schema::EngineSchema;
use crate::api::graphql_error::{ErrorClassification, GraphQLError};
use crate::api::ExecutionInput;
use crate::runtime::incremental::directive_validation::validate_incremental_directives;
use crate::runtime::instrumentation::{completed, dispatched, Instrumentation};
use crate::wiring::query_limits::QueryLimits;

/// The result of something that fails only if an instrumentation or the engine itself fails.
type Outcome<T> = Result<T, Throwable>;

/// A parsed document and what is wrong with it. Cheap to clone.
/// graphql-java: `PreparsedDocumentEntry`.
#[derive(Debug, Clone)]
pub struct PreparsedDocument {
    /// `None` if the text could not be parsed.
    pub document: Option<Arc<Document>>,
    /// Syntax errors or validation errors. The operation is executed only if there are none.
    pub errors: Arc<[GraphQLError]>,
}

/// Can keep documents, so that they do not have to be parsed and validated for every request. Each
/// engine needs its own, since documents are validated against its schema.
/// graphql-java: `PreparsedDocumentProvider`.
pub trait PreparsedDocumentProvider: Send + Sync {
    /// `parse_and_validate` only looks at the text of the operation. It fails if an instrumentation
    /// does.
    fn document(
        &self,
        input: &ExecutionInput,
        parse_and_validate: &dyn Fn(&ExecutionInput) -> Outcome<PreparsedDocument>,
    ) -> Outcome<PreparsedDocument>;
}

/// Parses every time.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoOpPreparsedDocumentProvider;
impl PreparsedDocumentProvider for NoOpPreparsedDocumentProvider {
    fn document(
        &self,
        input: &ExecutionInput,
        parse_and_validate: &dyn Fn(&ExecutionInput) -> Outcome<PreparsedDocument>,
    ) -> Outcome<PreparsedDocument> {
        parse_and_validate(input)
    }
}

/// Parses the operation text and validates the document against `schema`, including the rules for
/// `@defer` and the limits. Both steps are reported to the instrumentation.
///
/// What is wrong with the document is in the result. `Err` only if the instrumentation fails.
pub(crate) fn parse_and_validate(
    schema: &EngineSchema,
    limits: &QueryLimits,
    input: &ExecutionInput,
    instrumentation: &dyn Instrumentation,
) -> Outcome<PreparsedDocument> {
    let observation = instrumentation.begin_parse(input)?;
    dispatched(&observation)?;
    let document = match parse(input.operation_text()) {
        Ok(document) => document,
        Err(error) => {
            completed(&observation, Err(&Throwable::message(error.message.clone())))?;
            return Ok(PreparsedDocument { document: None, errors: [error].into() });
        }
    };
    completed(&observation, Ok(&document))?;

    let observation = instrumentation.begin_validation(input, &document)?;
    dispatched(&observation)?;
    let mut errors = validate_document(schema.schema(), &document);
    if !errors.iter().any(|error| error.error_type.is_limit()) {
        errors.extend(validate_incremental_directives(&document, schema));
    }
    if errors.is_empty() {
        errors.extend(limits.check(&document));
    }
    let errors: Vec<_> = errors.into_iter().map(to_graph_ql_error).collect();
    completed(&observation, Ok(&errors))?;
    Ok(PreparsedDocument { errors: errors.into(), document: Some(document) })
}

/// Parses the text of an operation. A document without definitions is a syntax error, and of several
/// syntax errors only the first is kept.
fn parse(text: &str) -> Result<Arc<Document>, GraphQLError> {
    match Document::parse(text, "document.graphql") {
        Ok(document) if !document.definitions.is_empty() => Ok(Arc::new(document)),
        Ok(_) => Err(invalid_syntax("Invalid syntax : the document is empty".into(), Vec::new())),
        Err(failure) => {
            let first = failure.errors.iter().next().expect("a failure has an error");
            let span = first.error.location();
            let location = span.and_then(|span| SourceLocation::from_span(span, first.sources));
            let message = format!("Invalid syntax : {}", first.to_json().message);
            Err(invalid_syntax(message, location.into_iter().collect()))
        }
    }
}

/// An error with the classification `InvalidSyntax`.
fn invalid_syntax(message: String, locations: Vec<SourceLocation>) -> GraphQLError {
    GraphQLError {
        locations: Some(locations),
        error_type: ErrorClassification::INVALID_SYNTAX,
        ..GraphQLError::new(message)
    }
}

/// An error with the classification `ValidationError`.
fn to_graph_ql_error(error: ValidationError) -> GraphQLError {
    GraphQLError {
        locations: Some(error.locations),
        error_type: ErrorClassification::VALIDATION_ERROR,
        ..GraphQLError::new(error.message)
    }
}

/// Whether an operation asks about the schema (`__schema` or `__type`) and whether it asks for
/// anything else. Fields below these do not matter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Introspections {
    /// Whether `__schema` or `__type` is selected.
    has_introspection: bool,
    /// Whether any other field is selected.
    has_non_introspection: bool,
}
impl Introspections {
    /// `None` if a fragment does not exist.
    fn of(operation: &OperationDefinition, document: &Document) -> Option<Self> {
        let fragments = document.definitions.iter().filter_map(Definition::as_fragment_definition);
        // If a name is used twice, the first fragment counts.
        let fragments: HashMap<_, _> = fragments.rev().map(|fragment| (&fragment.name, fragment)).collect();
        let mut found = Self::default();
        let mut visited = HashSet::new();
        let mut pending: Vec<&Selection> = operation.selection_set.iter().collect();
        while let Some(selection) = pending.pop() {
            match selection {
                Selection::Field(field) => {
                    let names = ["__schema", "__type"];
                    let is_introspection = names.iter().any(|name| field.name.eq_ignore_ascii_case(name));
                    found.has_introspection |= is_introspection;
                    found.has_non_introspection |= !is_introspection;
                }
                Selection::InlineFragment(fragment) => pending.extend(&fragment.selection_set),
                Selection::FragmentSpread(spread) if visited.insert(&spread.fragment_name) => {
                    pending.extend(&fragments.get(&spread.fragment_name)?.selection_set);
                }
                Selection::FragmentSpread(_) => {}
            }
        }
        Some(found)
    }
}

/// Whether the operation asks about the schema, with an error if it may not do that. Only queries
/// may, and only if they ask for nothing else.
/// Upstream: `IntrospectionRestrictingPreparsedDocumentProvider`.
pub(crate) fn check_introspections(document: &Document, operation_name: Option<&str>) -> (bool, Option<GraphQLError>) {
    let mut operations = document.definitions.iter().filter_map(Definition::as_operation_definition);
    // Like execution, this takes an empty name for no name. Upstream does not find an operation
    // then, so such a request could see the parts of the schema that are hidden from the client.
    let operation = match operation_name.filter(|name| !name.is_empty()) {
        Some(name) => operations.find(|operation| operation.name.as_ref().is_some_and(|own| own == name)),
        None => operations.next(),
    };
    let Some(operation) = operation else { return (false, None) };
    let found = Introspections::of(operation, document).unwrap_or_default();
    if !found.has_introspection {
        return (false, None);
    }
    let message = match operation.operation_type {
        OperationType::Query if !found.has_non_introspection => return (true, None),
        OperationType::Query => "Introspective queries cannot select non-introspective fields.".to_owned(),
        other => format!("{} operations cannot introspect the schema.", other.name().to_uppercase()),
    };
    let error = ValidationError::new(ValidationErrorType::SubselectionNotAllowed, message);
    (true, Some(to_graph_ql_error(error)))
}
