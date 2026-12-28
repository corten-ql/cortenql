//! The rules for `@defer` that are checked after the normal validation of a document.
//! Upstream: `IncrementalDirectiveValidation`.
//!
//! There are three rules: labels are static and unique, `@defer` is not at the root of a mutation or
//! subscription (nor in a mutation namespace), and inside a subscription it must be possible to turn it off.
//! At most `MAX_VALIDATION_ERRORS` errors are collected.
use std::collections::{HashMap, HashSet};

use apollo_compiler::ast::{
    Definition, Directive, DirectiveList, Document, FragmentDefinition, FragmentSpread, OperationDefinition,
    OperationType, Selection, Value,
};
use apollo_compiler::{Name, Node};
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::source_location::SourceLocation;
use cortenql_graphql::validation::{ValidationError, ValidationErrorType, MAX_VALIDATION_ERRORS};

use crate::api::engine_schema::EngineSchema;
use crate::runtime::select::directives_of;

/// The name of the directive.
const DEFER: &str = "defer";
/// The error for a `@defer` in a subscription that cannot be turned off.
pub(crate) const SUBSCRIPTION_DEFER_MESSAGE: &str =
    "The @defer directive is not supported on subscription operations. Disable it with if: false.";

/// The errors in the use of `@defer`, in the order of the rules: labels, root fields, subscriptions.
///
/// They depend only on the document and the schema, so they can be cached with the document.
pub fn validate_incremental_directives(document: &Document, schema: &EngineSchema) -> Vec<ValidationError> {
    let mut labels = Labels { document, first_by_label: HashMap::new(), errors: Vec::new(), path: Vec::new() };
    labels.visit(AstNode::Document(document));
    let mut errors = labels.errors;
    let fragments = document.definitions.iter().filter_map(Definition::as_fragment_definition);
    let fragments = fragments.map(|fragment| (&fragment.name, &**fragment)).collect();
    validate_root_fields(document, schema, &fragments, &mut errors);
    validate_subscriptions(document, &fragments, &mut errors);
    errors
}

/// The fragment definitions of a document by name.
type Fragments<'a> = HashMap<&'a Name, &'a FragmentDefinition>;

/// Whether the limit of errors is reached, so that validation can stop.
fn is_full(errors: &[ValidationError]) -> bool {
    errors.len() >= MAX_VALIDATION_ERRORS
}

/// A validation error at the given locations (unknown ones are left out) and query path.
fn error(
    error_type: ValidationErrorType,
    message: impl Into<String>,
    at: impl IntoIterator<Item = Option<SourceLocation>>,
    path: &[&Name],
) -> ValidationError {
    ValidationError {
        locations: at.into_iter().flatten().collect(),
        query_path: path.iter().map(|name| name.to_string()).collect(),
        ..ValidationError::new(error_type, message)
    }
}

/// The line and column of a node of the document, if it has a span.
fn location<T>(document: &Document, node: &Node<T>) -> Option<SourceLocation> {
    SourceLocation::from_span(node.location()?, &document.sources)
}

/// The value of the argument `name` of a directive, as written.
fn argument<'a>(directive: &'a Directive, name: &str) -> Option<&'a Value> {
    directive.arguments.iter().find(|argument| argument.name == name).map(|argument| &*argument.value)
}

/// The operations of the document whose type `is_wanted` accepts.
fn operations_of(document: &Document, is_wanted: fn(OperationType) -> bool) -> Vec<&OperationDefinition> {
    let operations = document.definitions.iter().filter_map(Definition::as_operation_definition);
    operations.map(|operation| &**operation).filter(|operation| is_wanted(operation.operation_type)).collect()
}

/// A label must be a string literal that is used once in the document, even if the directive is
/// turned off. It counts once in a fragment, however often that is used. No label is fine.
struct Labels<'a> {
    /// For the locations of errors.
    document: &'a Document,
    /// The first directive with each label.
    first_by_label: HashMap<&'a str, &'a Node<Directive>>,
    /// The errors found so far.
    errors: Vec<ValidationError>,
    /// Of fields and fragment definitions, like in the normal validation.
    path: Vec<&'a Name>,
}
impl<'a> Labels<'a> {
    /// Walks the document depth-first, keeps the query path, and checks every `@defer`.
    fn visit(&mut self, node: AstNode<'a>) {
        if is_full(&self.errors) {
            return;
        }
        let name = match node {
            AstNode::Directive(directive) if directive.name == DEFER => return self.check(directive),
            AstNode::Field(field) => Some(&field.name),
            AstNode::Fragment(fragment) => Some(&fragment.name),
            _ => None,
        };
        self.path.extend(name);
        node.children().into_iter().for_each(|child| self.visit(child));
        if name.is_some() {
            self.path.pop();
        }
    }

    /// Checks the label of one `@defer`.
    ///
    /// An absent or null label is fine. A label that was seen before gives an error at both directives, and a label
    /// that is not a string literal (for example a variable) gives an error at this one.
    fn check(&mut self, directive: &'a Node<Directive>) {
        let mut first = None;
        let message = match argument(directive, "label") {
            None | Some(Value::Null) => return,
            Some(Value::String(label)) => {
                first = self.first_by_label.get(label.as_str()).copied();
                if first.is_none() {
                    self.first_by_label.insert(label, directive);
                    return;
                }
                "Label values on @defer must be unique across the document."
            }
            Some(_) => "The label argument on @defer must be a static string.",
        };
        let at = [first.and_then(|first| location(self.document, first)), location(self.document, directive)];
        self.errors.push(error(ValidationErrorType::WrongType, message, at, &self.path));
    }
}

/// A selection that is still to be checked by `RootFieldRule`.
struct RootSelection<'a> {
    /// The selection to check.
    selection: &'a Selection,
    /// The query path of the selection.
    path: Vec<&'a Name>,
    /// `None` at the root of the operation.
    namespace_type: Option<&'a Name>,
}

/// The fragments at the root of a mutation or subscription cannot have `@defer`, not even one that
/// is turned off. The same goes for the namespaces that group the fields of a mutation, but not for
/// the objects that the mutations return.
fn validate_root_fields<'a>(
    document: &'a Document,
    schema: &'a EngineSchema,
    fragments: &Fragments<'a>,
    errors: &mut Vec<ValidationError>,
) {
    for operation in operations_of(document, |operation_type| operation_type != OperationType::Query) {
        let (visited, pending) = Default::default();
        let operation_type = operation.operation_type;
        RootFieldRule { document, schema, fragments, operation_type, errors, visited, pending }.check(operation);
    }
}

/// Checks the selections at the root of one mutation or subscription.
struct RootFieldRule<'a, 'b> {
    document: &'a Document,
    schema: &'a EngineSchema,
    fragments: &'b Fragments<'a>,
    operation_type: OperationType,
    errors: &'b mut Vec<ValidationError>,
    /// The fragments that were checked, and the namespace type that they were in.
    visited: HashSet<(&'a Name, Option<&'a Name>)>,
    /// The selections that are still to be checked. The next one is the last.
    pending: Vec<RootSelection<'a>>,
}
impl<'a> RootFieldRule<'a, '_> {
    /// Checks the selections of the operation in the order of the document, until there are too many errors.
    fn check(&mut self, operation: &'a OperationDefinition) {
        self.add(&operation.selection_set, &[], None);
        while let Some(next) = self.pending.pop() {
            if is_full(self.errors) {
                return;
            }
            self.check_has_no_defer(&next);
            self.add_selections_below(next);
        }
    }

    /// Adds selections that are to be checked next.
    fn add(&mut self, selections: &'a [Selection], path: &[&'a Name], namespace_type: Option<&'a Name>) {
        for selection in selections.iter().rev() {
            self.pending.push(RootSelection { selection, path: path.to_vec(), namespace_type });
        }
    }

    /// Adds an error if the selection is a fragment with `@defer`.
    fn check_has_no_defer(&mut self, root: &RootSelection<'a>) {
        let directives = match root.selection {
            Selection::Field(_) => return,
            Selection::InlineFragment(fragment) => &fragment.directives,
            Selection::FragmentSpread(spread) => &spread.directives,
        };
        let Some(defer) = directives.get(DEFER) else { return };
        let message = match root.namespace_type {
            None => {
                format!("The @defer directive cannot be used on a root {} selection.", self.operation_type.name())
            }
            Some(name) => {
                format!("The @defer directive cannot be used on a selection of mutation namespace type '{name}'.")
            }
        };
        let at = [location(self.document, defer)];
        self.errors.push(error(ValidationErrorType::MisplacedDirective, message, at, &root.path));
    }

    /// Adds what is in a fragment, or in a field that is a namespace of mutations.
    fn add_selections_below(&mut self, root: RootSelection<'a>) {
        let RootSelection { selection, mut path, namespace_type } = root;
        match selection {
            Selection::Field(field) => {
                let Some(field_type) = self.namespace_type_of(&field.name, namespace_type) else { return };
                path.push(&field.name);
                self.add(&field.selection_set, &path, Some(field_type));
            }
            Selection::InlineFragment(fragment) => self.add(&fragment.selection_set, &path, namespace_type),
            Selection::FragmentSpread(spread) => {
                // The directive of every spread is checked, but a fragment only once.
                if !self.visited.insert((&spread.fragment_name, namespace_type)) {
                    return;
                }
                let Some(fragment) = self.fragments.get(&spread.fragment_name) else { return };
                self.add(&fragment.selection_set, &[&fragment.name], namespace_type);
            }
        }
    }

    /// The type of a field, if it only groups mutations. The field is in `parent`, or at the root without one.
    fn namespace_type_of(&self, field_name: &Name, parent: Option<&'a Name>) -> Option<&'a Name> {
        let schema = self.schema.schema();
        let parent = match (parent, self.operation_type) {
            (Some(parent), _) => parent,
            (None, OperationType::Mutation) => schema.root_operation(OperationType::Mutation)?,
            (None, _) => return None,
        };
        let field = schema.get_object(parent)?.fields.get(field_name)?;
        let field_type = field.ty.inner_named_type();
        self.schema.is_mutation_namespace_type(field_type).then_some(field_type)
    }
}

/// Subscriptions allow `@defer` only if it can be turned off: by its own condition, or because
/// `@skip` or `@include` can leave out the selection or one around it. What the conditions really
/// are is checked during execution.
fn validate_subscriptions<'a>(document: &'a Document, fragments: &Fragments<'a>, errors: &mut Vec<ValidationError>) {
    for operation in operations_of(document, |operation_type| operation_type == OperationType::Subscription) {
        let (visited, path, spreads) = Default::default();
        SubscriptionRule { document, fragments, errors, visited, path, spreads }.visit(&operation.selection_set, true);
    }
}

/// Walks the selections of one subscription. How deep they are nested was checked before.
struct SubscriptionRule<'a, 'b> {
    document: &'a Document,
    fragments: &'b Fragments<'a>,
    errors: &'b mut Vec<ValidationError>,
    /// The fragments that were checked, and whether that was at the root.
    visited: HashSet<(&'a Name, bool)>,
    /// The query path of the current selection.
    path: Vec<&'a Name>,
    /// The spreads that lead to the current selection.
    spreads: Vec<&'a Node<FragmentSpread>>,
}
impl<'a> SubscriptionRule<'a, '_> {
    /// `at_root` tells whether no field is between the root of the operation and the selections.
    fn visit(&mut self, selections: &'a [Selection], at_root: bool) {
        for selection in selections {
            if is_full(self.errors) {
                return;
            }
            let directives = directives_of(selection);
            if can_be_excluded(directives) {
                continue;
            }
            if !at_root && !matches!(selection, Selection::Field(_)) {
                self.check(directives);
            }
            match selection {
                Selection::Field(field) => {
                    self.path.push(&field.name);
                    self.visit(&field.selection_set, false);
                    self.path.pop();
                }
                Selection::InlineFragment(fragment) => self.visit(&fragment.selection_set, at_root),
                Selection::FragmentSpread(spread) => {
                    let Some(fragment) = self.fragments.get(&spread.fragment_name) else { continue };
                    if self.visited.insert((&spread.fragment_name, at_root)) {
                        let path = std::mem::replace(&mut self.path, vec![&fragment.name]);
                        self.spreads.push(spread);
                        self.visit(&fragment.selection_set, at_root);
                        self.spreads.pop();
                        self.path = path;
                    }
                }
            }
        }
    }

    /// Adds an error if the directives have a `@defer` that cannot be turned off.
    fn check(&mut self, directives: &DirectiveList) {
        let Some(defer) = directives.get(DEFER) else { return };
        if matches!(argument(defer, "if"), Some(Value::Variable(_) | Value::Boolean(false))) {
            return;
        }
        let spreads = self.spreads.iter().rev().map(|spread| location(self.document, spread));
        let at = std::iter::once(location(self.document, defer)).chain(spreads);
        self.errors.push(error(ValidationErrorType::MisplacedDirective, SUBSCRIPTION_DEFER_MESSAGE, at, &self.path));
    }
}

/// Whether `@skip` or `@include` on the selection may leave it out.
///
/// That is the case if the condition is a variable, or a literal that excludes the selection.
fn can_be_excluded(directives: &DirectiveList) -> bool {
    directives.iter().any(|directive| match (directive.name.as_str(), argument(directive, "if")) {
        ("skip" | "include", Some(Value::Variable(_))) => true,
        ("skip", Some(Value::Boolean(condition))) => *condition,
        ("include", Some(Value::Boolean(condition))) => !condition,
        _ => false,
    })
}
