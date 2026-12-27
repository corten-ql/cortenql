//! Validates the variables of required selections.
//!
//! A variable gets its value from an argument of the field (`FromArgument`) or from a selected field
//! (`FromField`). These rules check that the source exists, and that its type fits every place where the variable
//! is used, with `type_compatibility`.
use std::any::Any;
use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use apollo_compiler::ast::{Directive, FieldDefinition, Selection, Value};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{CortenQLException, IllegalArgumentException, IllegalStateException, Throwable};
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};
use cortenql_graphql::type_relations::GraphQLTypeRelation;
use cortenql_graphql::variable_usage_info_visitor::{
    collect_all_variable_usages, combine_input_types, VariableUsageInfo, VariableUsages,
};

use super::executor_validator::RequiredSelectionsValidationCtx;
use super::type_compatibility::{are_types_compatible, TypeInfo};
use super::validator::Validator;
use super::TypeOrFieldCoordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelection, EngineSelectionSet, EngineSelectionSetFactory};
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::variables_resolver::{FromArgument, FromField, VariablesResolver};
use crate::api::JsonMap;
use crate::runtime::select::{relation, EngineSelectionSetFactoryImpl, SelectionDirectives};

/// A variable of required selections is declared in a way that cannot work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidVariableException {
    /// The field or type whose resolver or checker declares the variable.
    pub coordinate: TypeOrFieldCoordinate,
    /// The name of the variable.
    pub variable_name: String,
    /// What is wrong.
    pub reason: String,
}
impl fmt::Display for InvalidVariableException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { coordinate, variable_name, reason } = self;
        let kind = if coordinate.field_name.is_some() { "field" } else { "type" };
        write!(f, "Invalid configuration for {kind} `{coordinate}` variable `{variable_name}`: {reason}")
    }
}
impl std::error::Error for InvalidVariableException {}
impl CortenQLException for InvalidVariableException {}

/// One variable at one coordinate, for error messages.
struct Subject<'a> {
    /// The field or type whose resolver or checker declares the variable.
    coordinate: &'a TypeOrFieldCoordinate,
    /// The name of the variable.
    variable: &'a str,
}
impl Subject<'_> {
    /// An `InvalidVariableException` for this variable.
    fn invalid(&self, reason: impl Into<String>) -> Throwable {
        let (coordinate, variable_name) = (self.coordinate.clone(), self.variable.to_owned());
        InvalidVariableException { coordinate, variable_name, reason: reason.into() }.into()
    }
}

/// The variables resolvers of `required` that are of the kind `T`.
fn variables_of<T: VariablesResolver>(required: &RequiredSelectionSet) -> impl Iterator<Item = &T> {
    required.variables_resolvers().iter().filter_map(|resolver| (&**resolver as &dyn Any).downcast_ref())
}

/// Where each variable is used in the selections, with the type that is expected there. Without the places inside a
/// value of a custom scalar, where any type fits.
///
/// Fails with an illegal state if the usages cannot be collected.
fn variable_usages(schema: &EngineSchema, required: &RequiredSelectionSet) -> Result<VariableUsages, Throwable> {
    let ParsedSelections { type_name, selections, fragments } = required.selections();
    let usages = collect_all_variable_usages(AstNode::SelectionSet(selections), schema.schema(), type_name, fragments);
    let mut usages = usages.map_err(|cause| {
        let attribution = required.attribution().and_then(ExecutionAttribution::to_tag_string).unwrap_or_default();
        let message = format!("Variable usage collection failed for RSS with attribution {attribution}: {cause}");
        IllegalStateException(message)
    })?;
    usages.values_mut().for_each(|usages| usages.retain(|usage| !usage.in_scalar));
    Ok(usages)
}

/// Validates that variables from arguments name an argument, or an input field in one, and that its
/// type fits everywhere the variable is used.
pub struct FromArgumentVariablesHaveValidPaths {
    schema: EngineSchema,
}
impl FromArgumentVariablesHaveValidPaths {
    /// Creates the validator for `schema`.
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }

    /// The type of the argument, or of the input field in it, at `path`.
    ///
    /// It counts as reached through a nullable path if the argument or an input field on the path is nullable. Fails if
    /// the argument or an input field does not exist, or if the path goes through a list or a type that is not an input
    /// object. Panics if the path is empty.
    fn source_type(&self, subject: &Subject, path: &[String], field: &FieldDefinition) -> Result<TypeInfo, Throwable> {
        let (first, rest) = path.split_first().expect("FromArgument has no empty path");
        let argument = field.arguments.iter().find(|argument| argument.name == first.as_str());
        let argument = argument.ok_or_else(|| subject.invalid(format!("Argument '{first}' does not exist.")))?;
        let mut current = TypeInfo::new((*argument.ty).clone());
        current.nullable_traversal_path = !argument.ty.is_non_null();
        for (index, segment) in rest.iter().enumerate() {
            let before = path[..=index].join(".");
            if current.ty.is_list() {
                return Err(subject.invalid(format!(
                    "Cannot traverse through list type at path segment '{before}'. \
                     Path traversal through lists is not supported by InputValueReader."
                )));
            }
            let type_name = current.ty.inner_named_type();
            let input = self.schema.schema().get_input_object(type_name).ok_or_else(|| {
                subject.invalid(format!(
                    "Cannot traverse to field '{segment}' from non-object type '{type_name}' at path '{before}'"
                ))
            })?;
            let next = input.fields.get(segment.as_str()).ok_or_else(|| {
                subject.invalid(format!(
                    "Field '{segment}' does not exist in input type '{type_name}' at path '{before}'. "
                ))
            })?;
            current.nullable_traversal_path |= !next.ty.is_non_null();
            current.ty = (*next.ty).clone();
        }
        Ok(current)
    }
}
impl Validator<RequiredSelectionsValidationCtx> for FromArgumentVariablesHaveValidPaths {
    fn validate(&self, context: &RequiredSelectionsValidationCtx) -> Result<(), Throwable> {
        let coordinate = &context.coordinate;
        // Types have no arguments, and fields that do not exist are for other validators.
        let Some(field_name) = &coordinate.field_name else { return Ok(()) };
        let Ok(field) = self.schema.schema().type_field(&coordinate.type_name, field_name) else { return Ok(()) };
        for required in context.required_selection_sets() {
            let mut all_usages = None;
            for variable in variables_of::<FromArgument>(&required) {
                let subject = Subject { coordinate, variable: variable.name() };
                let source = self.source_type(&subject, variable.path(), field)?;
                let usages = match &all_usages {
                    Some(usages) => usages,
                    None => all_usages.insert(variable_usages(&self.schema, &required)?),
                };
                for usage in usages.get(variable.name()).into_iter().flatten() {
                    if !are_types_compatible(usage.into(), source.clone()) {
                        return Err(subject.invalid(format!(
                            "Type mismatch: variable '{}' resolves to type '{}' but is used in {} expecting type '{}'",
                            subject.variable, source.ty, usage.context_string, usage.ty
                        )));
                    }
                }
            }
        }
        Ok(())
    }
}

/// Validates that variables from fields have a path to a scalar or an enum, and that its type fits
/// everywhere the variable is used.
pub struct FromFieldVariablesHaveValidPaths {
    schema: EngineSchema,
    /// Resolves the fragments and type conditions of required selections.
    selection_set_factory: EngineSelectionSetFactoryImpl,
}
impl FromFieldVariablesHaveValidPaths {
    /// Creates the validator for `schema`.
    pub fn new(schema: EngineSchema) -> Self {
        Self { selection_set_factory: EngineSelectionSetFactoryImpl::new(schema.clone()), schema }
    }

    /// The type of the value at `path` in `selections`. It is nullable if a selection on the path is.
    ///
    /// Fails if a segment is not selected, if the path goes through a list or through a type condition that may not
    /// hold at runtime, or if it does not end at a scalar or an enum. Panics if the path is empty.
    fn variable_type(
        &self,
        subject: &Subject,
        mut selections: Arc<dyn EngineSelectionSet>,
        path: &[String],
    ) -> Result<TypeInfo, Throwable> {
        let schema = self.schema.schema();
        let whole = format!("[{}]", path.join(", "));
        let (last, parents) = path.split_last().expect("FromField has no empty path");
        let find = |selections: &dyn EngineSelectionSet, segment: &String| {
            let selection = selections.selections().into_iter().find(|selection| selection.selection_name == *segment);
            let selection = selection
                .ok_or_else(|| subject.invalid(format!("No selection found for {segment} in path {whole}")))?;
            let (type_condition, field_name) = (&selection.type_condition, &selection.field_name);
            let field = schema.type_field(type_condition, field_name).map_err(|_| {
                Throwable::from(IllegalArgumentException(format!("Unknown field: {type_condition}.{field_name}")))
            })?;
            Ok::<_, Throwable>((field.ty.clone(), selection))
        };
        // The value would be missing if the object had another type at runtime.
        let check_condition = |selections: &dyn EngineSelectionSet, selection: &EngineSelection| {
            let relation = relation(selections, &self.schema, selection)?;
            if matches!(relation, GraphQLTypeRelation::Coparent | GraphQLTypeRelation::WiderThan) {
                let (from, to) = (selections.type_name(), &selection.type_condition);
                return Err(subject.invalid(format!("Cannot traverse a lossy type condition: `{from}` to `{to}`")));
            }
            Ok(())
        };
        // The object that the path starts from always exists.
        let mut nullable = false;
        for segment in parents {
            let (ty, selection) = find(&*selections, segment)?;
            if ty.is_list() {
                let coordinate = format!("{}.{}", selection.type_condition, selection.field_name);
                let message = format!("Cannot traverse list type at coordinate {coordinate} for variable path {whole}");
                return Err(subject.invalid(message));
            }
            check_condition(&*selections, &selection)?;
            nullable |= !ty.is_non_null();
            selections = selections.selection_set_for_selection(&selection.type_condition, segment)?;
        }
        let (ty, selection) = find(&*selections, last)?;
        if !schema.types.get(ty.inner_named_type()).is_some_and(|ty| ty.is_scalar() || ty.is_enum()) {
            return Err(subject.invalid(format!("Path {whole} must terminate on a scalar or enum type")));
        }
        check_condition(&*selections, &selection)?;
        nullable |= !ty.is_non_null();
        Ok(TypeInfo { nullable_traversal_path: nullable, ..TypeInfo::new(ty) })
    }
}
impl Validator<RequiredSelectionsValidationCtx> for FromFieldVariablesHaveValidPaths {
    /// Finds the one selection set that selects the value of each variable, then checks its type against all usages.
    ///
    /// A variable whose path is selected by no selection set, or by more than one, is an error.
    fn validate(&self, context: &RequiredSelectionsValidationCtx) -> Result<(), Throwable> {
        // The checker of a field does not see the variables and selections of the resolver.
        let all = context.required_selection_sets();
        let (of_checker, of_resolver): (Vec<_>, Vec<_>) = all.into_iter().partition(|required| required.for_checker());
        self.validate_together(&context.coordinate, &of_resolver)?;
        self.validate_together(&context.coordinate, &of_checker)
    }
}
impl FromFieldVariablesHaveValidPaths {
    /// Validates selection sets that share their variables: one can use a variable whose value another one selects.
    fn validate_together(
        &self,
        coordinate: &TypeOrFieldCoordinate,
        all: &[Arc<RequiredSelectionSet>],
    ) -> Result<(), Throwable> {
        let mut sources: IndexMap<&str, (&FromField, &RequiredSelectionSet)> = IndexMap::default();
        for variable in all.iter().flat_map(|required| variables_of::<FromField>(required)) {
            let subject = Subject { coordinate, variable: variable.name() };
            // The object and the query can have the same path. The variable says which one it is from.
            let type_name = &variable.source().type_name;
            let mut selecting = Vec::new();
            for required in all.iter().filter(|required| required.selections().type_name == *type_name) {
                if required.selections().filter_to_path(variable.path())?.is_some() {
                    selecting.push(&**required);
                }
            }
            let path = variable.path().join(", ");
            match selecting[..] {
                [source] => sources.insert(variable.name(), (variable, source)),
                [] => return Err(subject.invalid(format!("No source found for variable path [{path}]"))),
                _ => {
                    return Err(subject.invalid(format!(
                        "Ambiguous source: multiple selection sets provide value for variable path [{path}]"
                    )))
                }
            };
        }
        let mut sinks: IndexMap<&str, Vec<VariableUsageInfo>> = IndexMap::default();
        for required in all {
            for (name, usages) in variable_usages(&self.schema, required)? {
                if let Some((name, _)) = sources.get_key_value(name.as_str()) {
                    sinks.entry(name).or_default().extend(usages);
                }
            }
        }
        for (name, usages) in sinks {
            let (variable, source) = sources[name];
            let subject = Subject { coordinate, variable: name };
            let selections = self.selection_set_factory.from_parsed(source.selections().clone(), JsonMap::new())?;
            let mut ty = self.variable_type(&subject, selections, variable.path())?;
            let ParsedSelections { selections, fragments, .. } = source.selections();
            // A field that `@skip` or `@include` leaves out reads as null.
            let is_conditional = !is_always_selected(&[selections], fragments, variable.path());
            ty.nullable_traversal_path |= is_conditional;
            for usage in &usages {
                // A field always has a value, so a null of it never becomes the default.
                let location = TypeInfo { has_default: false, ..usage.into() };
                if !are_types_compatible(location.clone(), ty.clone()) {
                    let context = &usage.context_string;
                    let path = variable.path().join(", ");
                    let hint = match is_conditional {
                        true => ". @skip or @include can leave the value out, so select it without a condition",
                        false => "",
                    };
                    return Err(subject.invalid(format!(
                        "Types not compatible resolvedType {ty} cannot be applied to location {location} of {context} \
                         at location [{path}]{hint}"
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Whether the selection at `path` is there whatever the variables are: neither it nor a fragment around it has a
/// `@skip` or `@include` that depends on one. `lists` are merged.
fn is_always_selected(lists: &[&[Selection]], fragments: &FragmentDefinitions, path: &[String]) -> bool {
    let Some((name, below)) = path.split_first() else { return true };
    let (mut lists, mut found) = (lists.to_vec(), Vec::new());
    while let Some(selections) = lists.pop() {
        for selection in selections {
            let depends_on_variable = |directive: &Node<Directive>| {
                ["skip", "include"].contains(&directive.name.as_str())
                    && directive.specified_argument_by_name("if").is_some_and(|value| value.as_variable().is_some())
            };
            if selection.directives().iter().any(depends_on_variable) {
                continue;
            }
            match selection {
                Selection::Field(field) if field.response_name().as_str() == name => {
                    found.push(&field.selection_set[..])
                }
                Selection::Field(_) => {}
                Selection::InlineFragment(fragment) => lists.push(&fragment.selection_set),
                Selection::FragmentSpread(spread) => {
                    lists.extend(fragments.get(&spread.fragment_name).map(|fragment| &fragment.selection_set[..]));
                }
            }
        }
    }
    !found.is_empty() && is_always_selected(&found, fragments, below)
}

/// Validates that the type that a module declares for a computed variable fits everywhere the variable is used.
pub struct DeclaredTypesFitTheirUsages {
    schema: EngineSchema,
}
impl DeclaredTypesFitTheirUsages {
    /// Creates the validator for `schema`.
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }
}
impl Validator<RequiredSelectionsValidationCtx> for DeclaredTypesFitTheirUsages {
    fn validate(&self, context: &RequiredSelectionsValidationCtx) -> Result<(), Throwable> {
        for required in context.required_selection_sets() {
            let types: IndexMap<_, _> =
                required.variables_resolvers().iter().flat_map(|resolver| resolver.declared_types()).collect();
            if types.is_empty() {
                continue;
            }
            for (name, usages) in variable_usages(&self.schema, &required)? {
                let Some(ty) = types.get(name.as_str()) else { continue };
                // A provider gives a value for each variable, so a null never becomes the default.
                let is_misfit = |usage: &&VariableUsageInfo| {
                    let location = TypeInfo { has_default: false, ..(*usage).into() };
                    !are_types_compatible(location, TypeInfo::new(ty.clone()))
                };
                let misfit = usages.iter().find(is_misfit);
                if let Some(usage) = misfit {
                    let subject = Subject { coordinate: &context.coordinate, variable: &name };
                    return Err(subject.invalid(format!(
                        "Type mismatch: the variable is declared as '{ty}' but is used in {} expecting type '{}'",
                        usage.context_string, usage.ty
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Validates that all places where a variable is used expect the same type, apart from null.
///
/// So one variable cannot be for a list and for a single value: its value is not put into a list.
pub struct VariablesHaveOneType {
    schema: EngineSchema,
}
impl VariablesHaveOneType {
    /// Creates the validator for `schema`.
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }
}
impl Validator<RequiredSelectionsValidationCtx> for VariablesHaveOneType {
    fn validate(&self, context: &RequiredSelectionsValidationCtx) -> Result<(), Throwable> {
        for required in context.required_selection_sets() {
            for (name, usages) in variable_usages(&self.schema, &required)? {
                let mut types = usages.iter().map(|usage| usage.ty.clone());
                let Some(first) = types.next() else { continue };
                let combined = types.try_fold(first, |combined, ty| combine_input_types(&combined, &ty));
                combined.map_err(|cause| {
                    Subject { coordinate: &context.coordinate, variable: &name }.invalid(cause.to_string())
                })?;
            }
        }
        Ok(())
    }
}

/// `@skip` and `@include` can not depend on a variable from a field.
#[derive(Debug, Clone, Copy, Default)]
pub struct FromFieldVariablesAreNotConditions;
impl Validator<RequiredSelectionsValidationCtx> for FromFieldVariablesAreNotConditions {
    fn validate(&self, context: &RequiredSelectionsValidationCtx) -> Result<(), Throwable> {
        for required in context.required_selection_sets() {
            let names: HashSet<&str> = variables_of::<FromField>(&required).map(FromField::name).collect();
            if names.is_empty() {
                continue;
            }
            let conditions = condition_variables(required.selections());
            if let Some(name) = conditions.iter().find(|name| names.contains(name.as_str())) {
                let subject = Subject { coordinate: &context.coordinate, variable: name };
                return Err(subject.invalid(format!(
                    "From-field variables cannot be used in @skip or @include directives (found in {} required \
                     selections). Select the value instead and fetch the conditional data with ctx.query().",
                    if required.for_checker() { "checker" } else { "resolver" }
                )));
            }
        }
        Ok(())
    }
}

/// The variables that an `if` of `@skip` or `@include` uses, in the selections and the fragments that they spread.
fn condition_variables(selections: &ParsedSelections) -> IndexSet<Name> {
    fn visit<'a>(
        node: AstNode<'a>,
        fragments: &'a FragmentDefinitions,
        visited: &mut HashSet<&'a Name>,
        names: &mut IndexSet<Name>,
    ) {
        match node {
            AstNode::Directive(directive) if directive.name == "skip" || directive.name == "include" => {
                if let Some(Value::Variable(name)) = directive.specified_argument_by_name("if").map(|value| &**value) {
                    names.insert(name.clone());
                }
            }
            AstNode::FragmentSpread(spread) if visited.insert(&spread.fragment_name) => {
                if let Some(fragment) = fragments.get(&spread.fragment_name) {
                    visit(AstNode::Fragment(fragment), fragments, visited, names);
                }
            }
            _ => {}
        }
        for child in node.children() {
            visit(child, fragments, visited, names);
        }
    }
    let mut names = IndexSet::default();
    let root = AstNode::SelectionSet(&selections.selections);
    visit(root, &selections.fragments, &mut HashSet::new(), &mut names);
    names
}
