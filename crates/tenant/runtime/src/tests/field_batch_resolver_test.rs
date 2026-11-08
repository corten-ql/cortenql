// Ported from KotlinFieldBatchResolverContractTest.kt and FieldBatchResolverExecutorImplTest.kt
use super::starwars::*;
use super::*;

const QUERY: &str = "{ search(filter: {}) { ... on Film { title rating } } }";

/// Films without IDs, and a resolver for their ratings.
fn with_ratings<O>(rate: impl Fn(Vec<FieldContext<film::Rating>>) -> O + Send + Sync + 'static) -> TenantModule
where
    O: Future<Output = Result<Vec<Result<Option<f64>>>>> + Send + 'static,
{
    module()
        .field::<query::Search, _>(|ctx| async move {
            let film = |title| Ok(Film::builder(&ctx).title(title).build()?.into());
            ["a", "bb", "ccc"].into_iter().map(film).collect()
        })
        .batch_field::<film::Rating, _>(|| Requirements::object("title"), rate)
}
fn ratings(response: &Response) -> Vec<&JsonValue> {
    response.data["search"].as_array().unwrap().iter().map(|film| &film["rating"]).collect()
}

#[tokio::test]
async fn all_objects_are_in_one_batch() {
    let sizes = Log::default();
    let seen = sizes.clone();
    let module = with_ratings(move |contexts| {
        seen.add(contexts.len());
        async move {
            let mut results = vec![];
            for ctx in contexts {
                results.push(Ok(ctx.object_value().await?.title()?.map(|title| title.len() as f64)));
            }
            Ok(results)
        }
    });
    let response = run(module, QUERY).await;
    assert_eq!([&json!(1.0), &json!(2.0), &json!(3.0)], ratings(&response)[..]);
    assert!(response.errors.is_empty());
    assert_eq!([3], sizes.take()[..]);
}

#[tokio::test]
async fn one_failed_item_does_not_affect_the_others() {
    let module = with_ratings(|_| async { Ok(vec![Ok(Some(1.0)), Err(failure("no rating")), Ok(None)]) });
    let response = run(module, QUERY).await;
    assert_eq!([&json!(1.0), &json!(null), &json!(null)], ratings(&response)[..]);
    assert_eq!(1, response.errors.len());
    let error = &response.errors[0];
    assert!(error.starts_with("search.1.rating: ") && error.contains("no rating"), "{error}");
}

#[tokio::test]
async fn a_failed_batch_fails_all_items() {
    let response = run(with_ratings(|_| async { Err(failure("no ratings")) }), QUERY).await;
    assert_eq!([&json!(null); 3], ratings(&response)[..]);
    assert_eq!(3, response.errors.len());
    assert!(response.errors.iter().all(|error| error.contains("no ratings")), "{:?}", response.errors);
}

#[tokio::test]
async fn there_has_to_be_a_result_for_each_item() {
    let response = run(with_ratings(|_| async { Ok(vec![Ok(None)]) }), QUERY).await;
    assert_eq!(3, response.errors.len());
    let expected = "The batchResolve function in the field resolver for Film.rating was given a batch of size 3 but \
                    returned 1 elements";
    assert!(response.errors[0].contains(expected), "{:?}", response.errors);
}
