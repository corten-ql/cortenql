//! Checks that a document can be executed against a schema. graphql-java: `Validator` and
//! `OperationValidator`, with the same messages.
//!
//! Viaduct turns off the limits of graphql-java on the size of queries and on introspection, so these are left out.
//! In their place there are [`MAX_SELECTION_DEPTH`] and [`MAX_VALIDATION_STEPS`].
//! The rules for `@defer` are not part of this either, since graphql-java only applies them if incremental
//! support is enabled in its context, which is never the case during validation.
//!
//! [`validate_document`] is the only entry point. It takes a [`GraphQLSchema`] and a parsed document and
//! returns [`ValidationError`]s; the engine runs it when it prepares a document for execution. Everything else in
//! this module is the single traversal that applies all rules.
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::rc::Rc;

use apollo_compiler::ast::{
    Argument, Definition, Directive, DirectiveList, DirectiveLocation, Document, Field, FragmentDefinition,
    FragmentSpread, InlineFragment, InputValueDefinition, OperationDefinition, OperationType, Selection, Type, Value,
    VariableDefinition,
};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::parser::SourceSpan;
use apollo_compiler::schema::{ExtendedType, FieldDefinition, InputObjectType};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::Throwable;
use serde_json::Map;

use crate::graphql_schema::GraphQLSchema;
use crate::scalars::{literal_text, parse_enum_literal, scalar_type};
use crate::source_location::SourceLocation;

/// graphql-java stops at this many errors. The last one says so.
pub const MAX_VALIDATION_ERRORS: usize = 100;

/// The errors of one document can be this long together, since each one can repeat a long name of the query. After
/// that, validation stops as if there were [`MAX_VALIDATION_ERRORS`].
const MAX_ERROR_BYTES: usize = 256 * 1024;

/// What a location takes in a response, such as `{"line":1,"column":1000}`. A conflict has one for each of its fields.
const LOCATION_BYTES: usize = 25;

/// How deeply selections can be nested, with fragments where they are spread.
///
/// Upstream has no limit. On the JVM a query that is too deep fails with a `StackOverflowError`, but
/// here it would end the process. Queries of real clients nest less than 50.
pub const MAX_SELECTION_DEPTH: usize = 250;

/// How much work the validation of one document may take, about one step for each selection that it looks at.
///
/// The rules look at a selection again for each operation that uses it, and for each combination of fields that end up
/// in the same place of the response. Large queries of real clients take some ten thousand steps, but one of a few
/// kilobytes can be written to take billions. graphql-java has limits too, which upstream turns off.
pub const MAX_VALIDATION_STEPS: usize = 1_000_000;

/// The kind of a [`ValidationError`].
///
/// The same names as in graphql-java, since they are part of the messages. `Display` prints the name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValidationErrorType {
    /// Validation stopped because [`MAX_VALIDATION_ERRORS`] was reached. Always the last error.
    MaxValidationErrorsReached,
    /// A literal does not fit the type of its argument.
    WrongType,
    /// A named type is not in the schema.
    UnknownType,
    /// A field whose type is not a scalar or enum has no selections.
    SubselectionRequired,
    /// A field of a scalar or enum type has selections.
    SubselectionNotAllowed,
    /// The default value of a variable does not fit its type.
    BadValueForDefaultArg,
    /// A field is not defined on the type it is selected on.
    FieldUndefined,
    /// An inline fragment is on a type that is not an object, interface or union.
    InlineFragmentTypeConditionInvalid,
    /// A fragment definition is on a type that is not an object, interface or union.
    FragmentTypeConditionInvalid,
    /// A field is given an argument it does not define.
    UnknownArgument,
    /// A spread names a fragment that the document does not define.
    UndefinedFragment,
    /// A variable is declared with a type that is not an input type.
    NonInputTypeOnVariable,
    /// A fragment is not spread by any operation, directly or through other fragments.
    UnusedFragment,
    /// A required argument of a field is missing.
    MissingFieldArgument,
    /// A required argument of a directive is missing.
    MissingDirectiveArgument,
    /// A variable is used where its type is not accepted.
    VariableTypeMismatch,
    /// A directive is not defined in the schema. Also used for an unknown argument of a directive.
    UnknownDirective,
    /// A directive is used in a location its definition does not allow.
    MisplacedDirective,
    /// A variable is used that the operation does not declare.
    UndefinedVariable,
    /// An operation declares a variable that it never uses.
    UnusedVariable,
    /// A fragment spreads itself, directly or through other fragments.
    FragmentCycle,
    /// Two fields with the same response key cannot be merged.
    FieldsConflict,
    /// A fragment is spread where its type condition can never match the parent type.
    InvalidFragmentType,
    /// An anonymous operation is not the only operation of the document.
    LoneAnonymousOperationViolation,
    /// The document contains a type system definition.
    NonExecutableDefinition,
    /// Two operations have the same name.
    DuplicateOperationName,
    /// Two fragments have the same name.
    DuplicateFragmentName,
    /// A non-repeatable directive is applied twice in one place.
    DuplicateDirectiveName,
    /// An argument is given twice.
    DuplicateArgumentNames,
    /// An operation declares two variables with the same name.
    DuplicateVariableName,
    /// A non-null argument of a field is given `null`.
    NullValueForNonNullArgument,
    /// A subscription selects more than one root field.
    SubscriptionMultipleRootFields,
    /// The root field of a subscription is an introspection field.
    SubscriptionIntrospectionRootField,
    /// An input object literal has the same field twice.
    UniqueObjectFieldName,
    /// A mutation or subscription is sent to a schema that has no such root type.
    UnknownOperation,
    /// Selections are nested more deeply than [`MAX_SELECTION_DEPTH`]. Then this is the only error.
    MaxQueryDepthExceeded,
    /// Validation took more than [`MAX_VALIDATION_STEPS`]. Then this is the only error.
    MaxValidationStepsExceeded,
    /// An operation selects more fields than the engine allows.
    MaxQueryFieldsExceeded,
    /// A question about the schema whose answer would be much larger than the schema.
    BadFaithIntrospection,
    /// A question about the schema, although the engine does not allow any.
    IntrospectionDisabled,
}
impl ValidationErrorType {
    /// Whether the document is too large to be checked, so that nobody knows what else is wrong with it.
    pub fn is_limit(self) -> bool {
        matches!(self, Self::MaxQueryDepthExceeded | Self::MaxValidationStepsExceeded)
    }
}
impl fmt::Display for ValidationErrorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// One mistake in a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    /// Which rule was broken.
    pub error_type: ValidationErrorType,
    /// The message as graphql-java words it: `Validation error (Type@[path]) : description`.
    pub message: String,
    /// Where the mistake is. Several for a conflict between fields, none when the location is unknown.
    pub locations: Vec<SourceLocation>,
    /// The names of the fields and fragments around the error.
    pub query_path: Vec<String>,
}
impl ValidationError {
    /// An error without locations or path. `message` is used as it is, without the usual prefix.
    pub fn new(error_type: ValidationErrorType, message: impl Into<String>) -> Self {
        Self { error_type, message: message.into(), locations: Vec::new(), query_path: Vec::new() }
    }
}

/// All mistakes in a document, in the order graphql-java finds them.
///
/// An empty list means the document is valid. At most [`MAX_VALIDATION_ERRORS`] errors are returned. A
/// document that nests selections more deeply than [`MAX_SELECTION_DEPTH`] gets that one error and is not
/// checked further, and neither is one that takes more than [`MAX_VALIDATION_STEPS`].
pub fn validate_document(schema: &GraphQLSchema, document: &Document) -> Vec<ValidationError> {
    if let Some(depth) = excessive_depth(document) {
        let message = format!("Query depth {depth} exceeds maximum allowed depth {MAX_SELECTION_DEPTH}");
        return vec![ValidationError::new(ValidationErrorType::MaxQueryDepthExceeded, message)];
    }
    let mut validator = Validator::new(schema, document);
    // An `Err` only says that validation stopped early, and the last error says why.
    let _ = validator.check_document();
    validator.errors
}

/// The depth of the deepest operation, if it is over the limit. Does not recurse through fragments.
fn excessive_depth(document: &Document) -> Option<usize> {
    /// The depth, and the spreads with the depth they are at.
    fn measure(selections: &[Selection]) -> (usize, Vec<(&Name, usize)>) {
        let (mut deepest, mut spreads, mut pending) = (0, Vec::new(), vec![(selections, 1)]);
        while let Some((selections, depth)) = pending.pop() {
            deepest = deepest.max(depth);
            for selection in selections {
                match selection {
                    Selection::Field(field) if field.selection_set.is_empty() => {}
                    Selection::Field(field) => pending.push((&field.selection_set, depth + 1)),
                    Selection::InlineFragment(fragment) => pending.push((&fragment.selection_set, depth + 1)),
                    Selection::FragmentSpread(spread) => spreads.push((&spread.fragment_name, depth)),
                }
            }
        }
        (deepest, spreads)
    }
    let fragments = fragments_by_name(document);
    let measured: HashMap<&Name, _> =
        fragments.iter().map(|(name, fragment)| (*name, measure(&fragment.selection_set))).collect();
    // Circular fragments are visited once. They are at most as deep as all fragments together.
    let all_fragments: usize = measured.values().map(|(depth, _)| depth).sum();
    let operations: Vec<_> = document
        .definitions
        .iter()
        .filter_map(Definition::as_operation_definition)
        .map(|operation| measure(&operation.selection_set))
        .collect();
    let deepest_operation = operations.iter().map(|(depth, _)| *depth).max()?;
    if deepest_operation + all_fragments <= MAX_SELECTION_DEPTH {
        return None;
    }

    // Children before parents, with an explicit stack.
    let mut depths: HashMap<&Name, usize> = HashMap::new();
    let mut open: HashSet<&Name> = HashSet::new();
    for root in measured.keys() {
        let mut stack = vec![(*root, 0)];
        while let Some((name, next)) = stack.pop() {
            if next == 0 && (depths.contains_key(name) || !open.insert(name)) {
                continue;
            }
            let (own, spreads) = &measured[name];
            match spreads.get(next) {
                Some((child, _)) => {
                    stack.push((name, next + 1));
                    if open.contains(child) {
                        return Some(deepest_operation + all_fragments);
                    }
                    if measured.contains_key(child) && !depths.contains_key(child) {
                        stack.push((child, 0));
                    }
                }
                None => {
                    let nested = spreads.iter().filter_map(|(child, at)| Some(at + depths.get(child)?)).max();
                    depths.insert(name, nested.unwrap_or(0).max(*own));
                    open.remove(name);
                }
            }
        }
    }
    let depth = operations.iter().map(|(own, spreads)| {
        let nested = spreads.iter().filter_map(|(child, at)| Some(at + depths.get(child)?)).max();
        nested.unwrap_or(0).max(*own)
    });
    depth.max().filter(|depth| *depth > MAX_SELECTION_DEPTH)
}

/// If a name is used twice, the last fragment counts.
fn fragments_by_name(document: &Document) -> IndexMap<&Name, &Node<FragmentDefinition>> {
    let fragments = document.definitions.iter().filter_map(Definition::as_fragment_definition);
    fragments.map(|fragment| (&fragment.name, fragment)).collect()
}

/// There are too many errors to go on, or the document takes too much work.
struct Stopped;
/// The result of a check: `Err` only when validation must stop.
type Checked<T = ()> = Result<T, Stopped>;

/// A field in a merged selection set.
#[derive(Clone)]
struct FieldAndType<'a> {
    field: &'a Node<Field>,
    ty: Option<Type>,
    parent_type: Option<Name>,
}
/// Every field at most once.
type FieldsOfKey<'a> = IndexMap<usize, FieldAndType<'a>>;
/// The fields of a merged selection set by response key.
type FieldMap<'a> = IndexMap<&'a Name, FieldsOfKey<'a>>;

/// Fields with the same response key that cannot be merged, where they are, and why.
struct Conflict<'a> {
    fields: Vec<&'a Node<Field>>,
    path: Vec<&'a Name>,
    what: String,
}

/// The state of one validation run: the errors so far, where the traversal is, and what the rules that
/// span several nodes have seen.
struct Validator<'a> {
    schema: &'a GraphQLSchema,
    document: &'a Document,
    fragments: IndexMap<&'a Name, &'a Node<FragmentDefinition>>,
    errors: Vec<ValidationError>,
    /// How long the messages of the errors are together.
    error_bytes: usize,
    /// The work so far.
    steps: usize,

    // Where the traversal is. graphql-java: `TraversalContext`.
    output_types: Vec<Option<Type>>,
    parent_types: Vec<Option<Name>>,
    input_types: Vec<Option<Type>>,
    /// Whether the place of a value has a default.
    has_default: Vec<bool>,
    field_definitions: Vec<Option<&'a FieldDefinition>>,
    names: Vec<&'a Name>,

    in_operation: bool,
    /// Fragments are checked once on their own, and again where an operation spreads them. That time
    /// only the rules about variables apply.
    spread_depth: usize,
    visited_spreads: HashSet<&'a Name>,
    circular_fragments: HashSet<&'a Name>,
    spreads_in_definition: HashMap<&'a Name, Vec<&'a Name>>,
    spreads_in_operations: Vec<&'a Name>,
    /// The fragment definition that the traversal is in.
    current_fragment: Option<&'a Name>,
    variables: IndexMap<&'a Name, &'a Node<VariableDefinition>>,
    used_variables: HashSet<&'a Name>,
    checked_shapes: HashSet<Vec<usize>>,
    checked_parents: HashSet<Vec<usize>>,
    reported_conflicts: HashSet<Vec<usize>>,
    operation_count: usize,
    has_anonymous_operation: bool,
    operation_names: HashSet<&'a Name>,
    fragment_names: HashSet<&'a Name>,
    implementers: Option<HashMap<Name, Vec<Name>>>,
    /// The answers of `possible_types`. That of an interface can be large, and each fragment on it asks.
    possible_types: HashMap<Name, Option<Rc<HashSet<Name>>>>,
    /// The answers of `never_overlap`.
    disjoint_types: HashMap<(Name, Name), bool>,
}

use ValidationErrorType as E;

impl<'a> Validator<'a> {
    fn new(schema: &'a GraphQLSchema, document: &'a Document) -> Self {
        let mut validator = Self {
            schema,
            document,
            fragments: fragments_by_name(document),
            errors: Vec::new(),
            error_bytes: 0,
            steps: 0,
            output_types: Vec::new(),
            parent_types: Vec::new(),
            input_types: Vec::new(),
            has_default: Vec::new(),
            field_definitions: Vec::new(),
            names: Vec::new(),
            in_operation: false,
            spread_depth: 0,
            visited_spreads: HashSet::new(),
            circular_fragments: HashSet::new(),
            spreads_in_definition: HashMap::new(),
            spreads_in_operations: Vec::new(),
            current_fragment: None,
            variables: IndexMap::default(),
            used_variables: HashSet::new(),
            checked_shapes: HashSet::new(),
            checked_parents: HashSet::new(),
            reported_conflicts: HashSet::new(),
            operation_count: 0,
            has_anonymous_operation: false,
            operation_names: HashSet::new(),
            fragment_names: HashSet::new(),
            implementers: None,
            possible_types: HashMap::new(),
            disjoint_types: HashMap::new(),
        };
        validator.find_circular_fragments();
        validator
    }

    /// Adds an error with the standard prefix and the current path, located at the spans in `at`.
    ///
    /// Returns `Err` once the limit of errors is reached, after adding the error that says so in place of this one.
    fn error(&mut self, error_type: E, at: impl IntoIterator<Item = Option<SourceSpan>>, message: &str) -> Checked {
        let spans: Vec<_> = at.into_iter().flatten().collect();
        // Finding the line of a span reads the text up to it.
        self.count_steps(spans.iter().map(|span| span.offset() / 4_096).sum())?;
        let prefix = if error_type == E::UniqueObjectFieldName { "Validation Error" } else { "Validation error" };
        let path = match self.names.is_empty() {
            true => String::new(),
            false => format!("@[{}]", self.names.iter().map(|name| name.as_str()).collect::<Vec<_>>().join("/")),
        };
        // The message for this one has no space before the colon upstream.
        let separator = if error_type == E::UnknownOperation { ": " } else { " : " };
        let locations = spans.into_iter().filter_map(|span| SourceLocation::from_span(span, &self.document.sources));
        let error = ValidationError {
            error_type,
            message: format!("{prefix} ({error_type}{path}){separator}{message}"),
            locations: locations.collect(),
            query_path: self.names.iter().map(ToString::to_string).collect(),
        };
        self.error_bytes += error.message.len() + LOCATION_BYTES * error.locations.len();
        // One error is always given, so that the client can see what is wrong.
        let is_too_much = self.error_bytes > MAX_ERROR_BYTES && !self.errors.is_empty();
        if self.errors.len() >= MAX_VALIDATION_ERRORS - 1 || is_too_much {
            let message =
                format!("The maximum number of validation errors has been reached. ({MAX_VALIDATION_ERRORS})");
            self.errors.push(ValidationError::new(E::MaxValidationErrorsReached, message));
            return Err(Stopped);
        }
        self.errors.push(error);
        Ok(())
    }

    /// Counts work. Returns `Err` once there was too much of it, with that as the only error.
    fn count_steps(&mut self, steps: usize) -> Checked {
        self.steps = self.steps.saturating_add(steps);
        if self.steps <= MAX_VALIDATION_STEPS {
            return Ok(());
        }
        let message =
            "The query is too complex to be checked. Use fewer operations in one document, or fewer fragments \
                       that select the same fields.";
        self.errors = vec![ValidationError::new(E::MaxValidationStepsExceeded, message)];
        Err(Stopped)
    }

    /// Whether the rules that do not depend on the operation apply here.
    fn is_first_visit(&self) -> bool {
        self.spread_depth == 0
    }
    fn output_type(&self) -> Option<&Type> {
        self.output_types.last()?.as_ref()
    }
    fn parent_type(&self) -> Option<&Name> {
        self.parent_types.last()?.as_ref()
    }
    fn input_type(&self) -> Option<&Type> {
        self.input_types.last()?.as_ref()
    }
    fn field_definition(&self) -> Option<&'a FieldDefinition> {
        *self.field_definitions.last()?
    }

    // The traversal.

    /// Reports definitions that are not executable, checks every operation and fragment definition in
    /// document order, and finally reports unused fragments.
    fn check_document(&mut self) -> Checked {
        let document = self.document;
        for definition in &document.definitions {
            let message = match definition {
                Definition::OperationDefinition(_) | Definition::FragmentDefinition(_) => continue,
                Definition::SchemaDefinition(_) | Definition::SchemaExtension(_) => {
                    "Schema definition is not executable".to_owned()
                }
                Definition::DirectiveDefinition(directive) => {
                    format!("Directive '{}' definition is not executable", directive.name)
                }
                other => {
                    let name = other.name().map(Name::as_str).unwrap_or_default();
                    format!("Type '{name}' definition is not executable")
                }
            };
            self.error(E::NonExecutableDefinition, [definition.location()], &message)?;
        }
        for definition in &document.definitions {
            match definition {
                Definition::OperationDefinition(operation) => self.check_operation(operation)?,
                Definition::FragmentDefinition(fragment) => self.check_fragment_definition(fragment)?,
                _ => {}
            }
        }
        self.check_unused_fragments()
    }

    /// Checks one operation: field conflicts, names, variables, directives and then its selections. Fragments
    /// are entered where they are spread, so that variable usage is checked per operation.
    fn check_operation(&mut self, operation: &'a Node<OperationDefinition>) -> Checked {
        let root = self.schema.root_operation(operation.operation_type).cloned().map(Type::Named);
        self.output_types.push(root.clone());
        self.in_operation = true;

        self.check_overlapping_fields(&operation.selection_set, root.as_ref())?;
        self.check_operation_name(operation)?;
        let mut names = HashSet::new();
        for variable in &operation.variables {
            if !names.insert(&variable.name) {
                let message = format!("There can be only one variable named '{}'", variable.name);
                self.error(E::DuplicateVariableName, [variable.location()], &message)?;
            }
        }
        if operation.operation_type == OperationType::Subscription {
            self.check_single_root_field(operation)?;
        }
        self.check_unique_directives("OperationDefinition", &operation.directives)?;
        if operation.operation_type != OperationType::Query && root.is_none() {
            let name = match operation.operation_type {
                OperationType::Mutation => "Mutation",
                _ => "Subscription",
            };
            let message = format!("The '{name}' operation is not supported by the schema");
            self.error(E::UnknownOperation, [operation.location()], &message)?;
        }
        self.variables.clear();
        self.used_variables.clear();

        for variable in &operation.variables {
            self.check_variable_definition(variable)?;
        }
        let location = match operation.operation_type {
            OperationType::Query => DirectiveLocation::Query,
            OperationType::Mutation => DirectiveLocation::Mutation,
            OperationType::Subscription => DirectiveLocation::Subscription,
        };
        self.check_directives(&operation.directives, location)?;
        self.check_selections(&operation.selection_set)?;

        self.output_types.pop();
        self.visited_spreads.clear();
        self.in_operation = false;
        for variable in &operation.variables {
            if !self.used_variables.contains(&variable.name) {
                let message = format!("Unused variable '{}'", variable.name);
                self.error(E::UnusedVariable, [variable.location()], &message)?;
            }
        }
        Ok(())
    }

    /// Checks a fragment definition. On the first visit all rules apply; when entered through a spread only
    /// the selections are walked again for the rules about variables.
    fn check_fragment_definition(&mut self, fragment: &'a Node<FragmentDefinition>) -> Checked {
        self.names.push(&fragment.name);
        let condition = &fragment.type_condition;
        let ty = self.schema.types.get(condition);
        self.output_types.push(ty.filter(|ty| !ty.is_input_object()).map(|_| Type::Named(condition.clone())));

        if self.is_first_visit() {
            if ty.is_some_and(|ty| !is_composite(ty)) {
                let message = "Fragment type condition is invalid, must be on Object/Interface/Union";
                self.error(E::FragmentTypeConditionInvalid, [fragment.location()], message)?;
            }
            if self.circular_fragments.contains(&fragment.name) {
                self.error(E::FragmentCycle, [fragment.location()], "Fragment cycles not allowed")?;
            }
            self.current_fragment = Some(&fragment.name);
            self.spreads_in_definition.insert(&fragment.name, Vec::new());
            if !self.fragment_names.insert(&fragment.name) {
                let message = format!("There can be only one fragment named '{}'", fragment.name);
                self.error(E::DuplicateFragmentName, [fragment.location()], &message)?;
            }
            self.check_unique_directives("FragmentDefinition", &fragment.directives)?;
            // Upstream's parser does not give this type a location.
            self.check_type_name(condition, None)?;
        }
        self.check_directives(&fragment.directives, DirectiveLocation::FragmentDefinition)?;
        self.check_selections(&fragment.selection_set)?;

        if self.is_first_visit() {
            self.current_fragment = None;
        }
        self.output_types.pop();
        self.names.pop();
        Ok(())
    }

    /// Checks each selection with the current output type as its parent type, if that type is composite.
    fn check_selections(&mut self, selections: &'a [Selection]) -> Checked {
        let parent = self.output_type().map(Type::inner_named_type).cloned();
        self.parent_types.push(parent.filter(|name| self.schema.types.get(name).is_some_and(is_composite)));
        self.count_steps(selections.len())?;
        for selection in selections {
            match selection {
                Selection::Field(field) => self.check_field(field)?,
                Selection::InlineFragment(fragment) => self.check_inline_fragment(fragment)?,
                Selection::FragmentSpread(spread) => self.check_fragment_spread(spread)?,
            }
        }
        self.parent_types.pop();
        Ok(())
    }

    fn check_field(&mut self, field: &'a Node<Field>) -> Checked {
        self.names.push(&field.name);
        let parent = self.parent_type().cloned();
        let schema = self.schema;
        let definition =
            parent.as_ref().and_then(|parent| schema.type_field(parent, &field.name).ok()).map(|field| &***field);
        self.field_definitions.push(definition);
        self.output_types.push(definition.map(|definition| definition.ty.clone()));

        if self.is_first_visit() {
            if let (Some(parent), None) = (&parent, definition) {
                let message = format!("Field '{}' in type '{parent}' is undefined", field.name);
                self.error(E::FieldUndefined, [field.location()], &message)?;
            }
            if let Some(definition) = definition {
                self.check_leaf(field, &definition.ty)?;
                self.check_required_field_arguments(field, definition)?;
            }
            self.check_unique_arguments(&field.arguments, field.location())?;
            self.check_unique_directives("Field", &field.directives)?;
        }
        for argument in &field.arguments {
            self.check_argument(argument, None)?;
        }
        self.check_directives(&field.directives, DirectiveLocation::Field)?;
        if !field.selection_set.is_empty() {
            self.check_selections(&field.selection_set)?;
        }

        self.names.pop();
        self.field_definitions.pop();
        self.output_types.pop();
        Ok(())
    }

    fn check_inline_fragment(&mut self, fragment: &'a Node<InlineFragment>) -> Checked {
        let condition = fragment.type_condition.as_ref();
        let ty = condition.and_then(|condition| self.schema.types.get(condition));
        let output_type = match condition {
            Some(condition) => ty.filter(|ty| !ty.is_input_object()).map(|_| condition.clone()),
            None => self.parent_type().cloned(),
        };
        self.output_types.push(output_type.clone().map(Type::Named));

        if self.is_first_visit() {
            if ty.is_some_and(|ty| !is_composite(ty)) {
                let message = "Inline fragment type condition is invalid, must be on Object/Interface/Union";
                self.error(E::InlineFragmentTypeConditionInvalid, [fragment.location()], message)?;
            }
            if let (Some(own), Some(parent)) = (output_type, self.parent_type().cloned()) {
                if self.never_overlap(&own, &parent) {
                    let message = format!(
                        "Fragment cannot be spread here as objects of type '{parent}' can never be of type '{own}'"
                    );
                    self.error(E::InvalidFragmentType, [fragment.location()], &message)?;
                }
            }
            self.check_unique_directives("InlineFragment", &fragment.directives)?;
            if let Some(condition) = condition {
                self.check_type_name(condition, condition.location())?;
            }
        }
        self.check_directives(&fragment.directives, DirectiveLocation::InlineFragment)?;
        self.check_selections(&fragment.selection_set)?;
        self.output_types.pop();
        Ok(())
    }

    fn check_fragment_spread(&mut self, spread: &'a Node<FragmentSpread>) -> Checked {
        let name = &spread.fragment_name;
        let fragment = self.fragments.get(name).copied();
        if self.is_first_visit() {
            match fragment {
                None => {
                    let message = format!("Undefined fragment '{name}'");
                    self.error(E::UndefinedFragment, [spread.location()], &message)?;
                }
                Some(fragment) => {
                    let condition = &fragment.type_condition;
                    let parent = self.parent_type().cloned();
                    if let Some(parent) = parent.filter(|parent| self.never_overlap(condition, parent)) {
                        let message = format!(
                            "Fragment '{name}' cannot be spread here as objects of type '{parent}' can never be of \
                             type '{condition}'"
                        );
                        self.error(E::InvalidFragmentType, [spread.location()], &message)?;
                    }
                }
            }
            match self.current_fragment.and_then(|fragment| self.spreads_in_definition.get_mut(fragment)) {
                Some(spreads) => spreads.push(name),
                None => self.spreads_in_operations.push(name),
            }
            self.check_unique_directives("FragmentSpread", &spread.directives)?;
        }
        if let Some(fragment) = fragment.filter(|_| self.in_operation) {
            if self.visited_spreads.insert(name) {
                self.spread_depth += 1;
                self.check_fragment_definition(fragment)?;
                self.spread_depth -= 1;
            }
        }
        self.check_directives(&spread.directives, DirectiveLocation::FragmentSpread)
    }

    fn check_directives(&mut self, directives: &'a DirectiveList, location: DirectiveLocation) -> Checked {
        directives.iter().try_for_each(|directive| self.check_directive(directive, location))
    }

    fn check_directive(&mut self, directive: &'a Node<Directive>, location: DirectiveLocation) -> Checked {
        self.count_steps(1)?;
        let schema = self.schema;
        let definition = schema.directive_definitions.get(&directive.name);
        if self.is_first_visit() {
            let name = &directive.name;
            match definition {
                None => {
                    let message = format!("Unknown directive '{name}'");
                    self.error(E::UnknownDirective, [directive.location()], &message)?;
                }
                Some(definition) => {
                    if !definition.locations.contains(&location) {
                        let message = format!("Directive '{name}' not allowed here");
                        self.error(E::MisplacedDirective, [directive.location()], &message)?;
                    }
                    for argument in definition.arguments.iter().filter(|argument| is_required(argument)) {
                        if find(&directive.arguments, &argument.name).is_none() {
                            let message = format!("Missing directive argument '{}'", argument.name);
                            self.error(E::MissingDirectiveArgument, [directive.location()], &message)?;
                        }
                    }
                }
            }
            self.check_unique_arguments(&directive.arguments, directive.location())?;
        }
        for argument in &directive.arguments {
            self.check_argument(argument, definition.map(|definition| &**definition))?;
        }
        Ok(())
    }

    /// An argument of a directive, or of the current field.
    fn check_argument(
        &mut self,
        argument: &'a Node<Argument>,
        directive: Option<&'a apollo_compiler::ast::DirectiveDefinition>,
    ) -> Checked {
        let field = self.field_definition();
        let definitions = match (directive, field) {
            (Some(directive), _) => Some(&directive.arguments),
            (None, field) => field.map(|field| &field.arguments),
        };
        let definition = definitions.and_then(|all| all.iter().find(|definition| definition.name == argument.name));
        if self.is_first_visit() {
            if let Some(definition) = definition {
                let mut failure = LiteralFailure::default();
                if !is_valid_literal(self.schema, &argument.value, &definition.ty, &mut failure) {
                    let message = failure.message(argument);
                    self.error(E::WrongType, [argument.location()], &message)?;
                }
            } else if directive.is_some() {
                let message = format!("Unknown directive argument '{}'", argument.name);
                self.error(E::UnknownDirective, [argument.location()], &message)?;
            } else if field.is_some() {
                let message = format!("Unknown field argument '{}'", argument.name);
                self.error(E::UnknownArgument, [argument.location()], &message)?;
            }
        }
        self.input_types.push(definition.map(|definition| (*definition.ty).clone()));
        self.has_default.push(definition.is_some_and(|definition| definition.default_value.is_some()));
        self.check_value(&argument.value)?;
        self.input_types.pop();
        self.has_default.pop();
        Ok(())
    }

    fn check_value(&mut self, value: &'a Node<Value>) -> Checked {
        self.count_steps(1)?;
        match &**value {
            Value::Variable(name) if self.in_operation => self.check_variable(name, value.location()),
            Value::List(items) => {
                let item_type = self.input_type().filter(|ty| ty.is_list()).map(|ty| ty.item_type().clone());
                self.input_types.push(item_type);
                self.has_default.push(false);
                items.iter().try_for_each(|item| self.check_value(item))?;
                self.input_types.pop();
                self.has_default.pop();
                Ok(())
            }
            Value::Object(fields) => {
                if self.is_first_visit() {
                    let mut names = HashSet::new();
                    for (name, _) in fields {
                        if !names.insert(name) {
                            let message = format!("There can be only one field named '{name}'");
                            self.error(E::UniqueObjectFieldName, [value.location()], &message)?;
                        }
                    }
                }
                let schema = self.schema;
                let object = self.input_type().and_then(|ty| schema.get_input_object(ty.inner_named_type()));
                for (name, value) in fields {
                    let definition = object.and_then(|object| object.fields.get(name));
                    self.input_types.push(definition.map(|definition| (*definition.ty).clone()));
                    self.has_default.push(definition.is_some_and(|definition| definition.default_value.is_some()));
                    self.check_value(value)?;
                    self.input_types.pop();
                    self.has_default.pop();
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    // Rules about variables.

    fn check_variable_definition(&mut self, variable: &'a Node<VariableDefinition>) -> Checked {
        let type_name = variable.ty.inner_named_type();
        let ty = self.schema.types.get(type_name);
        let is_input = ty.is_some_and(ExtendedType::is_input_type);
        // Upstream counts every list and non-null type as an input type here.
        let has_input_type = is_input || ty.is_some() && !matches!(*variable.ty, Type::Named(_));
        self.input_types.push(has_input_type.then(|| (*variable.ty).clone()));
        if let Some(default) = variable.default_value.as_ref().filter(|_| has_input_type) {
            if !is_valid_literal(self.schema, default, &variable.ty, &mut LiteralFailure::default()) {
                let message = format!("Bad default value '{}' for type '{}'", literal_text(default), variable.ty);
                self.error(E::BadValueForDefaultArg, [variable.location()], &message)?;
            }
        }
        if ty.is_some() && !is_input {
            let message = format!("Input variable '{}' type '{type_name}' is not an input type", variable.name);
            self.error(E::NonInputTypeOnVariable, [variable.location()], &message)?;
        }
        self.variables.insert(&variable.name, variable);

        self.check_type_name(type_name, type_name.location())?;
        if let Some(default) = &variable.default_value {
            self.check_value(default)?;
        }
        self.check_directives(&variable.directives, DirectiveLocation::VariableDefinition)?;
        self.input_types.pop();
        Ok(())
    }

    fn check_variable(&mut self, name: &'a Name, location: Option<SourceSpan>) -> Checked {
        self.used_variables.insert(name);
        let Some(variable) = self.variables.get(name).copied() else {
            return self.error(E::UndefinedVariable, [location], &format!("Undefined variable '{name}'"));
        };
        let is_known = self.schema.types.contains_key(variable.ty.inner_named_type());
        let Some(expected) = self.input_type().filter(|_| is_known) else { return Ok(()) };
        let has_default = self.has_default.last() == Some(&true);
        let default = variable.default_value.as_deref().filter(|default| !default.is_null());
        let is_allowed = if expected.is_non_null() && !variable.ty.is_non_null() {
            (default.is_some() || has_default) && is_assignable(&variable.ty, &expected.clone().nullable())
        } else {
            is_assignable(&variable.ty, expected)
        };
        if is_allowed {
            return Ok(());
        }
        let effective = match default {
            Some(_) => (*variable.ty).clone().non_null(),
            None => (*variable.ty).clone(),
        };
        let message = format!("Variable '{name}' of type '{effective}' used in position expecting type '{expected}'");
        self.error(E::VariableTypeMismatch, [location], &message)
    }

    // Rules about single nodes.

    fn check_operation_name(&mut self, operation: &'a Node<OperationDefinition>) -> Checked {
        let is_first = self.operation_count == 0;
        self.operation_count += 1;
        let Some(name) = &operation.name else {
            self.has_anonymous_operation = true;
            if !is_first {
                let message = "Anonymous operation with other operations";
                self.error(E::LoneAnonymousOperationViolation, [operation.location()], message)?;
            }
            return Ok(());
        };
        if self.has_anonymous_operation {
            let message = format!("Operation '{name}' is following anonymous operation");
            self.error(E::LoneAnonymousOperationViolation, [operation.location()], &message)?;
        }
        if !self.operation_names.insert(name) {
            let message = format!("There can be only one operation named '{name}'");
            self.error(E::DuplicateOperationName, [operation.location()], &message)?;
        }
        Ok(())
    }

    fn check_type_name(&mut self, name: &Name, location: Option<SourceSpan>) -> Checked {
        match self.schema.types.contains_key(name) {
            true => Ok(()),
            false => self.error(E::UnknownType, [location], &format!("Unknown type '{name}'")),
        }
    }

    fn check_leaf(&mut self, field: &Node<Field>, ty: &Type) -> Checked {
        let is_leaf = matches!(
            self.schema.types.get(ty.inner_named_type()),
            Some(ExtendedType::Scalar(_) | ExtendedType::Enum(_))
        );
        let name = &field.name;
        match (is_leaf, field.selection_set.is_empty()) {
            (true, false) => {
                let message = format!("Subselection not allowed on leaf type '{ty}' of field '{name}'");
                self.error(E::SubselectionNotAllowed, [field.location()], &message)
            }
            (false, true) => {
                let message = format!("Subselection required for type '{ty}' of field '{name}'");
                self.error(E::SubselectionRequired, [field.location()], &message)
            }
            _ => Ok(()),
        }
    }

    fn check_required_field_arguments(&mut self, field: &Node<Field>, definition: &FieldDefinition) -> Checked {
        for argument in definition.arguments.iter().filter(|argument| is_required(argument)) {
            let name = &argument.name;
            match find(&field.arguments, name) {
                None => {
                    let message = format!("Missing field argument '{name}'");
                    self.error(E::MissingFieldArgument, [field.location()], &message)?;
                }
                Some(given) if given.value.is_null() => {
                    let message = format!("Null value for non-null field argument '{name}'");
                    self.error(E::NullValueForNonNullArgument, [field.location()], &message)?;
                }
                Some(_) => {}
            }
        }
        Ok(())
    }

    fn check_unique_arguments(&mut self, arguments: &[Node<Argument>], location: Option<SourceSpan>) -> Checked {
        let mut names = HashSet::new();
        for argument in arguments {
            if !names.insert(&argument.name) {
                let message = format!("There can be only one argument named '{}'", argument.name);
                self.error(E::DuplicateArgumentNames, [location], &message)?;
            }
        }
        Ok(())
    }

    fn check_unique_directives(&mut self, node: &str, directives: &DirectiveList) -> Checked {
        let mut names = HashSet::new();
        for directive in directives.iter() {
            let name = &directive.name;
            let definition = self.schema.directive_definitions.get(name);
            if !names.insert(name) && definition.is_some_and(|definition| !definition.repeatable) {
                let message = format!(
                    "Non repeatable directives must be uniquely named within a location. The directive '{name}' used \
                     on a '{node}' is not unique"
                );
                self.error(E::DuplicateDirectiveName, [directive.location()], &message)?;
            }
        }
        Ok(())
    }

    fn check_single_root_field(&mut self, operation: &'a Node<OperationDefinition>) -> Checked {
        let root = self.schema.root_operation(OperationType::Subscription).cloned();
        let mut fields: IndexMap<&Name, &'a Node<Field>> = IndexMap::default();
        let mut visited = HashSet::new();
        self.collect_root_fields(&operation.selection_set, root.as_ref(), &mut fields, &mut visited);
        let name = operation.name.as_ref().map(Name::as_str).unwrap_or_default();
        if fields.len() > 1 {
            let message = format!("Subscription operation '{name}' must have exactly one root field");
            return self.error(E::SubscriptionMultipleRootFields, [operation.location()], &message);
        }
        match fields.values().next().copied() {
            Some(field) if field.name.starts_with("__") => {
                let message = format!(
                    "Subscription operation '{name}' root field '{}' cannot be an introspection field",
                    field.name
                );
                self.error(E::SubscriptionIntrospectionRootField, [field.location()], &message)
            }
            _ => Ok(()),
        }
    }
    fn collect_root_fields(
        &self,
        selections: &'a [Selection],
        root: Option<&Name>,
        fields: &mut IndexMap<&'a Name, &'a Node<Field>>,
        visited: &mut HashSet<&'a Name>,
    ) {
        let applies = |condition: &Name| {
            root == Some(condition) || root.is_some_and(|root| self.schema.is_subtype(condition, root))
        };
        for selection in selections.iter().filter(|selection| !is_excluded(directives_of(selection))) {
            match selection {
                Selection::Field(field) => {
                    fields.entry(field.response_name()).or_insert(field);
                }
                Selection::InlineFragment(fragment) => {
                    if fragment.type_condition.as_ref().is_none_or(applies) {
                        self.collect_root_fields(&fragment.selection_set, root, fields, visited);
                    }
                }
                Selection::FragmentSpread(spread) => {
                    let fragment = self.fragments.get(&spread.fragment_name);
                    if let Some(fragment) = fragment.filter(|_| visited.insert(&spread.fragment_name)) {
                        if applies(&fragment.type_condition) {
                            self.collect_root_fields(&fragment.selection_set, root, fields, visited);
                        }
                    }
                }
            }
        }
    }

    // Rules about fragments.

    /// Fills `circular_fragments` with the fragments that are part of a spread cycle. Runs once, up front.
    fn find_circular_fragments(&mut self) {
        fn spreads<'a>(selections: &'a [Selection], names: &mut IndexSet<&'a Name>) {
            for selection in selections {
                match selection {
                    Selection::Field(field) => spreads(&field.selection_set, names),
                    Selection::InlineFragment(fragment) => spreads(&fragment.selection_set, names),
                    Selection::FragmentSpread(spread) => {
                        names.insert(&spread.fragment_name);
                    }
                }
            }
        }
        let children: IndexMap<&Name, IndexSet<&Name>> = self
            .fragments
            .iter()
            .map(|(name, fragment)| {
                let mut names = IndexSet::default();
                spreads(&fragment.selection_set, &mut names);
                (*name, names)
            })
            .collect();
        let mut visited = HashSet::new();
        for first in children.keys() {
            if !visited.insert(*first) {
                continue;
            }
            let mut visiting = HashSet::from([*first]);
            let mut stack = vec![(*first, children[first].iter())];
            while let Some((current, remaining)) = stack.last_mut() {
                let Some(child) = remaining.next() else {
                    visiting.remove(*current);
                    stack.pop();
                    continue;
                };
                let Some(grandchildren) = children.get(*child) else { continue };
                if visiting.contains(*child) {
                    self.circular_fragments.extend([*child, *current]);
                } else if visited.insert(*child) {
                    visiting.insert(*child);
                    stack.push((*child, grandchildren.iter()));
                }
            }
        }
    }

    /// Reports the fragments that no operation reaches through spreads.
    fn check_unused_fragments(&mut self) -> Checked {
        let mut used: HashSet<&Name> = HashSet::new();
        let mut pending = std::mem::take(&mut self.spreads_in_operations);
        while let Some(name) = pending.pop() {
            if used.insert(name) {
                pending.extend(self.spreads_in_definition.get(name).into_iter().flatten());
            }
        }
        let document = self.document;
        for fragment in document.definitions.iter().filter_map(Definition::as_fragment_definition) {
            if !used.contains(&fragment.name) {
                let message = format!("Unused fragment '{}'", fragment.name);
                self.error(E::UnusedFragment, [fragment.location()], &message)?;
            }
        }
        Ok(())
    }

    /// Whether both are composite types that no object can have at once.
    fn never_overlap(&mut self, a: &Name, b: &Name) -> bool {
        if a == b {
            return false;
        }
        let types = (a.clone(), b.clone());
        if let Some(known) = self.disjoint_types.get(&types) {
            return *known;
        }
        let is_disjoint = match (self.possible_types(a), self.possible_types(b)) {
            (Some(a), Some(b)) => a.is_disjoint(&b),
            _ => false,
        };
        self.disjoint_types.insert(types, is_disjoint);
        is_disjoint
    }
    /// The object types that a value of the composite type `name` can have. `None` for other types.
    fn possible_types(&mut self, name: &Name) -> Option<Rc<HashSet<Name>>> {
        if let Some(known) = self.possible_types.get(name) {
            return known.clone();
        }
        let types = self.find_possible_types(name).map(Rc::new);
        self.possible_types.insert(name.clone(), types.clone());
        types
    }
    fn find_possible_types(&mut self, name: &Name) -> Option<HashSet<Name>> {
        let schema = self.schema;
        match schema.types.get(name)? {
            ExtendedType::Object(_) => Some(HashSet::from([name.clone()])),
            ExtendedType::Union(union) => Some(union.members.iter().map(|member| member.name.clone()).collect()),
            ExtendedType::Interface(_) => {
                let implementers = self.implementers.get_or_insert_with(|| {
                    let mut all: HashMap<Name, Vec<Name>> = HashMap::new();
                    for object in schema.types.values().filter_map(ExtendedType::as_object) {
                        for interface in &object.implements_interfaces {
                            all.entry(interface.name.clone()).or_default().push(object.name.clone());
                        }
                    }
                    all
                });
                Some(implementers.get(name).into_iter().flatten().cloned().collect())
            }
            _ => None,
        }
    }

    // The rule that fields with the same key must fit together.

    /// Reports each set of fields that share a response key but differ in type shape, or that have the same
    /// parent type but differ in name or arguments. A set is reported once per document.
    fn check_overlapping_fields(&mut self, selections: &'a [Selection], ty: Option<&Type>) -> Checked {
        let mut fields = FieldMap::default();
        self.collect_fields(&mut fields, selections, ty, &mut HashSet::new())?;
        let mut conflicts = Vec::new();
        self.find_shape_conflicts(fields.clone(), &[], &mut conflicts)?;
        self.find_parent_conflicts(fields, &[], &mut conflicts)?;
        for Conflict { fields, path, what } in conflicts {
            let path: Vec<&str> = path.iter().map(|name| name.as_str()).collect();
            let locations = fields.iter().map(|field| field.location());
            self.error(E::FieldsConflict, locations, &format!("'{}' : {what}", path.join("/")))?;
        }
        Ok(())
    }
    /// Remembers a conflict that was not reported before. Only as many as there can be errors, because a query of a
    /// megabyte can have thousands, each with a path that is as long as the query.
    fn add_conflict(&mut self, conflicts: &mut Vec<Conflict<'a>>, conflict: Conflict<'a>) {
        let mut key: Vec<usize> = conflict.fields.iter().map(|field| address(field)).collect();
        key.sort_unstable();
        if conflicts.len() < MAX_VALIDATION_ERRORS && self.reported_conflicts.insert(key) {
            conflicts.push(conflict);
        }
    }

    /// Adds the fields of `selections` to `fields` by response key, looking through inline fragments and
    /// fragment spreads. `visited` keeps a fragment from being entered twice.
    fn collect_fields(
        &mut self,
        fields: &mut FieldMap<'a>,
        selections: &'a [Selection],
        parent: Option<&Type>,
        visited: &mut HashSet<&'a Name>,
    ) -> Checked {
        self.count_steps(selections.len())?;
        let schema = self.schema;
        let type_of = |name: &Name| schema.types.contains_key(name).then(|| Type::Named(name.clone()));
        for selection in selections {
            match selection {
                Selection::Field(field) => {
                    let parent_type = parent.map(Type::inner_named_type).cloned();
                    let explicit = parent_type.as_ref().and_then(|parent| match schema.types.get(parent)? {
                        ExtendedType::Object(object) => object.fields.get(&field.name),
                        ExtendedType::Interface(interface) => interface.fields.get(&field.name),
                        _ => None,
                    });
                    let entry = FieldAndType { field, ty: explicit.map(|field| field.ty.clone()), parent_type };
                    let of_key = fields.entry(field.response_name()).or_default();
                    of_key.entry(address(field)).or_insert(entry);
                }
                Selection::InlineFragment(fragment) => {
                    let own = fragment.type_condition.as_ref().map(type_of);
                    let ty = own.as_ref().map_or(parent, Option::as_ref);
                    self.collect_fields(fields, &fragment.selection_set, ty, visited)?;
                }
                Selection::FragmentSpread(spread) => {
                    let fragment = self.fragments.get(&spread.fragment_name).copied();
                    if let Some(fragment) = fragment.filter(|_| visited.insert(&spread.fragment_name)) {
                        let ty = type_of(&fragment.type_condition);
                        self.collect_fields(fields, &fragment.selection_set, ty.as_ref(), visited)?;
                    }
                }
            }
        }
        Ok(())
    }
    /// The merged selections below all fields that share one response key.
    fn merge_subselections(&mut self, same_key: &FieldsOfKey<'a>) -> Checked<FieldMap<'a>> {
        let mut fields = FieldMap::default();
        for FieldAndType { field, ty, .. } in same_key.values() {
            self.collect_fields(&mut fields, &field.selection_set, ty.as_ref(), &mut HashSet::new())?;
        }
        Ok(fields)
    }

    /// Looks for conflicts in `fields` and in everything below them. `path` leads to them.
    fn find_shape_conflicts(
        &mut self,
        fields: FieldMap<'a>,
        path: &[&'a Name],
        conflicts: &mut Vec<Conflict<'a>>,
    ) -> Checked {
        if is_in_circle(path) {
            return Ok(());
        }
        for (key, same_key) in fields {
            self.count_steps(same_key.len())?;
            if !self.checked_shapes.insert(addresses(&same_key)) {
                continue;
            }
            let path = [path, &[key]].concat();
            match self.different_shapes(&same_key) {
                Some((what, fields)) => {
                    self.add_conflict(conflicts, Conflict { fields, path, what });
                }
                None => {
                    let below = self.merge_subselections(&same_key)?;
                    self.find_shape_conflicts(below, &path, conflicts)?;
                }
            }
        }
        Ok(())
    }
    /// What differs, and the fields up to the first one that differs.
    fn different_shapes(&self, fields: &FieldsOfKey<'a>) -> Option<(String, Vec<&'a Node<Field>>)> {
        let mut seen = Vec::new();
        let mut first_type: Option<&Type> = None;
        for field in fields.values() {
            seen.push(field.field);
            // Upstream takes the next type if the first one is unknown.
            let Some(first) = first_type else {
                first_type = field.ty.as_ref();
                continue;
            };
            let Some(other) = &field.ty else { continue };
            let (mut a, mut b) = (first, other);
            let (a, b) = loop {
                if a.is_non_null() != b.is_non_null() {
                    return Some(("fields have different nullability shapes".into(), seen));
                }
                if a.is_list() != b.is_list() {
                    return Some(("fields have different list shapes".into(), seen));
                }
                match (a, b) {
                    (Type::List(x) | Type::NonNullList(x), Type::List(y) | Type::NonNullList(y)) => (a, b) = (x, y),
                    _ => break (a.inner_named_type(), b.inner_named_type()),
                }
            };
            let is_leaf = |name: &Name| {
                matches!(self.schema.types.get(name), Some(ExtendedType::Scalar(_) | ExtendedType::Enum(_)))
            };
            if a != b && (is_leaf(a) || is_leaf(b)) {
                return Some((format!("returns different types '{a}' and '{b}'"), seen));
            }
        }
        None
    }

    fn find_parent_conflicts(
        &mut self,
        fields: FieldMap<'a>,
        path: &[&'a Name],
        conflicts: &mut Vec<Conflict<'a>>,
    ) -> Checked {
        if is_in_circle(path) {
            return Ok(());
        }
        for (key, same_key) in fields {
            let path = [path, &[key]].concat();
            let (groups, of_abstract) = self.group_by_common_parents(same_key);
            for mut group in groups {
                // One at a time, since the fields on an interface are in the group of each type.
                self.count_steps(of_abstract.len())?;
                group.extend(of_abstract.iter().map(|(address, field)| (*address, field.clone())));
                self.count_steps(group.values().map(|field| steps_to_compare(field.field)).sum())?;
                if !self.checked_parents.insert(addresses(&group)) {
                    continue;
                }
                match different_names_or_arguments(&group) {
                    Some((what, fields)) => {
                        self.add_conflict(conflicts, Conflict { fields, path: path.clone(), what });
                    }
                    None => {
                        let below = self.merge_subselections(&group)?;
                        self.find_parent_conflicts(below, &path, conflicts)?;
                    }
                }
            }
        }
        Ok(())
    }
    /// The fields of each object type, and those of interfaces and unions, which belong to every one of these groups.
    /// Fields of different object types never meet in a response, so these need not be the same.
    fn group_by_common_parents(&self, fields: FieldsOfKey<'a>) -> (Vec<FieldsOfKey<'a>>, FieldsOfKey<'a>) {
        let mut of_abstract = FieldsOfKey::default();
        let mut of_objects: IndexMap<Name, FieldsOfKey<'a>> = IndexMap::default();
        for (address, field) in &fields {
            let parent = field.parent_type.as_ref().and_then(|parent| self.schema.types.get(parent));
            match parent {
                Some(ExtendedType::Interface(_) | ExtendedType::Union(_)) => {
                    of_abstract.insert(*address, field.clone());
                }
                Some(ExtendedType::Object(object)) => {
                    of_objects.entry(object.name.clone()).or_default().insert(*address, field.clone());
                }
                _ => {}
            }
        }
        if of_objects.is_empty() {
            return (vec![if of_abstract.is_empty() { fields } else { of_abstract }], FieldsOfKey::default());
        }
        (of_objects.into_values().collect(), of_abstract)
    }
}

/// Whether a path is longer than any document allows, so that it goes around in fragments that spread each other. Several
/// circles of different lengths have so many combinations of fields that following them would overflow the stack. The
/// document is refused because of the circles anyway.
fn is_in_circle(path: &[&Name]) -> bool {
    path.len() > MAX_SELECTION_DEPTH
}
fn address(field: &Node<Field>) -> usize {
    std::ptr::from_ref::<Field>(field).addr()
}
/// Identifies a set of fields.
fn addresses(fields: &FieldsOfKey<'_>) -> Vec<usize> {
    let mut addresses: Vec<usize> = fields.keys().copied().collect();
    addresses.sort_unstable();
    addresses
}

/// The work of comparing the arguments of a field with those of another one.
fn steps_to_compare(field: &Field) -> usize {
    fn values(value: &Value) -> usize {
        1 + match value {
            Value::List(items) => items.iter().map(|item| values(item)).sum(),
            Value::Object(fields) => fields.iter().map(|(_, value)| values(value)).sum(),
            _ => 0,
        }
    }
    // Each argument is searched by its name, and comparing two names is much less work than a step.
    let to_find = field.arguments.len().saturating_mul(field.arguments.len()) / 32;
    1 + to_find + field.arguments.iter().map(|argument| values(&argument.value)).sum::<usize>()
}

/// What differs, and the fields up to the first one that differs.
fn different_names_or_arguments<'a>(fields: &FieldsOfKey<'a>) -> Option<(String, Vec<&'a Node<Field>>)> {
    let mut seen: Vec<&'a Node<Field>> = Vec::new();
    for FieldAndType { field, .. } in fields.values() {
        seen.push(field);
        let first = seen[0];
        // Not compared with itself, since it can have an argument twice.
        if seen.len() == 1 {
            continue;
        }
        if field.name != first.name {
            return Some((format!("'{}' and '{}' are different fields", first.name, field.name), seen));
        }
        let is_same = |argument: &Node<Argument>| {
            find(&first.arguments, &argument.name).is_some_and(|other| same_value(&argument.value, &other.value))
        };
        if field.arguments.len() != first.arguments.len() || !field.arguments.iter().all(is_same) {
            return Some(("fields have different arguments".into(), seen));
        }
    }
    None
}

/// The order of the fields of an object matters, as it does upstream.
fn same_value(a: &Value, b: &Value) -> bool {
    a == b
}

fn find<'a>(arguments: &'a [Node<Argument>], name: &str) -> Option<&'a Node<Argument>> {
    arguments.iter().find(|argument| argument.name == name)
}

fn is_required(argument: &InputValueDefinition) -> bool {
    argument.ty.is_non_null() && argument.default_value.is_none()
}

fn is_composite(ty: &ExtendedType) -> bool {
    matches!(ty, ExtendedType::Object(_) | ExtendedType::Interface(_) | ExtendedType::Union(_))
}

fn directives_of(selection: &Selection) -> &DirectiveList {
    match selection {
        Selection::Field(field) => &field.directives,
        Selection::InlineFragment(fragment) => &fragment.directives,
        Selection::FragmentSpread(spread) => &spread.directives,
    }
}

/// Whether `@skip` or `@include` excludes a selection whatever the variables are.
fn is_excluded(directives: &DirectiveList) -> bool {
    let condition = |name: &str| {
        let value = directives.get(name)?.specified_argument_by_name("if")?;
        value.to_bool()
    };
    condition("skip") == Some(true) || condition("include") == Some(false)
}

/// Whether a variable of one type can be used where the other one is expected.
fn is_assignable(actual: &Type, expected: &Type) -> bool {
    if expected.is_non_null() && !actual.is_non_null() {
        return false;
    }
    match (actual, expected) {
        (Type::List(a) | Type::NonNullList(a), Type::List(b) | Type::NonNullList(b)) => is_assignable(a, b),
        (Type::Named(a) | Type::NonNullNamed(a), Type::Named(b) | Type::NonNullNamed(b)) => a == b,
        _ => false,
    }
}

/// Why a literal does not fit a type. graphql-java: `ArgumentValidationUtil`.
#[derive(Default)]
struct LiteralFailure {
    /// The field names and indexes that lead to the value, from the inside out.
    path: Vec<String>,
    /// The value that is wrong, if it is not the whole argument.
    value: Option<String>,
    reason: String,
    is_one_of: bool,
}
impl LiteralFailure {
    fn message(&self, argument: &Argument) -> String {
        if self.is_one_of {
            return self.reason.clone();
        }
        let path: String = self.path.iter().rev().map(String::as_str).collect();
        let value = self.value.clone().unwrap_or_else(|| literal_text(&argument.value));
        format!("argument '{}{path}' with value '{value}' {}", argument.name, self.reason)
    }
}

fn is_valid_literal(schema: &GraphQLSchema, value: &Value, ty: &Type, failure: &mut LiteralFailure) -> bool {
    if value.is_null() {
        if ty.is_non_null() {
            failure.value = Some(literal_text(value));
            failure.reason = "must not be null".into();
        }
        return !ty.is_non_null();
    }
    if matches!(value, Value::Variable(_)) {
        return true;
    }
    if let Type::List(item_type) | Type::NonNullList(item_type) = ty {
        let Value::List(items) = value else { return is_valid_literal(schema, value, item_type, failure) };
        for (index, item) in items.iter().enumerate() {
            if !is_valid_literal(schema, item, item_type, failure) {
                failure.path.push(format!("[{index}]"));
                return false;
            }
        }
        return true;
    }
    let name = ty.inner_named_type();
    let coerced: Result<_, Throwable> = match schema.types.get(name) {
        Some(ExtendedType::Scalar(_)) => scalar_type(name).parse_literal(value, &Map::new()),
        Some(ExtendedType::Enum(definition)) => parse_enum_literal(definition, value),
        Some(ExtendedType::InputObject(object)) => return is_valid_object(schema, value, object, failure),
        _ => return false,
    };
    if let Err(invalid) = &coerced {
        failure.value = Some(literal_text(value));
        failure.reason = format!("is not a valid '{name}' - {}", &**invalid);
    }
    coerced.is_ok()
}

fn is_valid_object(
    schema: &GraphQLSchema,
    value: &Value,
    object: &InputObjectType,
    failure: &mut LiteralFailure,
) -> bool {
    let Value::Object(fields) = value else {
        failure.reason = "must be an object type".into();
        return false;
    };
    let given: HashSet<&Name> = fields.iter().map(|(name, _)| name).collect();
    let required = object.fields.values().filter(|field| is_required(field));
    let missing: Vec<&str> =
        required.filter(|field| !given.contains(&field.name)).map(|field| field.name.as_str()).collect();
    if !missing.is_empty() {
        failure.reason = format!("is missing required fields '[{}]'", missing.join(", "));
        return false;
    }
    for (name, value) in fields {
        let Some(definition) = object.fields.get(name) else {
            failure.reason = format!("contains a field not in '{}': '{name}'", object.name);
            return false;
        };
        if !is_valid_literal(schema, value, &definition.ty, failure) {
            failure.path.push(format!(".{name}"));
            return false;
        }
    }
    if object.directives.has("oneOf") && given.len() != 1 {
        failure.is_one_of = true;
        failure.reason = format!("Exactly one key must be specified for OneOf type '{}'.", object.name);
        return false;
    }
    if let Some((name, _)) = fields.iter().find(|(_, value)| object.directives.has("oneOf") && value.is_null()) {
        failure.is_one_of = true;
        failure.reason = format!("OneOf type field '{}.{name}' must be non-null.", object.name);
        return false;
    }
    true
}
