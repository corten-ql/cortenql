//! Lets tests look into an execution, and change parts of it. The library does not contain this.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::api::coordinate::Coordinate;
use crate::api::engine_value::EngineValue;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::resolvers::data_fetcher::DataFetchingEnvironment;
use crate::runtime::value::{Outcome, Value};

/// What the engine is about to do for the current object or field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Fetch the fields of an object.
    FetchObject,
    /// Fetch a field, or take its result from an earlier fetch.
    ExecuteField,
    /// Run the data fetcher of a field.
    FetchField,
    /// Make the response for an object.
    CompleteObject,
    /// Make the response for a field, whose result is there.
    CompleteField,
}

/// Runs in place of the data fetcher of a field.
pub type Fetcher = Arc<dyn Fn(&Arc<DataFetchingEnvironment>) -> Outcome<Value<EngineValue>> + Send + Sync>;
/// Called before each step. A failure fails the step.
type OnStep = Arc<dyn Fn(Step, &Arc<ExecutionParameters>) -> Outcome<()> + Send + Sync>;

/// By default, it changes nothing.
#[derive(Clone, Default)]
pub struct Probe {
    /// The data fetchers to replace, by type and field. Upstream, those of tests are part of the schema.
    pub fetchers: HashMap<Coordinate, Fetcher>,
    /// Whether no field is written straight into the response, not even one that is only read from memory.
    pub every_field_has_a_result: bool,
    /// The names of fields that a selective resolver is not told about, as if the engine had a mistake there.
    pub forgotten: HashSet<&'static str>,
    /// Told about each step.
    pub on_step: Option<OnStep>,
}
impl Probe {
    /// Tells the test about a step.
    pub fn step(&self, step: Step, parameters: &Arc<ExecutionParameters>) -> Outcome<()> {
        self.on_step.as_ref().map_or(Ok(()), |on_step| on_step(step, parameters))
    }
    /// What the test wants to run in place of the data fetcher of the field, if anything.
    pub fn fetcher(&self, environment: &DataFetchingEnvironment) -> Option<&Fetcher> {
        let type_name = environment.parameters.current_object_engine_result.object_type().name.as_str();
        self.fetchers.get(&Coordinate::new(type_name, environment.field.field_name().as_str()))
    }
}
