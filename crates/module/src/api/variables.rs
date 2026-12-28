//! [`Variables`]: the values of the variables of an operation or of required selections.
use std::fmt;

use cortenql_engine::api::JsonMap;
use cortenql_errors::throwable::Throwable;
use serde_json::Value;

use crate::api::context::Context;
use crate::api::input_value::InputValue;

/// Converts one value to its internal form, once the context is known.
type Convert = Box<dyn FnOnce(&Context) -> Result<Value, Throwable> + Send>;

/// The values of the variables of an operation or of required selections. They can be scalars,
/// enums, global IDs, input objects and lists of those.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// # async fn example(ctx: FieldContext<mutation::RenameCharacter>, mutation: &str) -> Result<()> {
/// let variables = Variables::new().with("id", ctx.arguments().id()?).with("name", ctx.arguments().name()?);
/// let result: Mutation = ctx.mutation(mutation, variables).await?;
/// # Ok(())
/// # }
/// # fn main() {}
/// ```
#[derive(Default)]
pub struct Variables(Vec<(String, Convert)>);
impl Variables {
    /// No variables.
    pub fn new() -> Self {
        Self::default()
    }
    /// Adds the variable `name`, without the `$`. A later value for the same name replaces an earlier one.
    pub fn with(mut self, name: impl Into<String>, value: impl InputValue + 'static) -> Self {
        self.0.push((name.into(), Box::new(move |context| value.to_json(context))));
        self
    }
    /// The values by name, in their internal form. Fails if a value can not be converted, such as a float that
    /// is not finite.
    pub fn into_data(self, context: &Context) -> Result<JsonMap, Throwable> {
        self.0.into_iter().map(|(name, convert)| Ok((name, convert(context)?))).collect()
    }
}
impl fmt::Debug for Variables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.0.iter().map(|(name, _)| name)).finish()
    }
}
