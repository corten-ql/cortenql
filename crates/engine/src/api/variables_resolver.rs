//! Variables resolvers: they produce the values of the variables that required selections use.
//!
//! A value comes from an argument of the field ([`FromArgument`]), from a field that is itself
//! required ([`FromField`]), from a constant, or from a function of the module. A
//! `RequiredSelectionSet` holds the resolvers for its variables.
use std::any::Any;
use std::collections::HashSet;
use std::sync::Arc;

use apollo_compiler::ast::Type;
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::Name;
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_graphql::parsed_selections::ParsedSelections;
use futures_util::future::{ready, BoxFuture, FutureExt};

use crate::api::engine_data_reader::EngineDataReader;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::errors::GraphQLBuildError;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::input_value_reader::InputValueReader;
use crate::api::print::print_selections;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::JsonMap;

/// Produces the values of a fixed set of variables.
pub trait VariablesResolver: Any + Send + Sync {
    /// The variables that this resolver provides.
    fn variable_names(&self) -> IndexSet<String>;

    /// The types that the module declares for the variables, if it does.
    fn declared_types(&self) -> IndexMap<String, Type> {
        IndexMap::default()
    }

    /// What [`resolve`](Self::resolve) needs to find in the object data.
    fn required_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }

    /// The values, if the arguments of the field are enough to know them. Then the engine knows what is needed before
    /// it calls the resolver of the object.
    fn known_values(&self, _arguments: &JsonMap) -> Option<JsonMap> {
        None
    }

    /// Must return exactly the variables in [`variable_names`](Self::variable_names).
    fn resolve<'a>(
        &'a self,
        resolve_context: &'a ResolveContext,
        context: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<JsonMap, Error>>;
}

/// The inputs for one use of a [`VariablesResolver`].
#[derive(Clone)]
pub struct ResolveContext {
    /// The data for the required selection set.
    pub object_data: Arc<dyn SyncEngineObjectData>,
    /// The arguments of the field whose resolver needs the variables.
    pub arguments: Arc<JsonMap>,
}

/// Resolves no variables.
#[derive(Debug, Clone, Copy, Default)]
pub struct Empty;
impl VariablesResolver for Empty {
    fn variable_names(&self) -> IndexSet<String> {
        IndexSet::default()
    }
    fn resolve<'a>(
        &'a self,
        _: &'a ResolveContext,
        _: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<JsonMap, Error>> {
        ready(Ok(JsonMap::new())).boxed()
    }
}

/// Resolves fixed values.
struct Const(JsonMap);
impl VariablesResolver for Const {
    fn variable_names(&self) -> IndexSet<String> {
        self.0.keys().cloned().collect()
    }
    fn known_values(&self, _: &JsonMap) -> Option<JsonMap> {
        Some(self.0.clone())
    }
    fn resolve<'a>(
        &'a self,
        _: &'a ResolveContext,
        _: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<JsonMap, Error>> {
        ready(Ok(self.0.clone())).boxed()
    }
}

/// A resolver for values that are already known.
pub fn constant(variables: JsonMap) -> Arc<dyn VariablesResolver> {
    if variables.is_empty() {
        Arc::new(Empty)
    } else {
        Arc::new(Const(variables))
    }
}

/// Reads one variable from the arguments of the field. If the field did not get the argument, the variable has no value
/// either, so that default values apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FromArgument {
    name: String,
    reader: InputValueReader,
}
impl FromArgument {
    /// Fails for an empty path.
    pub fn new(name: impl Into<String>, path: Vec<String>) -> Result<Self, InvalidArgumentError> {
        let name = name.into();
        if path.is_empty() {
            return Err(InvalidArgumentError(format!("Argument path for variable `{name}` is empty")));
        }
        Ok(Self { name, reader: InputValueReader::new(path)? })
    }
    /// The name of the variable.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// The name of the argument, followed by the names of input fields.
    pub fn path(&self) -> &[String] {
        self.reader.path()
    }
}
impl FromArgument {
    fn read(&self, arguments: &JsonMap) -> Result<JsonMap, Error> {
        Ok(self.reader.read(arguments)?.into_iter().map(|value| (self.name.clone(), value)).collect())
    }
}
impl VariablesResolver for FromArgument {
    fn variable_names(&self) -> IndexSet<String> {
        IndexSet::from_iter([self.name.clone()])
    }
    fn known_values(&self, arguments: &JsonMap) -> Option<JsonMap> {
        self.read(arguments).ok()
    }
    fn resolve<'a>(
        &'a self,
        resolve_context: &'a ResolveContext,
        _: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<JsonMap, Error>> {
        ready(self.read(&resolve_context.arguments)).boxed()
    }
}

/// Reads one variable from the data of its required selection set.
#[derive(Debug)]
pub struct FromField {
    name: String,
    reader: EngineDataReader,
    required_selection_set: Arc<RequiredSelectionSet>,
}
impl FromField {
    /// Fails for an empty path, or one with an empty element.
    pub fn new(
        name: impl Into<String>,
        path: Vec<String>,
        required_selection_set: Arc<RequiredSelectionSet>,
    ) -> Result<Self, InvalidArgumentError> {
        let name = name.into();
        if path.is_empty() {
            return Err(empty_path(&name));
        }
        Ok(Self { name, reader: EngineDataReader::new(path)?, required_selection_set })
    }
    /// The name of the variable.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// The response keys that lead to the value.
    pub fn path(&self) -> &[String] {
        self.reader.path()
    }
    /// The selections that the value comes from.
    pub fn source(&self) -> &ParsedSelections {
        self.required_selection_set.selections()
    }
    /// Reads the value. Fails if it is not an input value, such as an object.
    fn read(&self, data: &Arc<dyn SyncEngineObjectData>) -> Result<JsonMap, Error> {
        let value = self.reader.read(data)?;
        // Upstream passes an object on, and it fails later when the argument is coerced.
        let json = value.to_json().ok_or_else(|| {
            Error::message(format!("The value of variable `{}` is not an input value: {value:?}", self.name))
        })?;
        Ok(JsonMap::from_iter([(self.name.clone(), json)]))
    }
}
impl VariablesResolver for FromField {
    fn variable_names(&self) -> IndexSet<String> {
        IndexSet::from_iter([self.name.clone()])
    }
    fn required_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        Some(&self.required_selection_set)
    }
    fn resolve<'a>(
        &'a self,
        resolve_context: &'a ResolveContext,
        _: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<JsonMap, Error>> {
        ready(self.read(&resolve_context.object_data)).boxed()
    }
}

/// The error for a variable from a field whose path is empty.
fn empty_path(name: &str) -> InvalidArgumentError {
    InvalidArgumentError(format!("Path for variable `{name}` is empty"))
}

/// Creates one resolver per variable. A variable from a field gets a required selection set with
/// just that field, and the arguments of that field may in turn use other variables of the list.
///
/// All variables are checked first. Fails if two have the same name, if the path of one is empty or selects nothing,
/// if a selected field uses a variable that is not in the list, or if variables need each other in a circle.
pub fn from_selection_set_variables(
    object_selections: Option<&ParsedSelections>,
    query_selections: Option<&ParsedSelections>,
    variables: &[SelectionSetVariable],
    for_checker: bool,
    attribution: Option<&ExecutionAttribution>,
) -> Result<Vec<Arc<dyn VariablesResolver>>, Error> {
    let sources = check_variables(object_selections, query_selections, variables)?;
    // The attributions are nested, so the name shows the whole chain.
    let attribution =
        attribution.and_then(ExecutionAttribution::to_tag_string).map(ExecutionAttribution::from_variables_resolver);

    let mut resolvers: IndexMap<&str, Arc<dyn VariablesResolver>> = IndexMap::default();
    for (name, source) in sources {
        let resolver: Arc<dyn VariablesResolver> = match source {
            Source::Argument(reader) => Arc::new(FromArgument { name: name.to_owned(), reader }),
            Source::Field(field) => {
                // The check has put them before this one, so they are all there.
                let nested = field.uses.iter().map(|used| resolvers[used.as_str()].clone()).collect();
                let required = RequiredSelectionSet::of_checked(field.selections, nested, for_checker)
                    .with_attribution(attribution.clone());
                let required_selection_set = Arc::new(required);
                Arc::new(FromField { name: name.to_owned(), reader: field.reader, required_selection_set })
            }
        };
        resolvers.insert(name, resolver);
    }
    Ok(resolvers.into_values().collect())
}

/// Where the value of a variable comes from.
enum Source<'a> {
    /// An argument of the field.
    Argument(InputValueReader),
    /// A field that is itself required.
    Field(Box<SourceField<'a>>),
}

/// The field that a variable gets its value from.
struct SourceField<'a> {
    /// Reads the value.
    reader: EngineDataReader,
    /// Selects only this field, with the ones that lead to it.
    selections: ParsedSelections,
    /// The variables in `selections`.
    uses: IndexSet<Name>,
    /// The selections that the field was found in, for messages.
    found_in: &'a ParsedSelections,
}

/// Checks the declarations of variables, and says for each where its value comes from.
///
/// The result has the variables in the order in which they can be built: each one after those that it uses.
fn check_variables<'a>(
    object_selections: Option<&'a ParsedSelections>,
    query_selections: Option<&'a ParsedSelections>,
    variables: &'a [SelectionSetVariable],
) -> Result<IndexMap<&'a str, Source<'a>>, Error> {
    check_unique_names(variables)?;
    let mut sources = IndexMap::default();
    for variable in variables {
        let source = match variable {
            SelectionSetVariable::FromArgument { value_from_path, .. } => {
                Source::Argument(InputValueReader::new(split(value_from_path))?)
            }
            SelectionSetVariable::FromObjectField { .. } => {
                Source::Field(source_field(variable, object_selections, "object")?)
            }
            SelectionSetVariable::FromQueryField { .. } => {
                Source::Field(source_field(variable, query_selections, "query")?)
            }
        };
        sources.insert(variable.name(), source);
    }
    let order = build_order(&sources)?;
    sources.sort_by_key(|name, _| order.get_index_of(name));
    Ok(sources)
}

/// Fails if two variables have the same name.
fn check_unique_names(variables: &[SelectionSetVariable]) -> Result<(), Error> {
    let mut names = HashSet::new();
    for variable in variables {
        let is_new = names.insert(variable.name());
        if !is_new {
            let message = format!("Found duplicate bindings for variable `{}`", variable.name());
            return Err(Error::message(message));
        }
    }
    Ok(())
}

/// The field of `selections` that the path of the variable leads to. `kind` says which selections they are.
fn source_field<'a>(
    variable: &SelectionSetVariable,
    selections: Option<&'a ParsedSelections>,
    kind: &str,
) -> Result<Box<SourceField<'a>>, Error> {
    let (name, path) = (variable.name(), variable.value_from_path());
    let Some(found_in) = selections else {
        return Err(Error::message(format!(
            "No {kind} selections provided, can't resolve variable `{name}` from {kind} field `{path}`"
        )));
    };
    if path.trim().is_empty() {
        return Err(empty_path(name).into());
    }
    let path = split(path);
    let Some(selections) = found_in.filter_to_path(&path)? else {
        return Err(InvalidArgumentError(format!(
            "No selections found for path `[{}]` in selection set:\n{}",
            path.join(", "),
            print_selections(&found_in.selections)
        ))
        .into());
    };
    let uses = selections.collect_variable_references();
    Ok(Box::new(SourceField { reader: EngineDataReader::new(path)?, selections, uses, found_in }))
}

/// The names of the variables, each after those that its field uses. Fails if a field uses a variable that is not
/// there, or if variables need each other in a circle.
fn build_order<'a>(sources: &IndexMap<&'a str, Source<'a>>) -> Result<IndexSet<&'a str>, Error> {
    let mut order = IndexSet::default();
    for name in sources.keys() {
        add_after_used(name, sources, &mut Vec::new(), &mut order)?;
    }
    Ok(order)
}

/// Adds the variables that `name` uses to `order`, and then `name` itself. `waiting` has the variables that wait for
/// this one, from the first to the last.
fn add_after_used<'a>(
    name: &str,
    sources: &IndexMap<&'a str, Source<'a>>,
    waiting: &mut Vec<&'a str>,
    order: &mut IndexSet<&'a str>,
) -> Result<(), Error> {
    let Some((name, source)) = sources.get_key_value(name) else {
        return Err(Error::message(format!("Unknown variable {name}")));
    };
    if order.contains(name) {
        return Ok(());
    }
    if let Source::Field(field) = source {
        // The selections for a variable can use that same variable. For example, with the
        // selections `x(a: $a)`, there is a cycle if `$a` is the value of `x`.
        if waiting.contains(name) {
            let selections = print_selections(&field.found_in.selections);
            let message = format!("Detected cycle for variable `{name}` in selection set:\n{selections}");
            return Err(GraphQLBuildError::because(message).into());
        }
        waiting.push(name);
        for used in &field.uses {
            add_after_used(used, sources, waiting, order)?;
        }
        waiting.pop();
    }
    order.insert(name);
    Ok(())
}

/// Splits a path at its dots.
fn split(path: &str) -> Vec<String> {
    path.split('.').map(str::to_owned).collect()
}

/// The names of all variables that these provide.
pub fn variable_names(resolvers: &[Arc<dyn VariablesResolver>]) -> IndexSet<String> {
    resolvers.iter().flat_map(|resolver| resolver.variable_names()).collect()
}

/// Resolves all variables, one resolver after the other.
#[cfg(test)]
pub(crate) async fn resolve_all(
    resolvers: &[Arc<dyn VariablesResolver>],
    resolve_context: &ResolveContext,
    context: &Arc<dyn EngineExecutionContext>,
) -> Result<JsonMap, Error> {
    let mut variables = JsonMap::new();
    for resolver in resolvers {
        variables.extend(resolver.resolve(resolve_context, context).await?);
    }
    Ok(variables)
}

/// Fails if more than one resolver provides the same variable.
pub fn check_disjoint(resolvers: &[Arc<dyn VariablesResolver>]) -> Result<(), Error> {
    let mut seen = HashSet::new();
    for name in resolvers.iter().flat_map(|resolver| resolver.variable_names()) {
        if seen.contains(&name) {
            let message = format!("Multiple VariablesResolver's provide a value for variable `{name}`");
            return Err(Error::message(message));
        }
        seen.insert(name);
    }
    Ok(())
}
