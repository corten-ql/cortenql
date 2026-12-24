// Ported from KotlinNodeResolverContractTest.kt, BatchResolverErrorHandlingContractTest.kt and
// BatchResolverExecutorTest.kt
use crate::api::batching::{batch_by_own_fields, selections};

use super::starwars::*;
use super::*;

fn with_film_nodes() -> Resolvers {
    module().node::<Film, _>(|ctx| async move {
        if ctx.id().internal_id() == "0" {
            return Err(failure("no such film"));
        }
        let title = format!("Film {}", ctx.id().internal_id());
        Film::builder(&ctx).id(ctx.id().clone()).title(title).build()
    })
}
fn nodes(type_name: &str, ids: &[&str], selections: &str) -> String {
    let ids: Vec<_> = ids.iter().map(|id| global_id(type_name, id)).collect();
    format!("{{ nodes(ids: {}) {{ {selections} }} }}", json!(ids))
}
/// A resolver for humans that has the ID as their name.
fn with_humans<O>(resolve: impl Fn(Vec<NodeContext<Human>>) -> O + Send + Sync + 'static) -> Resolvers
where
    O: Future<Output = Result<NodeResults<Human>>> + Send + 'static,
{
    module().batch_node::<Human, _>(resolve)
}
fn human(ctx: &NodeContext<Human>) -> Result<Human> {
    Human::builder(ctx).id(ctx.id().clone()).name(ctx.id().internal_id()).build()
}

#[tokio::test]
async fn the_node_field_uses_the_resolver() {
    let query = format!("{{ node(id: \"{}\") {{ id ... on Film {{ title }} }} }}", global_id("Film", "4"));
    let expected = json!({ "node": { "id": global_id("Film", "4"), "title": "Film 4" } });
    assert_eq!(expected, data(with_film_nodes(), &query).await);
}

#[tokio::test]
async fn a_reference_is_resolved_by_the_engine() {
    let module = with_film_nodes().field::<query::Film, _>(|ctx| async move {
        let film = ctx.node_ref(&ctx.arguments().id()?)?;
        assert_eq!(ctx.arguments().id()?, film.id_or_throw()?);
        let error = film.title().unwrap_err();
        assert!(error.to_string().contains("only id can be accessed on an unresolved Node reference"), "{error}");
        Ok(Some(film))
    });
    let query = |id: &str| format!("{{ film(id: \"{}\") {{ title }} }}", global_id("Film", id));
    assert_eq!(json!({ "film": { "title": "Film 5" } }), data(module.clone(), &query("5")).await);
    let Response { data, errors } = run(module, &query("0")).await;
    assert_eq!(json!({ "film": null }), data);
    assert_eq!(1, errors.len());
    assert!(errors[0].contains("no such film"), "{errors:?}");
}

#[tokio::test]
async fn a_resolver_cannot_give_a_reference() {
    let module = module().node::<Film, _>(|ctx| async move { ctx.node_ref(ctx.id()) });
    let Response { data, errors } = run(module, &nodes("Film", &["1"], "... on Film { title }")).await;
    assert_eq!(json!({ "nodes": [null] }), data);
    assert_eq!(1, errors.len());
    assert!(errors[0].contains("NodeReference returned from node resolver."), "{errors:?}");
}

#[tokio::test]
async fn a_batch_has_each_id_once() {
    let batches = Log::default();
    let seen = batches.clone();
    let module = with_humans(move |contexts| {
        seen.add(contexts.iter().map(|ctx| ctx.id().internal_id().to_owned()).collect::<Vec<_>>());
        async move { Ok(contexts.into_iter().rev().map(|ctx| (ctx.clone(), human(&ctx))).collect()) }
    });
    let expected = json!({ "nodes": [{ "name": "a" }, { "name": "b" }, { "name": "a" }] });
    assert_eq!(expected, data(module, &nodes("Human", &["a", "b", "a"], "... on Human { name }")).await);
    assert_eq!([vec!["a", "b"]], batches.take()[..]);
}

#[tokio::test]
async fn one_failed_node_does_not_affect_the_others() {
    let module = with_humans(|contexts| async move {
        let result = |ctx: NodeContext<Human>| {
            let result = if ctx.id().internal_id() == "a" { Err(failure("unknown")) } else { human(&ctx) };
            (ctx, result)
        };
        Ok(contexts.into_iter().map(result).collect())
    });
    let Response { data, errors } = run(module, &nodes("Human", &["a", "b"], "... on Human { name }")).await;
    assert_eq!(json!({ "nodes": [null, { "name": "b" }] }), data);
    assert_eq!(1, errors.len());
    assert!(errors[0].starts_with("nodes.0: ") && errors[0].contains("unknown"), "{errors:?}");
}

#[tokio::test]
async fn an_object_with_the_id_of_another_one_is_refused() {
    let module = with_humans(|contexts| async move {
        // The rows came in another order than the IDs.
        let rows: Vec<_> = contexts.iter().rev().map(human).collect();
        Ok(contexts.into_iter().zip(rows).collect())
    });
    let Response { data, errors } = run(module, &nodes("Human", &["a", "b", "c"], "id ... on Human { name }")).await;
    assert_eq!(json!({ "nodes": [null, { "id": global_id("Human", "b"), "name": "b" }, null] }), data);
    assert_eq!(2, errors.len());
    let expected =
        format!("was asked for the ID {} and gave the object {}", global_id("Human", "a"), global_id("Human", "c"));
    assert!(errors[0].contains(&expected), "{errors:?}");
}

#[tokio::test]
async fn a_batch_needs_a_result_for_each_node() {
    let module = with_humans(|contexts| async move {
        Ok(contexts.into_iter().skip(1).map(|ctx| (ctx.clone(), human(&ctx))).collect())
    });
    let Response { data, errors } = run(module, &nodes("Human", &["a", "b"], "... on Human { name }")).await;
    assert_eq!(json!({ "nodes": [null, null] }), data);
    let expected = "The batchResolve function in the Node resolver for Human was given a batch of size 2 but returned \
                    1 elements";
    assert_eq!(2, errors.len());
    assert!(errors.iter().all(|error| error.contains(expected)), "{errors:?}");
}

#[tokio::test]
async fn nodes_with_the_same_fields_can_be_resolved_together() {
    let groups = Log::default();
    let seen = groups.clone();
    let module = with_humans(move |contexts| {
        let seen = seen.clone();
        async move {
            assert!(selections(&contexts)?.contains(human::Name)?);
            batch_by_own_fields(contexts, |group| {
                let fields: Vec<_> = group.key.iter().map(|it| it.field_name.clone()).collect();
                seen.add((group.contexts.len(), fields.join(" ")));
                async move {
                    let human = |ctx: NodeContext<Human>| {
                        let human = human(&ctx).and_then(|human| human.to_builder().homeworld("Alderaan").build());
                        (ctx, human)
                    };
                    Ok(group.contexts.into_iter().map(human).collect())
                }
            })
            .await
        }
    });
    let [a, b, c] = ["a", "b", "c"].map(|id| global_id("Human", id));
    let query = format!(
        "{{ a: node(id: \"{a}\") {{ ... on Human {{ name }} }}
            b: node(id: \"{b}\") {{ ... on Human {{ name homeworld }} }}
            c: node(id: \"{c}\") {{ ... on Human {{ name }} }} }}"
    );
    let expected = json!({ "a": { "name": "a" }, "b": { "name": "b", "homeworld": "Alderaan" }, "c": { "name": "c" } });
    assert_eq!(expected, data(module, &query).await);
    assert_eq!([(2, "name".to_owned()), (1, "homeworld name".to_owned())], groups.take()[..]);
}

#[tokio::test]
async fn objects_say_which_type_they_have() {
    let module = with_film_nodes().field_with::<film::Summary, _>(
        || Requirements::query("node(id: $id) { __typename id }").with_variable(Variable::from_argument("id", "id")),
        |ctx| async move { Ok(ctx.query_value().await?.node()?.map(|node| node.base().type_name().to_owned())) },
    );
    // The field has no arguments, so this is refused when the service starts.
    let error = service([module]).await.err().unwrap();
    assert!(error.to_string().contains("id"), "{error}");
}
