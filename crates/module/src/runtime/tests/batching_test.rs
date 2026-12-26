// Ported from BatchingTest.kt. A timeout is an ordinary error here, and dropping the future cancels it.
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::api::batching::*;

use super::starwars::*;
use super::*;

type Contexts = Vec<NodeContext<Human>>;

/// Calls `check` with the contexts of a batch, which has a human for each ID with its selections.
async fn with_batch<O>(humans: &[(&str, &str)], check: impl Fn(Contexts) -> O + Send + Sync + 'static)
where
    O: Future<Output = ()> + Send + 'static,
{
    let checked = Log::default();
    let seen = checked.clone();
    let check = Arc::new(check);
    let module = module().batch_node::<Human, _>(move |contexts| {
        let (seen, check) = (seen.clone(), check.clone());
        async move {
            check(contexts.clone()).await;
            seen.add(contexts.len());
            Ok(contexts.into_iter().map(|ctx| (ctx.clone(), human(&ctx))).collect())
        }
    });
    let node = |(id, selections): &(&str, &str)| {
        format!("{id}: node(id: \"{}\") {{ ... on Human {{ {selections} }} }}", global_id("Human", id))
    };
    let nodes: Vec<_> = humans.iter().map(node).collect();
    data(module, &format!("{{ {} }}", nodes.join(" "))).await;
    assert_eq!([humans.len()], checked.take()[..]);
}
fn human(ctx: &NodeContext<Human>) -> Result<Human> {
    Human::builder(ctx).id(ctx.id().clone()).name(ctx.id().internal_id()).build()
}
fn all(contexts: Contexts) -> NodeResults<Human> {
    contexts.into_iter().map(|ctx| (ctx.clone(), human(&ctx))).collect()
}
fn ids(contexts: &Contexts) -> String {
    contexts.iter().map(|ctx| ctx.id().internal_id()).collect()
}
/// The ID of each context with its name or its error, sorted.
fn shown(results: &NodeResults<Human>) -> Vec<String> {
    let result = |(ctx, result): (&NodeContext<Human>, &Result<Human>)| {
        let result = match result {
            Ok(human) => human.name_or_throw().unwrap().unwrap(),
            Err(error) => (**error).to_string(),
        };
        format!("{}: {result}", ctx.id().internal_id())
    };
    let mut results: Vec<_> = results.iter().map(result).collect();
    results.sort();
    results
}

const NESTED: [(&str, &str); 3] =
    [("a", "name friends { name }"), ("b", "name friends { id }"), ("c", "n: name friends { other: name }")];

#[tokio::test]
async fn equal_selections_share_a_call() {
    with_batch(&NESTED, |contexts| async {
        let groups = Log::default();
        // Contexts that are left out stay left out.
        let results = batch_by_same_selection(contexts, |group| {
            groups.add(ids(&group.contexts));
            async { Ok(all(group.contexts.into_iter().take(1).collect())) }
        });
        assert_eq!(["a: a", "b: b"], shown(&results.await.unwrap())[..]);
        assert_eq!(["ac", "b"], groups.take()[..]);
    })
    .await;
}

/// The work must not be multiplied by the number of aliases at each level, which would take hours here.
#[tokio::test]
async fn fields_with_many_aliases_are_compared_quickly() {
    let nested = (0..6).fold("name".to_owned(), |below, _| {
        let friends = ["a", "b", "c"].map(|alias| format!("{alias}: friends {{ ... on Human {{ {below} }} }}"));
        friends.join(" ")
    });
    with_batch(&[("a", &nested)], |contexts| async {
        let results = batch_by_same_selection(contexts, |group| async { Ok(all(group.contexts)) });
        assert_eq!(1, results.await.unwrap().len());
    })
    .await;
}

#[tokio::test]
async fn own_fields_ignore_what_is_selected_below_them() {
    with_batch(&NESTED, |contexts| async {
        let groups = Log::default();
        let results = batch_by_own_fields(contexts, |group| {
            groups.add(ids(&group.contexts));
            let friends = group.selections.selection_set_for(human::Friends).unwrap();
            assert!(friends.contains(character::Name).unwrap() && friends.contains(character::Id).unwrap());
            async { Ok(all(group.contexts)) }
        });
        assert_eq!(3, results.await.unwrap().len());
        assert_eq!(["abc"], groups.take()[..]);
    })
    .await;
}

#[tokio::test]
async fn groups_can_have_any_key() {
    let humans = [("a", "homeworld"), ("b", "name"), ("c", "name homeworld")];
    with_batch(&humans, |contexts| async {
        let groups = Log::default();
        let results = batch_by_custom_grouping(
            contexts,
            |selections| selections.contains(human::Homeworld),
            |group| {
                groups.add((group.key, ids(&group.contexts)));
                async { Ok(NodeResults::default()) }
            },
        );
        assert!(results.await.unwrap().is_empty());
        assert_eq!([(true, "ac".to_owned()), (false, "b".to_owned())], groups.take()[..]);
    })
    .await;
}

const TWO_GROUPS: [(&str, &str); 3] = [("a", "name"), ("b", "homeworld"), ("c", "name")];

#[tokio::test]
async fn a_failed_group_does_not_affect_the_others() {
    with_batch(&TWO_GROUPS, |contexts| async {
        let results = batch_by_same_selection(contexts, |group| async {
            if group.contexts.len() == 2 {
                return Err(failure("backend unavailable"));
            }
            tokio::task::yield_now().await;
            Ok(all(group.contexts))
        });
        let expected = ["a: backend unavailable", "b: b", "c: backend unavailable"];
        assert_eq!(expected, shown(&results.await.unwrap())[..]);
    })
    .await;
}

/// The panic used to end the whole batch.
#[tokio::test]
async fn a_group_that_panics_does_not_affect_the_others() {
    with_batch(&TWO_GROUPS, |contexts| async {
        let results = batch_by_same_selection(contexts, |group| async {
            assert!(group.contexts.len() < 2, "too many");
            Ok(all(group.contexts))
        });
        assert_eq!(["a: too many", "b: b", "c: too many"], shown(&results.await.unwrap())[..]);
    })
    .await;
}

#[tokio::test]
async fn a_group_cannot_answer_for_another_one() {
    with_batch(&TWO_GROUPS, |contexts| async {
        let of_b = contexts[1].clone();
        let results = batch_by_same_selection(contexts, |_| async { Ok(all(vec![of_b.clone()])) });
        let error = "Batch group returned a context that was not a member of that group";
        assert_eq!([format!("a: {error}"), "b: b".into(), format!("c: {error}")], shown(&results.await.unwrap())[..]);
    })
    .await;
}

#[tokio::test]
async fn a_key_that_cannot_be_determined_fails_the_batch() {
    with_batch(&TWO_GROUPS, |contexts| async {
        let calls = Log::default();
        let results = batch_by_custom_grouping(
            contexts,
            |_| -> Result<()> { Err(failure("bad grouping key")) },
            |group| {
                calls.add(());
                async { Ok(all(group.contexts)) }
            },
        );
        assert_eq!("bad grouping key", (*results.await.err().unwrap()).to_string());
        assert!(calls.take().is_empty());
    })
    .await;
}

#[tokio::test]
async fn groups_are_resolved_concurrently() {
    with_batch(&TWO_GROUPS, |contexts| async {
        let (running, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let results = batch_by_same_selection(contexts, |group| async {
            most.fetch_max(running.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            tokio::task::yield_now().await;
            running.fetch_sub(1, Ordering::SeqCst);
            Ok(all(group.contexts))
        });
        assert_eq!(3, results.await.unwrap().len());
        assert_eq!(2, most.load(Ordering::SeqCst));
    })
    .await;
}

#[tokio::test]
async fn the_selections_of_a_batch_have_what_any_context_selects() {
    let humans = [("a", "name friends { ... on Droid { function } }"), ("b", "homeworld")];
    with_batch(&humans, |contexts| async move {
        let all = selections(&contexts).unwrap();
        assert!(all.contains(human::Name).unwrap() && all.contains(human::Homeworld).unwrap());
        assert!(!all.contains(human::Scores).unwrap());
        let friends = all.selection_set_for(human::Friends).unwrap();
        assert!(friends.requests_type::<Droid>().unwrap() && friends.contains(droid::Function).unwrap());
        assert!(!friends.requests_type::<Human>().unwrap());
    })
    .await;
}

#[tokio::test]
async fn an_empty_batch_has_no_groups() {
    let calls = Log::default();
    let results = batch_by_same_selection::<Human, _>(vec![], |group| {
        calls.add(());
        async { Ok(all(group.contexts)) }
    });
    assert!(results.await.unwrap().is_empty());
    assert!(calls.take().is_empty());
    let error = selections::<Human>(&[]).err().unwrap();
    assert_eq!("Cannot construct a batch selection view from an empty context list", (*error).to_string());
}
