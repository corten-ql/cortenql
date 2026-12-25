//! Variables resolvers: they produce the values of the variables that required selections use.
//!
//! A value comes from an argument of the field ([`FromArgument`]), from a field that is itself
//! required ([`FromField`]), from a constant, or from a function of the module. A
//! `RequiredSelectionSet` holds the resolvers for its variables.
use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

use apollo_compiler::ast::Type;
use apollo_compiler::collections::{IndexMap, IndexSet};
use cortenql_errors::throwable::{CortenQLException, IllegalArgumentException, IllegalStateException, Throwable};
use cortenql_graphql::parsed_selections::ParsedSelections;
use futures_util::future::{ready, BoxFuture, FutureExt};

use crate::api::engine_data_reader::EngineDataReader;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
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
    ) -> BoxFuture<'a, Result<JsonMap, Throwable>>;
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
    ) -> BoxFuture<'a, Result<JsonMap, Throwable>> {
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
    ) -> BoxFuture<'a, Result<JsonMap, Throwable>> {
        ready(Ok(self.0.clone())).boxed()
    }
}

/// A resolver for values that are already known. Kotlin: `VariablesResolver.const`.
pub fn constant(variables: JsonMap) -> Arc<dyn VariablesResolver> {
    if variables.is_empty() {
        Arc::new(Empty)
    } else {
        Arc::new(Const(variables))
    }
}

/// Fails if the resolver returns other variables than it declares.
pub struct Validated {
    /// The resolver that is checked.
    pub delegate: Arc<dyn VariablesResolver>,
}
impl VariablesResolver for Validated {
    fn variable_names(&self) -> IndexSet<String> {
        self.delegate.variable_names()
    }
    fn declared_types(&self) -> IndexMap<String, Type> {
        self.delegate.declared_types()
    }
    fn required_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.delegate.required_selection_set()
    }
    fn known_values(&self, arguments: &JsonMap) -> Option<JsonMap> {
        self.delegate.known_values(arguments)
    }
    fn resolve<'a>(
        &'a self,
        resolve_context: &'a ResolveContext,
        context: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<JsonMap, Throwable>> {
        async move {
            let result = self.delegate.resolve(resolve_context, context).await?;
            let names = self.variable_names();
            let describe = |label: &str, keys: Vec<&str>| match keys.is_empty() {
                true => String::new(),
                false => format!("{label} keys: {}", keys.join(",")),
            };
            let extra: Vec<_> = result.keys().filter(|key| !names.contains(*key)).map(String::as_str).collect();
            let missing: Vec<_> = names.iter().filter(|name| !result.contains_key(*name)).map(String::as_str).collect();
            if extra.is_empty() && missing.is_empty() {
                return Ok(result);
            }
            let (extra, missing) = (describe("Extra", extra), describe("Missing", missing));
            let message = format!("VariablesProvider returned invalid variables. {extra} {missing}");
            Err(IllegalStateException(message).into())
        }
        .boxed()
    }
}

/// Wraps the resolver in [`Validated`], except for [`Empty`] and [`FromArgument`]. They are always valid, and the second
/// can have no value.
pub fn validated(resolver: Arc<dyn VariablesResolver>) -> Arc<dyn VariablesResolver> {
    let any: &dyn Any = &*resolver;
    if any.is::<Empty>() || any.is::<FromArgument>() {
        resolver
    } else {
        Arc::new(Validated { delegate: resolver })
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
    pub fn new(name: impl Into<String>, path: Vec<String>) -> Result<Self, IllegalArgumentException> {
        let name = name.into();
        if path.is_empty() {
            return Err(IllegalArgumentException(format!("Argument path for variable `{name}` is empty")));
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
    fn read(&self, arguments: &JsonMap) -> Result<JsonMap, IllegalStateException> {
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
    ) -> BoxFuture<'a, Result<JsonMap, Throwable>> {
        ready(self.read(&resolve_context.arguments).map_err(Throwable::from)).boxed()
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
    ) -> Result<Self, IllegalArgumentException> {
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
    /// Reads the value. Fails if it is not an input value, such as an object.
    fn read(&self, data: &Arc<dyn SyncEngineObjectData>) -> Result<JsonMap, Throwable> {
        let value = self.reader.read(data)?;
        // Upstream passes an object on, and it fails later when the argument is coerced.
        let json = value.to_json().ok_or_else(|| {
            IllegalStateException(format!("The value of variable `{}` is not an input value: {value:?}", self.name))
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
    ) -> BoxFuture<'a, Result<JsonMap, Throwable>> {
        ready(self.read(&resolve_context.object_data)).boxed()
    }
}

/// The error for a variable from a field whose path is empty.
fn empty_path(name: &str) -> IllegalArgumentException {
    IllegalArgumentException(format!("Path for variable `{name}` is empty"))
}

/// Creates one resolver per variable. A variable from a field gets a required selection set with
/// just that field, and the arguments of that field may in turn use other variables of the list.
pub fn from_selection_set_variables(
    object_selections: Option<&ParsedSelections>,
    query_selections: Option<&ParsedSelections>,
    variables: &[SelectionSetVariable],
    for_checker: bool,
    attribution: Option<&ExecutionAttribution>,
) -> Result<Vec<Arc<dyn VariablesResolver>>, Throwable> {
    let mut by_name = HashMap::new();
    for variable in variables {
        if by_name.insert(variable.name(), variable).is_some() {
            let message = format!("Found duplicate bindings for variable `{}`", variable.name());
            return Err(IllegalStateException(message).into());
        }
    }
    let mut builder = Builder {
        object_selections,
        query_selections,
        by_name,
        for_checker,
        // The attributions are nested, so the name shows the whole chain.
        attribution: attribution
            .and_then(ExecutionAttribution::to_tag_string)
            .map(ExecutionAttribution::from_variables_resolver),
        bindings: IndexMap::default(),
        building: Vec::new(),
    };
    for variable in variables {
        builder.build(variable)?;
    }
    Ok(builder.bindings.into_values().collect())
}

/// Builds the resolvers of [`from_selection_set_variables`], and those of nested variables first.
struct Builder<'a> {
    /// Where variables from object fields are looked up.
    object_selections: Option<&'a ParsedSelections>,
    /// Where variables from query fields are looked up.
    query_selections: Option<&'a ParsedSelections>,
    /// The declarations by variable name.
    by_name: HashMap<&'a str, &'a SelectionSetVariable>,
    /// Passed on to the required selection sets that are created.
    for_checker: bool,
    /// The attribution of the required selection sets that are created.
    attribution: Option<ExecutionAttribution>,
    /// The resolvers built so far, in the order in which they were finished.
    bindings: IndexMap<&'a str, Arc<dyn VariablesResolver>>,
    /// The variables that depend on the one being built right now.
    building: Vec<&'a str>,
}
impl<'a> Builder<'a> {
    /// The resolver for a variable. Each variable is built once.
    fn build(&mut self, variable: &'a SelectionSetVariable) -> Result<Arc<dyn VariablesResolver>, Throwable> {
        let name = variable.name();
        if let Some(resolver) = self.bindings.get(name) {
            return Ok(resolver.clone());
        }
        let path = variable.value_from_path();
        let missing = |selections, source| {
            IllegalStateException(format!(
                "No {selections} selections provided, can't resolve variable `{name}` from {source} field `{path}`"
            ))
        };
        let resolver: Arc<dyn VariablesResolver> = match variable {
            SelectionSetVariable::FromArgument { .. } => Arc::new(FromArgument::new(name, split(path))?),
            SelectionSetVariable::FromObjectField { .. } => {
                let selections = self.object_selections.ok_or_else(|| missing("object", "object"))?;
                Arc::new(self.from_field(name, path, selections)?)
            }
            SelectionSetVariable::FromQueryField { .. } => {
                let selections = self.query_selections.ok_or_else(|| missing("query", "query"))?;
                Arc::new(self.from_field(name, path, selections)?)
            }
        };
        self.bindings.insert(name, resolver.clone());
        Ok(resolver)
    }

    /// A resolver for a variable from a field. Its required selection set is the part of `selections` on
    /// the path, and the variables used there are built first. Fails for a cycle.
    fn from_field(&mut self, name: &'a str, path: &str, selections: &ParsedSelections) -> Result<FromField, Throwable> {
        if path.trim().is_empty() {
            return Err(empty_path(name).into());
        }
        let path = split(path);
        let view = selections.filter_to_path(&path)?.ok_or_else(|| {
            IllegalArgumentException(format!(
                "No selections found for path `[{}]` in selection set:\n{}",
                path.join(", "),
                print_selections(&selections.selections)
            ))
        })?;
        // The selections for a variable can use that same variable. For example, with the
        // selections `x(a: $a)`, there is a cycle if `$a` is the value of `x`.
        if self.building.contains(&name) {
            return Err(VariableCycleException { var_name: name.to_owned(), selections: selections.clone() }.into());
        }
        self.building.push(name);
        let mut nested = Vec::new();
        for reference in view.collect_variable_references() {
            let variable = self.by_name.get(reference.as_str()).copied();
            let variable = variable.ok_or_else(|| IllegalStateException(format!("Unknown variable {reference}")))?;
            nested.push(self.build(variable)?);
        }
        self.building.pop();
        let required = RequiredSelectionSet::new(view, nested, self.for_checker)?;
        let required = required.with_attribution(self.attribution.clone());
        Ok(FromField::new(name, path, Arc::new(required))?)
    }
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
) -> Result<JsonMap, Throwable> {
    let mut variables = JsonMap::new();
    for resolver in resolvers {
        variables.extend(resolver.resolve(resolve_context, context).await?);
    }
    Ok(variables)
}

/// Fails if more than one resolver provides the same variable.
pub fn check_disjoint(resolvers: &[Arc<dyn VariablesResolver>]) -> Result<(), IllegalStateException> {
    let mut seen = HashSet::new();
    for name in resolvers.iter().flat_map(|resolver| resolver.variable_names()) {
        if seen.contains(&name) {
            let message = format!("Multiple VariablesResolver's provide a value for variable `{name}`");
            return Err(IllegalStateException(message));
        }
        seen.insert(name);
    }
    Ok(())
}

/// The value of a variable depends on the variable itself, directly or through others.
#[derive(Debug, Clone)]
pub struct VariableCycleException {
    /// The variable whose value depends on itself.
    pub var_name: String,
    /// The selections in which the cycle was found.
    pub selections: ParsedSelections,
}
impl fmt::Display for VariableCycleException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let selections = print_selections(&self.selections.selections);
        write!(f, "Detected cycle for variable `{}` in selection set:\n{selections}", self.var_name)
    }
}
impl std::error::Error for VariableCycleException {}
impl CortenQLException for VariableCycleException {}
