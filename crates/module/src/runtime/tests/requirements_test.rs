// Ported from KotlinQuerySelectionsContractTest.kt, KotlinSyncObjectValueAccessContractTest.kt,
// KotlinVariablesProviderContractTest.kt, VariablesProviderExecutorTest.kt and the named fragment contract tests
use crate::api::input::NoArguments;
use crate::api::variables::Variables;

use super::starwars::*;
use super::*;

/// `Query.search` finds as many films as its limit says.
fn with_search() -> Resolvers {
    module()
        .field::<query::Film, _>(|ctx| async move {
            Film::builder(&ctx).id(ctx.arguments().id()?).title("A").type_("film").build().map(Some)
        })
        .field::<query::Search, _>(|ctx| async move {
            let film = |i| Ok(Film::builder(&ctx).title(format!("Film {i}")).build()?.into());
            (0..ctx.arguments().limit()?).map(film).collect()
        })
}
fn film(fields: &str) -> String {
    format!("{{ film(id: \"{}\") {{ {fields} }} }}", global_id("Film", "1"))
}
async fn summary(module: Resolvers) -> JsonValue {
    data(module, &film("summary")).await["film"]["summary"].take()
}

#[tokio::test]
async fn fields_of_the_object_and_of_the_query_type() {
    let module = with_search().field_with::<film::Summary, _>(
        || {
            Requirements::object("title kind: type")
                .and_query("search(filter: {}, limit: $limit) { ... on Film { title } }")
                .with_variables_provider(VariablesProvider::new(&["limit: Int!"], |_| async {
                    Ok(Variables::new().with("limit", 2))
                }))
        },
        |ctx| async move {
            use crate::api::object::Object;
            let film = ctx.object_value().await?;
            let found = ctx.query_value().await?.search()?.unwrap_or_default();
            let kind = film.get_alias(film::Type, "kind")?.unwrap();
            Ok(Some(format!("{} is a {kind} and not one of {}", film.title_or_throw()?, found.len())))
        },
    );
    assert_eq!(json!("A is a film and not one of 2"), summary(module).await);
}

#[tokio::test]
async fn fields_that_are_not_required_cannot_be_read() {
    let module = with_search().field_with::<film::Summary, _>(
        || Requirements::object("title"),
        |ctx| async move { ctx.object_value().await?.type_() },
    );
    let Response { data, errors } = run(module, &film("type summary")).await;
    assert_eq!(json!({ "film": { "type": "film", "summary": null } }), data);
    assert_eq!(1, errors.len());
    assert!(errors[0].starts_with("film.summary: ") && errors[0].contains("type"), "{errors:?}");
}

#[tokio::test]
async fn soft_getters_give_none_for_failed_fields() {
    let module = |is_strict: bool| {
        with_search()
            .field::<film::Characters, _>(|_| async { Err(failure("no characters")) })
            .field_with::<film::Summary, _>(
                || Requirements::object("characters { name }"),
                move |ctx| async move {
                    let film = ctx.object_value().await?;
                    let characters = if is_strict { film.characters_or_throw()? } else { film.characters()? };
                    Ok(Some(format!("{}", characters.is_none())))
                },
            )
    };
    assert_eq!(json!("true"), summary(module(false)).await);
    let Response { data, errors } = run(module(true), &film("summary")).await;
    assert_eq!(json!({ "film": { "summary": null } }), data);
    assert!(errors.iter().any(|error| error.contains("no characters")), "{errors:?}");
}

/// A field that failed is `None` for a soft getter. One that another resolver left out is a mistake, which it must show.
#[tokio::test]
async fn getters_fail_for_fields_that_another_resolver_left_out() {
    for is_strict in [false, true] {
        let module = with_search().field_with::<film::Summary, _>(
            || Requirements::object("episode"),
            move |ctx| async move {
                let film = ctx.object_value().await?;
                let episode = if is_strict { film.episode_or_throw()? } else { film.episode()? };
                Ok(Some(format!("{}", episode.is_none())))
            },
        );
        let Response { data, errors } = run(module, &film("episode summary")).await;
        assert_eq!(json!({ "film": { "episode": null, "summary": null } }), data);
        assert_eq!(1, errors.len());
        let expected = "A required value could not be read";
        assert!(errors[0].starts_with("film.summary: ") && errors[0].contains(expected), "{errors:?}");
    }
}

#[tokio::test]
async fn variables_can_come_from_arguments_and_fields() {
    let module = with_search().field_with::<film::Characters, _>(
        || {
            Requirements::query("search(filter: { text: $text }, limit: $limit) { __typename }")
                .and_object("title")
                .with_variable(Variable::from_argument("limit", "limit"))
                .with_variable(Variable::from_object_field("text", "title"))
        },
        |ctx| async move {
            let count = ctx.query_value().await?.search()?.unwrap_or_default().len();
            let droid = |i| Ok(Droid::builder(&ctx).name(format!("{i}")).build()?.into());
            (0..count).map(droid).collect::<Result<_>>().map(Some)
        },
    );
    let expected = json!({ "film": { "characters": [{ "name": "0" }, { "name": "1" }, { "name": "2" }] } });
    assert_eq!(expected, data(module, &film("characters(limit: 3) { name }")).await);
}

#[tokio::test]
async fn a_variables_provider_must_give_the_declared_variables() {
    let module = |variables: fn() -> Variables| {
        with_search().field_with::<film::Summary, _>(
            move || {
                let provider = VariablesProvider::new(&["limit: Int!"], move |_| async move { Ok(variables()) });
                Requirements::<NoArguments>::query("search(filter: {}, limit: $limit) { __typename }")
                    .with_variables_provider(provider)
            },
            |ctx| async move {
                ctx.query_value().await?;
                Ok(None)
            },
        )
    };
    let Response { errors, .. } = run(module(|| Variables::new().with("other", 1)), &film("summary")).await;
    let expected = "VariablesProvider returned invalid variables. Extra keys: other. Missing keys: limit.";
    assert!(errors.iter().any(|error| error.contains(expected)), "{errors:?}");
    assert_eq!(json!(null), summary(module(|| Variables::new().with("limit", 1))).await);
}

/// The argument that gets the variable can be nullable, and would take the null.
#[tokio::test]
async fn a_variables_provider_must_give_values_of_the_declared_types() {
    let summary_of = |variables: fn() -> Variables| async move {
        let module = with_search().field_with::<film::Summary, _>(
            move || {
                let provider = VariablesProvider::new(&["text: String!"], move |_| async move { Ok(variables()) });
                Requirements::<NoArguments>::query("search(filter: { text: $text }, limit: 1) { __typename }")
                    .with_variables_provider(provider)
            },
            |ctx| async move { Ok(Some(ctx.query_value().await?.search()?.unwrap_or_default().len().to_string())) },
        );
        run(module, &film("summary")).await
    };
    let Response { data, errors } = summary_of(|| Variables::new().with("text", None::<String>)).await;
    assert_eq!(json!({ "film": { "summary": null } }), data);
    assert!(errors.iter().any(|error| error.contains("text")), "{errors:?}");
    let Response { data, errors } = summary_of(|| Variables::new().with("text", "a".to_owned())).await;
    assert_eq!((json!({ "film": { "summary": "1" } }), Vec::<String>::new()), (data, errors));
}

/// The values can have any type that is allowed for inputs.
#[tokio::test]
async fn a_variables_provider_can_give_nested_inputs_and_ids() {
    let seen = Log::default();
    let log = seen.clone();
    let module = module()
        .field::<query::Film, _>(|ctx| async move { Film::builder(&ctx).title("A").build().map(Some) })
        .field::<query::Search, _>(move |ctx| {
            log.add(crate::api::json::input_to_json(&ctx, &ctx.arguments().filter().unwrap()).unwrap());
            async { Ok(vec![]) }
        })
        .field_with::<film::Summary, _>(
            || {
                let types = ["filter: SearchFilter!", "ids: [ID!]", "text: String"];
                let provider = VariablesProvider::new(&types, |ctx| async move {
                    let ids = vec![ctx.global_id_for::<Droid>("r2").cast::<Character>()];
                    let nested = SearchFilter::builder(&ctx).episode(Episode::Empire).ids(ids.clone()).build()?;
                    let filter = SearchFilter::builder(&ctx).text("a".to_owned()).nested(nested).build()?;
                    Ok(Variables::new().with("filter", filter).with("ids", ids).with("text", None::<String>))
                });
                let query = "a: search(filter: $filter) { __typename }
                    b: search(filter: { ids: $ids, text: $text }) { __typename }";
                Requirements::query(query).with_variables_provider(provider)
            },
            |ctx| async move {
                ctx.query_value().await?;
                Ok(None)
            },
        );
    assert_eq!(json!(null), summary(module).await);
    let ids = json!([global_id("Droid", "r2")]);
    let mut seen = seen.take();
    seen.sort_by_key(|filter| filter.get("nested").is_none());
    let nested = json!({ "__typename": "SearchFilter", "episode": "EMPIRE", "ids": ids });
    let a = json!({ "__typename": "SearchFilter", "text": "a", "episode": "JEDI", "nested": nested });
    let b = json!({ "__typename": "SearchFilter", "text": null, "episode": "JEDI", "ids": ids });
    assert_eq!([a, b], seen[..]);
}

#[tokio::test]
async fn a_failed_variables_provider_only_fails_its_field() {
    let module = with_search().field_with::<film::Summary, _>(
        || {
            let provider = VariablesProvider::new(&["limit: Int!"], |_| async { Err(failure("no limit")) });
            Requirements::query("search(filter: {}, limit: $limit) { __typename }").with_variables_provider(provider)
        },
        |ctx| async move {
            ctx.query_value().await?;
            Ok(None)
        },
    );
    let Response { data, errors } = run(module, &film("title summary")).await;
    assert_eq!(json!({ "film": { "title": "A", "summary": null } }), data);
    assert_eq!(1, errors.len(), "{errors:?}");
    assert!(errors[0].starts_with("film.summary: ") && errors[0].contains("no limit"), "{errors:?}");
}

/// Upstream only checks the form. Its tests for the type itself are disabled.
#[tokio::test]
async fn variables_providers_with_wrong_types_are_refused_at_startup() {
    for (types, expected) in [
        ("", "limit"),
        ("limit", "Invalid @Variables entry 'limit'"),
        ("limit Int! invalid", "Invalid @Variables entry 'limit Int! invalid'"),
        ("limit: Int!!", "The variable 'limit' has the invalid type 'Int!!'"),
        ("limit: [Nope!]!", "the variable is declared as '[Nope!]!' but is used in"),
        ("limit: String!", "the variable is declared as 'String!' but is used in"),
    ] {
        let module = with_search().field_with::<film::Summary, _>(
            move || {
                let provider = VariablesProvider::new(&[types], |_| async { Ok(Variables::new().with("limit", 1)) });
                let query = "search(filter: {}, limit: $limit) { __typename }";
                Requirements::query(query).with_variables_provider(provider)
            },
            |_| async { Ok(None) },
        );
        let Err(error) = service([module]).await else { panic!("{types} was accepted") };
        let error = causes(error);
        assert!(error.contains("GraphQLBuildError") && error.contains(expected), "{types}: {error}");
    }
}

/// Upstream: "no selections returns empty despite declarations".
#[tokio::test]
async fn a_variables_provider_without_selections_is_ignored() {
    let module = with_search().field_with::<film::Summary, _>(
        || {
            let provider = VariablesProvider::new(&["limit: Int!"], |_| async { panic!("is not called") });
            Requirements::default().with_variables_provider(provider)
        },
        |_| async { Ok(Some("a summary".into())) },
    );
    assert_eq!(json!("a summary"), summary(module).await);
}

#[tokio::test]
async fn variables_without_a_source_or_use_are_refused_at_startup() {
    let build = |requires: fn() -> Requirements<NoArguments>| async move {
        let module = with_search().field_with::<film::Summary, _>(requires, |_| async { Ok(None) });
        causes(service([module]).await.err().unwrap())
    };
    let error = build(|| Requirements::query("search(filter: {}, limit: $limit) { __typename }")).await;
    assert!(error.contains("limit"), "{error}");
    let error = build(|| Requirements::object("title").with_variable(Variable::from_argument("unused", "a"))).await;
    assert!(error.contains("unused"), "{error}");
    let error = build(|| Requirements::object("title {")).await;
    assert!(!error.is_empty());
}

#[tokio::test]
async fn named_fragments_of_the_module() {
    for requires in [
        || Requirements::object("...Basics"),
        || Requirements::object("fragment _ on Film { ...Basics }"),
        || Requirements::object("fragment Main on Film { ...Own } fragment Own on Film { ...Basics }"),
    ] {
        let module = with_search()
            .with_named_fragments("fragment Basics on Film { title ...Kind } fragment Kind on Film { type }")
            .field_with::<film::Summary, _>(requires, |ctx| async move {
                let film = ctx.object_value().await?;
                Ok(Some(format!("{} {}", film.title_or_throw()?, film.type_or_throw()?.unwrap())))
            });
        assert_eq!(json!("A film"), summary(module).await);
    }
}

/// Also if nothing uses the fragment.
#[tokio::test]
async fn mistakes_in_named_fragments_are_found_at_startup() {
    for (document, expected) in [
        ("fragment A on Film { nope }", "Field 'nope' in type 'Film' is undefined"),
        ("fragment A on Nope { title }", "Nope"),
        ("fragment A on Film { ...A }", "Fragment cycles not allowed"),
        ("fragment A on Film { title } fragment A on Film { type }", "more than one fragment named 'A'"),
        ("fragment Main on Film { title }", "a fragment named 'Main'"),
        ("fragment A on Film { title", "a named fragment with a mistake: InvalidSyntaxException"),
        ("{ film { title } }", "something else among its named fragments"),
    ] {
        let Err(error) = service([with_search().with_named_fragments(document)]).await else {
            panic!("{document} was accepted")
        };
        let error = causes(error);
        assert!(error.contains(expected) && error.contains("odule '"), "{document}: {error}");
    }
}

#[tokio::test]
async fn the_caller_is_the_resolver_that_requires_a_field() {
    let callers = Log::default();
    let seen = callers.clone();
    let module = with_search()
        .field::<query::Echo, _>(move |ctx| {
            seen.add(ctx.caller().is_some());
            async { Ok(None) }
        })
        .field_with::<film::Summary, _>(
            || Requirements::query("echo { int }"),
            |ctx| async move { ctx.query_value().await?.echo().map(|_| None) },
        );
    data(module.clone(), "{ echo { int } }").await;
    assert_eq!([false], callers.take()[..]);
    summary(module).await;
    assert_eq!([true], callers.take()[..]);
}
