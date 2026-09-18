// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/validation/IncrementalDirectiveValidation.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_graphql::value_extensions::raw_value;

// Kotlin line 45
pub const SUBSCRIPTION_DEFER_MESSAGE: &'static str = "The @defer directive is not supported on subscription operations. Disable it with if: false.";

// Kotlin line 48
pub struct IncrementalDirectiveValidation {
    wrapped_provider: PreparsedDocumentProvider,
    schema: EngineSchema,
}

impl IncrementalDirectiveValidation {
    pub fn new(wrapped_provider: PreparsedDocumentProvider, schema: EngineSchema) -> Self {
        Self { wrapped_provider, schema }
    }

    pub fn get_document_async(&self, execution_input: ExecutionInput, parse_and_validate_function: Function<ExecutionInput, PreparsedDocumentEntry>) -> CompletableFuture<Option<PreparsedDocumentEntry>> { self.wrapped_provider.todo!("translate CallExpression at Kotlin line 60") }
}

// Kotlin line 74
fn validate_labels(document: Document) -> Vec<ValidationError> {
    let errors = vec![];
    let first_directive_by_label = HashMap::new();
    let visitor = todo!("translate ObjectLiteralExpression at Kotlin line 83");
    Traverser::todo!("translate CallExpression at Kotlin line 115")::traverse(document, visitor);
    return errors;
}

// Kotlin line 119
#[derive(Debug, Clone, PartialEq)]
pub struct RootSelection {
    pub selection: Selection<KotlinAny>,
    pub query_path: Vec<String>,
    pub namespace_type: Option<GraphQLObjectType>,
}

impl RootSelection {
    pub fn new(selection: Selection<KotlinAny>, query_path: Vec<String>, namespace_type: Option<GraphQLObjectType>) -> Self {
        Self { selection, query_path, namespace_type }
    }
}

// Kotlin line 126
fn validate_root_fields(document: Document, schema: EngineSchema, errors: Vec<ValidationError>) {
    if errors.len() >= GraphQLValidator::get_max_validation_errors() { return };
    let operations = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 138").java).todo!("translate CallExpression at Kotlin line 139");
    if operations.is_empty() { return };
    let fragments = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 141").java).todo!("translate CallExpression at Kotlin line 141");
    todo!("translate ForExpression at Kotlin line 142");
}

// Kotlin line 193
#[derive(Debug, Clone, PartialEq)]
pub struct SubscriptionSelection {
    pub selection: Selection<KotlinAny>,
    pub query_path: Vec<String>,
    pub parent_spreads: Vec<FragmentSpread>,
    pub at_root: bool,
}

impl SubscriptionSelection {
    pub fn new(selection: Selection<KotlinAny>, query_path: Vec<String>, parent_spreads: Vec<FragmentSpread>, at_root: bool) -> Self {
        Self { selection, query_path, parent_spreads, at_root }
    }
}

// Kotlin line 200
fn validate_subscription_operations(document: Document, errors: Vec<ValidationError>) {
    if errors.len() >= GraphQLValidator::get_max_validation_errors() { return };
    let operations = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 211").java).todo!("translate CallExpression at Kotlin line 212");
    if operations.is_empty() { return };
    let fragments = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 214").java).todo!("translate CallExpression at Kotlin line 214");
    todo!("translate ForExpression at Kotlin line 215");
}

// Kotlin line 257
fn can_be_excluded(container: DirectivesContainer<KotlinAny>) -> bool { container.directives.todo!("translate CallExpression at Kotlin line 258") }

// Kotlin line 267
pub fn subscription_defer_error(directive: Directive, path: ResultPath) -> GraphQLError { GraphqlErrorBuilder::new_error()::message(SUBSCRIPTION_DEFER_MESSAGE)::error_type(ErrorType::data_fetching_exception)::location(directive.source_location)::path(path)::build() }

// Kotlin line 279
pub struct SubscriptionDeferChecks {
    execution_id: ExecutionId,
    decisions: Inferred,
}

impl SubscriptionDeferChecks {
    pub fn new(execution_id: ExecutionId) -> Self {
        Self { execution_id, decisions: ConcurrentHashMap::new() }
    }

    fn error(&self, environment: DataFetchingEnvironment, object_type: GraphQLObjectType, path: ResultPath) -> Option<GraphQLError> {
        todo!("translate ForExpression at Kotlin line 298");
        return None;
    }
}

pub struct SubscriptionDeferChecks_Companion {

}

impl SubscriptionDeferChecks_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn error(&self, environment: DataFetchingEnvironment, object_type_name: String, path: ResultPath) -> Option<GraphQLError> {
        if todo!("translate SafeQualifiedExpression at Kotlin line 313") != OperationDefinition::operation::subscription { return None };
        let checks = require_not_null(environment.graph_ql_context.todo!("translate CallExpression at Kotlin line 315"));
        return checks.error(environment, environment.graph_ql_schema.get_object_type(object_type_name), path);
    }
}

// Kotlin line 325
fn find_enabled_defer(field: Field, object_type: GraphQLObjectType, environment: DataFetchingEnvironment) -> Option<Directive> {
    let selections = todo!("translate SafeQualifiedExpression at Kotlin line 335").unwrap_or_else(|| return None);
    let schema = environment.graph_ql_schema;
    let variables = environment.variables;
    let conditional_nodes = ConditionalNodes::new();
    let visited_fragments = HashSet::new();
    let pending = ArrayDeque::new();
    pending.add_all(selections.as_reversed());
    todo!("translate WhileExpression at Kotlin line 342");
    return None;
}
