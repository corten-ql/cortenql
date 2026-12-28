//! Runs the batch function of a node resolver and matches its results to the nodes that were asked for.
use std::collections::HashMap;
use std::fmt::Debug;
use std::future::Future;
use std::hash::Hash;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::exceptions::{handle_module_errors_result_async, ResolverException, UsageException};
use cortenql_errors::throwable::Throwable;
use futures_util::future::join_all;

use crate::api::support::unique_key_partition::partition_by_unique_key;

/// One node that a batch resolver gets.
#[derive(Debug, Clone)]
pub struct NodeBatchContext<C> {
    /// What the resolver gets for this node.
    pub context: C,
    /// The ID of the node within its type. A batch has each ID once.
    pub internal_id: String,
}

/// Runs the batch function of a node resolver, and gives one result for each input, in order.
///
/// A batch never has the same ID twice. If an ID occurs more often, there are several batches, which
/// run concurrently. If a batch fails, or if it does not return exactly its contexts, that is the
/// result for all its inputs.
pub async fn execute_node_batch<C, V, R, F>(
    inputs: Vec<NodeBatchContext<C>>,
    type_name: &str,
    invoke: impl Fn(Vec<C>) -> F,
    unwrap: impl Fn(V) -> Result<R, Throwable>,
) -> Vec<Result<R, Throwable>>
where
    C: Clone + Eq + Hash + Debug,
    F: Future<Output = Result<IndexMap<C, V>, Throwable>>,
{
    let mut results: Vec<_> = inputs.iter().map(|_| None).collect();
    let groups = partition_by_unique_key(inputs.into_iter().enumerate(), |(_, input)| input.internal_id.clone());
    let batches = groups.into_iter().map(|group| execute_group(group, type_name, &invoke, &unwrap));
    for (index, result) in join_all(batches).await.into_iter().flatten() {
        results[index] = Some(result);
    }
    results.into_iter().map(|result| result.expect("every input is in a group")).collect()
}

/// Calls the batch function for inputs that all have another ID. Gives the result of each input with its index.
async fn execute_group<C, V, R, F>(
    group: Vec<(usize, NodeBatchContext<C>)>,
    type_name: &str,
    invoke: &impl Fn(Vec<C>) -> F,
    unwrap: &impl Fn(V) -> Result<R, Throwable>,
) -> Vec<(usize, Result<R, Throwable>)>
where
    C: Clone + Eq + Hash + Debug,
    F: Future<Output = Result<IndexMap<C, V>, Throwable>>,
{
    let contexts: Vec<_> = group.iter().map(|(_, input)| input.context.clone()).collect();
    let values = handle_module_errors_result_async(type_name, async {
        let values = invoke(contexts.clone()).await?;
        values_in_order(&contexts, values, type_name)
    })
    .await;
    let indices = group.into_iter().map(|(index, _)| index);
    match values {
        Ok(values) => indices.zip(values.into_iter().map(unwrap)).collect(),
        Err(error) => indices.map(|index| (index, Err(error.clone()))).collect(),
    }
}

/// The values in the order of the contexts. Fails if there is not exactly one value for each context.
fn values_in_order<C: Eq + Hash + Debug, V>(
    contexts: &[C],
    values: IndexMap<C, V>,
    type_name: &str,
) -> Result<Vec<V>, Throwable> {
    let invalid = |problem: String| {
        let message = format!("The batchResolve function in the Node resolver for {type_name} {problem}");
        Throwable::from(ResolverException::new(UsageException::new(message, None).into(), type_name))
    };
    if contexts.len() != values.len() {
        let (given, returned) = (contexts.len(), values.len());
        return Err(invalid(format!("was given a batch of size {given} but returned {returned} elements")));
    }
    let indices: HashMap<_, _> = contexts.iter().enumerate().map(|(index, context)| (context, index)).collect();
    let mut ordered: Vec<_> = contexts.iter().map(|_| None).collect();
    for (context, value) in values {
        let Some(index) = indices.get(&context) else {
            return Err(invalid(format!("returned a context that was not in the input context list: {context:?}")));
        };
        ordered[*index] = Some(value);
    }
    Ok(ordered.into_iter().flatten().collect())
}
