//! Splits a batch of nodes into groups with similar selections, for resolvers that fetch only what
//! is selected.
use std::collections::{BTreeSet, HashSet};
use std::future::Future;
use std::hash::Hash;
use std::sync::{Mutex, PoisonError};

use apollo_compiler::collections::IndexMap;
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_errors::types::result_of_module_call_async;
use futures_util::future::join_all;

use crate::api::resolver::{NodeResults, SelectiveNode};
use crate::api::resolver_context::NodeContext;
use crate::api::selection_set::{FieldCoordinate, SelectionSet, SelectionStructure};

/// Some contexts of a batch that have the same key, in the order of the batch.
pub struct Group<T, K> {
    /// The contexts of the group. `resolve` may only return results for these.
    pub contexts: Vec<NodeContext<T>>,
    /// What `group_by` returned for every context of the group.
    pub key: K,
    /// Whatever any of the contexts selects.
    pub selections: SelectionSet<T>,
}

/// What any of the contexts selects, for a batch resolver that fetches the same fields for all of its nodes.
/// Fails with an `InvalidArgumentError` if there are no contexts.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// #[resolver]
/// async fn product_node(contexts: BatchNodeContext<Product>) -> BatchNodeResult<Product> {
///     // The type has `isSelective: true`, so the resolver can leave out what nobody selects.
///     let needs_prices = cortenql::batching::selections(&contexts)?.contains(product::Price)?;
///     contexts.resolve_each(|ctx| {
///         let product = Product::builder(ctx).id(ctx.id().clone());
///         if needs_prices { product.price(100).build() } else { product.build() }
///     })
/// }
/// # fn main() {}
/// ```
pub fn selections<T: SelectiveNode>(contexts: &[NodeContext<T>]) -> Result<SelectionSet<T>, Error> {
    if contexts.is_empty() {
        let message = "Cannot construct a batch selection view from an empty context list";
        return Err(InvalidArgumentError(message.into()).into());
    }
    Ok(SelectionSet::any(contexts.iter().map(|context| context.selections())))
}

/// Selections whose structure was worked out before.
struct Known<T> {
    selections: SelectionSet<T>,
    structure: BTreeSet<SelectionStructure>,
}

/// Calls `resolve` once for each set of contexts with equal selections, at all depths. See
/// [`batch_by_custom_grouping`].
pub async fn batch_by_same_selection<T: SelectiveNode, F>(
    contexts: Vec<NodeContext<T>>,
    resolve: impl Fn(Group<T, BTreeSet<SelectionStructure>>) -> F,
) -> Result<NodeResults<T>, Error>
where
    F: Future<Output = Result<NodeResults<T>, Error>>,
{
    // The nodes of a list have the same selections, and the structure of those takes the most time here.
    let known = Mutex::new(Vec::<Known<T>>::new());
    let structure = |selections: &SelectionSet<T>| {
        let mut known = known.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(same) = known.iter().find(|known| known.selections == *selections) {
            return Ok(same.structure.clone());
        }
        let structure = selections.structure()?;
        known.push(Known { selections: selections.clone(), structure: structure.clone() });
        Ok(structure)
    };
    batch_by_custom_grouping(contexts, structure, resolve).await
}

/// Calls `resolve` once for each set of contexts that select the same fields on the node. What they
/// select within those fields can differ. See [`batch_by_custom_grouping`].
pub async fn batch_by_own_fields<T: SelectiveNode, F>(
    contexts: Vec<NodeContext<T>>,
    resolve: impl Fn(Group<T, BTreeSet<FieldCoordinate>>) -> F,
) -> Result<NodeResults<T>, Error>
where
    F: Future<Output = Result<NodeResults<T>, Error>>,
{
    batch_by_custom_grouping(contexts, |selections| Ok(selections.selected_field_coordinates()), resolve).await
}

/// Calls `resolve` once for each set of contexts with the same key, concurrently.
///
/// If `resolve` fails or panics for a group, or returns a context that is not in the group, that is the
/// result for all contexts of the group. Contexts that `resolve` leaves out stay left out.
pub async fn batch_by_custom_grouping<T: SelectiveNode, K: Clone + Eq + Hash, F>(
    contexts: Vec<NodeContext<T>>,
    group_by: impl Fn(&SelectionSet<T>) -> Result<K, Error>,
    resolve: impl Fn(Group<T, K>) -> F,
) -> Result<NodeResults<T>, Error>
where
    F: Future<Output = Result<NodeResults<T>, Error>>,
{
    let mut groups: IndexMap<K, Vec<NodeContext<T>>> = IndexMap::default();
    for context in contexts {
        groups.entry(group_by(&context.selections())?).or_default().push(context);
    }
    let results = groups.into_iter().map(|(key, contexts)| resolve_group(key, contexts, &resolve));
    Ok(join_all(results).await.into_iter().flatten().collect())
}

/// Calls `resolve` for one group. If that fails, the failure is the result for each context of the group.
async fn resolve_group<T: SelectiveNode, K, F>(
    key: K,
    contexts: Vec<NodeContext<T>>,
    resolve: &impl Fn(Group<T, K>) -> F,
) -> NodeResults<T>
where
    F: Future<Output = Result<NodeResults<T>, Error>>,
{
    let selections = SelectionSet::any(contexts.iter().map(|context| context.selections()));
    let group = Group { contexts: contexts.clone(), key, selections };
    let results = result_of_module_call_async(async { resolve(group).await }).await;
    match results.and_then(|results| check_members(&contexts, results)) {
        Ok(results) => results,
        Err(error) => contexts.into_iter().map(|context| (context, Err(error.clone()))).collect(),
    }
}

/// Fails if there is a result for a context that is not in the group.
fn check_members<T: SelectiveNode>(
    contexts: &[NodeContext<T>],
    results: NodeResults<T>,
) -> Result<NodeResults<T>, Error> {
    let members: HashSet<_> = contexts.iter().collect();
    if !results.keys().all(|context| members.contains(context)) {
        let message = "Batch group returned a context that was not a member of that group";
        return Err(InvalidArgumentError(message.into()).into());
    }
    Ok(results)
}
