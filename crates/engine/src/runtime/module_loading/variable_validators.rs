//! Validates the variables of required selections.
//!
//! A variable gets its value from an argument of the field (`FromArgument`) or from a selected field
//! (`FromField`). These rules check that the source exists, and that its type fits every place where the variable
//! is used, with `type_compatibility`.
use std::any::Any;
use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use apollo_compiler::ast::{Directive, FieldDefinition, InputValueDefinition, Selection, Type, Value};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::{Name, Node};
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};
use cortenql_graphql::type_relations::GraphQLTypeRelation;
use cortenql_graphql::variable_usages::{
    collect_all_variable_usages, combine_input_types, VariableUsageInfo, VariableUsages,
};

use super::type_compatibility::{are_types_compatible, TypeInfo};
use super::TypeOrFieldCoordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::{EngineSelection, EngineSelectionSet};
use crate::api::errors::GraphQLBuildError;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::variables_resolver::{FromArgument, FromField, VariablesResolver};
use crate::api::JsonMap;
use crate::runtime::select::{create_selections, directives_of, relation};

/// One variable at one coordinate, for error messages.
struct Subject<'a> {
    /// The field or type whose resolver or checker declares the variable.
    coordinate: &'a TypeOrFieldCoordinate,
    /// The name of the variable.
    variable: &'a str,
}
impl Subject<'_> {
    /// The error for this variable.
    fn invalid(&self, reason: impl fmt::Display) -> Error {
        let Self { coordinate, variable } = self;
        let kind = if coordinate.field_name.is_some() { "field" } else { "type" };
        let message = format!("Invalid configuration for {kind} `{coordinate}` variable `{variable}`: {reason}");
        GraphQLBuildError::because(message).into()
    }
}

/// The variables resolvers of `required` that are of the kind `T`.
fn variables_of<T: VariablesResolver>(required: &RequiredSelectionSet) -> impl Iterator<Item = &T> {
    required.variables_resolvers.iter().filter_map(|resolver| (&**resolver as &dyn Any).downcast_ref())
}

/// Where each variable is used in the selections, with the type that is expected there. Without the places inside a
/// value of a custom scalar, where any type fits.
///
/// Fails if the usages cannot be collected.
fn variable_usages(schema: &EngineSchema, required: &RequiredSelectionSet) -> Result<VariableUsages, Error> {
    let ParsedSelections { type_name, selections, fragments } = &required.selections;
    let usages = collect_all_variable_usages(AstNode::SelectionSet(selections), schema.schema(), type_name, fragments);
    let mut usages = usages.map_err(|cause| {
        let attribution =
            required.attribution.as_ref().and_then(ExecutionAttribution::to_tag_string).unwrap_or_default();
        let message = format!("Variable usage collection failed for RSS with attribution {attribution}: {cause}");
        Error::message(message)
    })?;
    usages.values_mut().for_each(|usages| usages.retain(|usage| !usage.in_scalar));
    Ok(usages)
}

/// Validates that variables from arguments name an argument, or an input field in one, and that its
/// type fits everywhere the variable is used.
pub fn validate_variables_from_arguments(
    schema: &EngineSchema,
    coordinate: &TypeOrFieldCoordinate,
    all: &[Arc<RequiredSelectionSet>],
) -> Result<(), Error> {
    // Types have no arguments, and fields that do not exist are for other validators.
    let Some(field_name) = &coordinate.field_name else { return Ok(()) };
    let Ok(field) = schema.schema().type_field(&coordinate.type_name, field_name) else { return Ok(()) };
    for required in all {
        let mut all_usages = None;
        for variable in variables_of::<FromArgument>(required) {
            let subject = Subject { coordinate, variable: &variable.name };
            let source = source_type(schema, &subject, &variable.reader.path, field)?;
            let usages = match &all_usages {
                Some(usages) => usages,
                None => all_usages.insert(variable_usages(schema, required)?),
            };
            for usage in usages.get(variable.name.as_str()).into_iter().flatten() {
                if !are_types_compatible(usage.into(), source.clone()) {
                    return Err(subject.invalid(format!(
                        "Type mismatch: variable '{}' resolves to type '{}' but is used in {} expecting type '{}'",
                        subject.variable, source.graphql_type, usage.context_string, usage.expected_type
                    )));
                }
            }
        }
    }
    Ok(())
}

/// The type of the argument, or of the input field in it, at `path`.
///
/// It counts as reached through a nullable path if the argument or an input field on the path is nullable. Fails if
/// the argument or an input field does not exist, or if the path goes through a list or a type that is not an input
/// object. Panics if the path is empty.
fn source_type(
    schema: &EngineSchema,
    subject: &Subject,
    path: &[String],
    field: &FieldDefinition,
) -> Result<TypeInfo, Error> {
    let (first, rest) = path.split_first().expect("FromArgument has no empty path");
    let argument = field.arguments.iter().find(|argument| argument.name == first.as_str());
    let argument = argument.ok_or_else(|| subject.invalid(format!("Argument '{first}' does not exist.")))?;
    let mut current = TypeInfo::new((*argument.ty).clone());
    current.nullable_traversal_path = !argument.ty.is_non_null();
    for (index, segment) in rest.iter().enumerate() {
        let before = path[..=index].join(".");
        let next = input_field_in(schema, subject, &current.graphql_type, segment, &before)?;
        current.nullable_traversal_path |= !next.ty.is_non_null();
        current.graphql_type = (*next.ty).clone();
    }
    Ok(current)
}

/// The input field `segment` of a value of the type `value_type`. `before` is the path that leads to the value, for the
/// message of the error.
///
/// Fails if the value is a list or not an input object, or if the input object does not have the field.
fn input_field_in<'a>(
    schema: &'a EngineSchema,
    subject: &Subject,
    value_type: &Type,
    segment: &str,
    before: &str,
) -> Result<&'a InputValueDefinition, Error> {
    if value_type.is_list() {
        return Err(subject.invalid(format!(
            "Cannot traverse through list type at path segment '{before}'. \
             Path traversal through lists is not supported by InputValueReader."
        )));
    }
    let type_name = value_type.inner_named_type();
    let Some(input) = schema.schema().get_input_object(type_name) else {
        return Err(subject.invalid(format!(
            "Cannot traverse to field '{segment}' from non-object type '{type_name}' at path '{before}'"
        )));
    };
    let Some(field) = input.fields.get(segment) else {
        return Err(subject
            .invalid(format!("Field '{segment}' does not exist in input type '{type_name}' at path '{before}'. ")));
    };
    Ok(field)
}

/// Validates that variables from fields have a path to a scalar or an enum, and that its type fits
/// everywhere the variable is used.
///
/// A variable whose path is selected by no selection set, or by more than one, is an error.
pub fn validate_variables_from_fields(
    schema: &EngineSchema,
    coordinate: &TypeOrFieldCoordinate,
    all: &[Arc<RequiredSelectionSet>],
) -> Result<(), Error> {
    // The checker of a field does not see the variables and selections of the resolver.
    let (of_checker, of_resolver): (Vec<_>, Vec<_>) = all.iter().cloned().partition(|required| required.for_checker);
    validate_together(schema, coordinate, &of_resolver)?;
    validate_together(schema, coordinate, &of_checker)
}

/// The type of the value at `path` in `selections`. It is nullable if a selection on the path is.
///
/// Fails if a segment is not selected, if the path goes through a list or through a type condition that may not
/// hold at runtime, or if it does not end at a scalar or an enum. Panics if the path is empty.
fn variable_type(
    schema: &EngineSchema,
    subject: &Subject,
    mut selections: Arc<dyn EngineSelectionSet>,
    path: &[String],
) -> Result<TypeInfo, Error> {
    let (last, parents) = path.split_last().expect("FromField has no empty path");
    // The object that the path starts from always exists.
    let mut nullable = false;
    for segment in parents {
        let selection = selection_of_segment(subject, &*selections, segment, path)?;
        let selected_type = type_of_selection(schema, &selection)?;
        check_is_no_list(subject, &selection, &selected_type, path)?;
        check_type_condition_holds(schema, subject, &*selections, &selection)?;
        nullable |= !selected_type.is_non_null();
        selections = selections.selection_set_for_selection(&selection.type_condition, segment)?;
    }
    let selection = selection_of_segment(subject, &*selections, last, path)?;
    let selected_type = type_of_selection(schema, &selection)?;
    check_is_scalar_or_enum(schema, subject, &selected_type, path)?;
    check_type_condition_holds(schema, subject, &*selections, &selection)?;
    nullable |= !selected_type.is_non_null();
    Ok(TypeInfo { nullable_traversal_path: nullable, ..TypeInfo::new(selected_type) })
}

/// The selection that one segment of `path` stands for. Fails if there is none.
fn selection_of_segment(
    subject: &Subject,
    selections: &dyn EngineSelectionSet,
    segment: &str,
    path: &[String],
) -> Result<EngineSelection, Error> {
    let selection = selections.selections().into_iter().find(|selection| selection.selection_name == segment);
    selection.ok_or_else(|| subject.invalid(format!("No selection found for {segment} in path [{}]", path.join(", "))))
}

/// The type of the field that is selected. Fails if the schema does not have the field.
fn type_of_selection(schema: &EngineSchema, selection: &EngineSelection) -> Result<Type, Error> {
    let (type_condition, field_name) = (&selection.type_condition, &selection.field_name);
    match schema.schema().type_field(type_condition, field_name) {
        Ok(field) => Ok(field.ty.clone()),
        Err(_) => Err(InvalidArgumentError(format!("Unknown field: {type_condition}.{field_name}")).into()),
    }
}

/// Fails if the path would go through a list.
fn check_is_no_list(
    subject: &Subject,
    selection: &EngineSelection,
    selected_type: &Type,
    path: &[String],
) -> Result<(), Error> {
    if !selected_type.is_list() {
        return Ok(());
    }
    let coordinate = format!("{}.{}", selection.type_condition, selection.field_name);
    let path = path.join(", ");
    Err(subject.invalid(format!("Cannot traverse list type at coordinate {coordinate} for variable path [{path}]")))
}

/// Fails if the path would end at something else than a scalar or an enum.
fn check_is_scalar_or_enum(
    schema: &EngineSchema,
    subject: &Subject,
    selected_type: &Type,
    path: &[String],
) -> Result<(), Error> {
    let definition = schema.schema().types.get(selected_type.inner_named_type());
    if definition.is_some_and(|definition| definition.is_scalar() || definition.is_enum()) {
        return Ok(());
    }
    Err(subject.invalid(format!("Path [{}] must terminate on a scalar or enum type", path.join(", "))))
}

/// Fails if the object can have a type at runtime for which the selection does not apply. The value would be missing
/// then.
fn check_type_condition_holds(
    schema: &EngineSchema,
    subject: &Subject,
    selections: &dyn EngineSelectionSet,
    selection: &EngineSelection,
) -> Result<(), Error> {
    let relation = relation(selections, schema, selection)?;
    if !matches!(relation, GraphQLTypeRelation::Coparent | GraphQLTypeRelation::WiderThan) {
        return Ok(());
    }
    let (from, to) = (selections.type_name(), &selection.type_condition);
    Err(subject.invalid(format!("Cannot traverse a lossy type condition: `{from}` to `{to}`")))
}

/// A variable from a field, and the selection set that selects its value.
type Source<'a> = (&'a FromField, &'a RequiredSelectionSet);

/// Validates selection sets that share their variables: one can use a variable whose value another one selects.
fn validate_together(
    schema: &EngineSchema,
    coordinate: &TypeOrFieldCoordinate,
    all: &[Arc<RequiredSelectionSet>],
) -> Result<(), Error> {
    let mut sources: IndexMap<&str, Source> = IndexMap::default();
    for variable in all.iter().flat_map(|required| variables_of::<FromField>(required)) {
        let subject = Subject { coordinate, variable: &variable.name };
        sources.insert(&variable.name, (variable, selection_set_with_value(&subject, variable, all)?));
    }
    for (name, usages) in usages_of_variables(schema, &sources, all)? {
        let subject = Subject { coordinate, variable: name };
        check_type_fits_usages(schema, &subject, sources[name], &usages)?;
    }
    Ok(())
}

/// The selection set that selects the value of the variable. Fails if there is none, or more than one.
fn selection_set_with_value<'a>(
    subject: &Subject,
    variable: &FromField,
    all: &'a [Arc<RequiredSelectionSet>],
) -> Result<&'a RequiredSelectionSet, Error> {
    // The object and the query can have the same path. The variable says which one it is from.
    let type_name = &variable.required_selection_set.selections.type_name;
    let mut selecting = Vec::new();
    for required in all.iter().filter(|required| required.selections.type_name == *type_name) {
        if required.selections.filter_to_path(&variable.reader.path)?.is_some() {
            selecting.push(&**required);
        }
    }
    let path = variable.reader.path.join(", ");
    match selecting[..] {
        [] => Err(subject.invalid(format!("No source found for variable path [{path}]"))),
        [source] => Ok(source),
        _ => Err(subject
            .invalid(format!("Ambiguous source: multiple selection sets provide value for variable path [{path}]"))),
    }
}

/// Where the variables in `sources` are used in all selection sets. A variable that is not used is left out.
fn usages_of_variables<'a>(
    schema: &EngineSchema,
    sources: &IndexMap<&'a str, Source>,
    all: &[Arc<RequiredSelectionSet>],
) -> Result<IndexMap<&'a str, Vec<VariableUsageInfo>>, Error> {
    let mut usages_by_name: IndexMap<&str, Vec<VariableUsageInfo>> = IndexMap::default();
    for required in all {
        for (name, usages) in variable_usages(schema, required)? {
            if let Some((name, _)) = sources.get_key_value(name.as_str()) {
                usages_by_name.entry(name).or_default().extend(usages);
            }
        }
    }
    Ok(usages_by_name)
}

/// Fails if the value that `source` selects does not fit one of the places where the variable is used.
fn check_type_fits_usages(
    schema: &EngineSchema,
    subject: &Subject,
    (variable, source): Source,
    usages: &[VariableUsageInfo],
) -> Result<(), Error> {
    let selections = create_selections(schema, source.selections.clone(), JsonMap::new())?;
    let mut resolved = variable_type(schema, subject, selections, &variable.reader.path)?;
    let ParsedSelections { selections, fragments, .. } = &source.selections;
    // A field that `@skip` or `@include` leaves out reads as null.
    let is_conditional = !is_always_selected(&[selections], fragments, &variable.reader.path);
    resolved.nullable_traversal_path |= is_conditional;
    for usage in usages {
        // A field always has a value, so a null of it never becomes the default.
        let location = TypeInfo { has_default: false, ..usage.into() };
        if are_types_compatible(location.clone(), resolved.clone()) {
            continue;
        }
        let context = &usage.context_string;
        let path = variable.reader.path.join(", ");
        let hint = match is_conditional {
            true => ". @skip or @include can leave the value out, so select it without a condition",
            false => "",
        };
        return Err(subject.invalid(format!(
            "Types not compatible resolvedType {resolved} cannot be applied to location {location} of {context} \
             at location [{path}]{hint}"
        )));
    }
    Ok(())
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
            if directives_of(selection).iter().any(depends_on_variable) {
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
pub fn validate_declared_types(
    schema: &EngineSchema,
    coordinate: &TypeOrFieldCoordinate,
    all: &[Arc<RequiredSelectionSet>],
) -> Result<(), Error> {
    for required in all {
        let types: IndexMap<_, _> =
            required.variables_resolvers.iter().flat_map(|resolver| resolver.declared_types()).collect();
        if types.is_empty() {
            continue;
        }
        for (name, usages) in variable_usages(schema, required)? {
            let Some(variable_type) = types.get(name.as_str()) else { continue };
            // A provider gives a value for each variable, so a null never becomes the default.
            let is_misfit = |usage: &&VariableUsageInfo| {
                let location = TypeInfo { has_default: false, ..(*usage).into() };
                !are_types_compatible(location, TypeInfo::new(variable_type.clone()))
            };
            let misfit = usages.iter().find(is_misfit);
            if let Some(usage) = misfit {
                let subject = Subject { coordinate, variable: &name };
                return Err(subject.invalid(format!(
                    "Type mismatch: the variable is declared as '{variable_type}' but is used in {} expecting type '{}'",
                    usage.context_string, usage.expected_type
                )));
            }
        }
    }
    Ok(())
}

/// Validates that all places where a variable is used expect the same type, apart from null.
///
/// So one variable cannot be for a list and for a single value: its value is not put into a list.
pub fn validate_variables_have_one_type(
    schema: &EngineSchema,
    coordinate: &TypeOrFieldCoordinate,
    all: &[Arc<RequiredSelectionSet>],
) -> Result<(), Error> {
    for required in all {
        for (name, usages) in variable_usages(schema, required)? {
            let mut types = usages.iter().map(|usage| usage.expected_type.clone());
            let Some(first) = types.next() else { continue };
            let combined =
                types.try_fold(first, |combined, variable_type| combine_input_types(&combined, &variable_type));
            combined.map_err(|cause| Subject { coordinate, variable: &name }.invalid(cause.to_string()))?;
        }
    }
    Ok(())
}

/// `@skip` and `@include` can not depend on a variable from a field.
pub fn validate_conditions_use_no_fields(
    coordinate: &TypeOrFieldCoordinate,
    all: &[Arc<RequiredSelectionSet>],
) -> Result<(), Error> {
    for required in all {
        let names: HashSet<&str> = variables_of::<FromField>(required).map(|variable| variable.name.as_str()).collect();
        if names.is_empty() {
            continue;
        }
        let conditions = condition_variables(&required.selections);
        if let Some(name) = conditions.iter().find(|name| names.contains(name.as_str())) {
            let subject = Subject { coordinate, variable: name };
            return Err(subject.invalid(format!(
                "From-field variables cannot be used in @skip or @include directives (found in {} required \
                 selections). Select the value instead and fetch the conditional data with ctx.query().",
                if required.for_checker { "checker" } else { "resolver" }
            )));
        }
    }
    Ok(())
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
