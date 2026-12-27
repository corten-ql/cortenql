// Ported from KotlinSubqueryExecutionContractTest.kt and EngineExecutionContextWrapperImplTest.kt
use crate::api::json::object_to_json;
use crate::api::object_builder::ObjectBuilder;
use crate::api::variables::Variables;

use super::starwars::*;
use super::*;

/// `Query.film` has the number of its ID as title. `Film.summary` is up to the test.
fn with_summary<O>(resolve: impl Fn(FieldContext<film::Summary>) -> O + Send + Sync + 'static) -> Resolvers
where
    O: Future<Output = Result<Option<String>>> + Send + 'static,
{
    module()
        .field::<query::Film, _>(|ctx| async move {
            let id = ctx.arguments().id()?;
            let title = id.internal_id().to_owned();
            Film::builder(&ctx).id(id).title(title).build().map(Some)
        })
        .field::<film::Summary, _>(resolve)
}
fn summary() -> String {
    format!("{{ film(id: \"{}\") {{ summary }} }}", global_id("Film", "1"))
}

#[tokio::test]
async fn a_query_with_variables() {
    let module = with_summary(|ctx| async move {
        let variables = Variables::new().with("id", ctx.global_id_for::<Film>("7"));
        let query = "query ($id: ID!) { film(id: $id) { ...F } } fragment F on Film { title }";
        let query: Query = ctx.query(query, variables).await?;
        query.film()?.map(|film| film.title_or_throw()).transpose()
    });
    assert_eq!(json!({ "film": { "summary": "7" } }), data(module, &summary()).await);
}

#[tokio::test]
async fn variables_have_the_default_values_of_the_query() {
    let run = |id: Option<&'static str>| async move {
        let module = with_summary(move |ctx| async move {
            let query = format!("query ($id: ID! = \"{}\") {{ film(id: $id) {{ title }} }}", global_id("Film", "5"));
            let variables = id.into_iter().map(|id| ctx.global_id_for::<Film>(id));
            let variables = variables.fold(Variables::new(), |variables, id| variables.with("id", id));
            let query: Query = ctx.query(&query, variables).await?;
            query.film()?.map(|film| film.title_or_throw()).transpose()
        });
        data(module, &summary()).await
    };
    assert_eq!(json!({ "film": { "summary": "5" } }), run(None).await);
    assert_eq!(json!({ "film": { "summary": "6" } }), run(Some("6")).await);
}

/// Such a value used to reach the resolver of the other field, or was left out without a word.
#[tokio::test]
async fn variables_must_have_values_of_their_types() {
    let film = |filter: JsonValue| ("query ($v: SearchFilter!) { search(filter: $v) { __typename } }", filter);
    for ((query, value), expected) in [
        (("query ($v: Int!) { film(id: \"1\") { characters(limit: $v) { name } } }", json!("abc")), "Expected a value"),
        (film(json!({ "nothing": 1 })), "contains a field name 'nothing' that is not defined"),
        (film(json!({ "episode": "PREQUEL" })), "PREQUEL"),
    ] {
        let module = with_summary(move |ctx| {
            let value = value.clone();
            async move {
                ctx.query::<Query>(query, Variables::new().with("v", value)).await?;
                Ok(None)
            }
        });
        let errors = run(module, &summary()).await.errors;
        assert!(errors[0].contains("A value for ctx.query is wrong") && errors[0].contains(expected), "{errors:?}");
    }
}

/// A misspelled variable used to leave out its argument, so a list for one user became the list for all.
#[tokio::test]
async fn variables_must_have_values() {
    let limit = |name: &'static str, value: JsonValue| Some((name, value));
    let declared = "query ($n: Int!) { film(id: \"1\") { characters(limit: $n) { name } } }";
    let fields = "film(id: \"1\") { characters(limit: $n) { name } }";
    for (query, variable, expected) in [
        (declared, None, "There is no value for $n, which the operation declares as Int!"),
        (declared, limit("m", json!(1)), "There is a value for $m, but the operation does not declare it"),
        (fields, None, "There is no value for $n. To leave it out on purpose, declare it with a nullable type"),
        (fields, limit("m", json!(1)), "There is no value for $n."),
        ("heroes { name }", limit("m", json!(1)), "There is a value for $m, but the operation does not use it"),
        (fields, limit("n", json!("abc")), "A value for ctx.query is wrong: InvalidVariableException: Variable 'n'"),
        ("search(filter: $n) { __typename }", limit("n", json!({ "episode": "PREQUEL" })), "PREQUEL"),
    ] {
        let module = with_summary(move |ctx| {
            let variables = variable.clone().into_iter();
            let variables = variables.fold(Variables::new(), |all, (name, value)| all.with(name, value));
            async move {
                ctx.query::<Query>(query, variables).await?;
                Ok(None)
            }
        });
        let errors = run(module, &summary()).await.errors;
        assert!(errors.len() == 1 && errors[0].contains(expected), "{query}: {errors:?}");
    }
}

#[tokio::test]
async fn fields_without_an_operation_can_use_variables() {
    let module = with_summary(|ctx| async move {
        let variables = Variables::new().with("id", ctx.global_id_for::<Film>("7"));
        let query: Query = ctx.query("film(id: $id) { title }", variables).await?;
        query.film()?.map(|film| film.title_or_throw()).transpose()
    });
    assert_eq!(json!({ "film": { "summary": "7" } }), data(module, &summary()).await);
}

#[tokio::test]
async fn named_fragments_can_be_used_in_queries() {
    let module = with_summary(|ctx| async move {
        let variables = Variables::new().with("id", ctx.global_id_for::<Film>("8"));
        let query: Query = ctx.query("query ($id: ID!) { film(id: $id) { ...Title } }", variables).await?;
        query.film()?.map(|film| film.title_or_throw()).transpose()
    });
    let module = module.with_named_fragments("fragment Title on Film { title }");
    assert_eq!(json!({ "film": { "summary": "8" } }), data(module, &summary()).await);
}

/// Such a query used to overflow the stack, which ends the process.
#[tokio::test]
async fn fragments_in_queries_cannot_spread_themselves() {
    for (query, circle) in [
        ("{ film(id: 1) { ...A } } fragment A on Film { ...B } fragment B on Film { title ...A }", "A -> B -> A"),
        ("{ film(id: 1) { ...F } } fragment F on Film { title ...F }", "F -> F"),
        ("{ heroes { ...H } } fragment H on Character { ... on Human { homePlanet } ...H }", "H -> H"),
    ] {
        let module = with_summary(move |ctx| async move {
            let error = ctx.query::<Query>(query, Variables::new()).await.err().unwrap();
            Ok(Some(error.to_string()))
        });
        let data = data(module, &summary()).await;
        let text = data["film"]["summary"].as_str().unwrap();
        assert!(text.contains(&format!("A fragment cannot spread itself: {circle}")), "{text}");
    }
}

#[tokio::test]
async fn failures_within_a_query_are_failures_of_its_fields() {
    let module = with_summary(|ctx| async move {
        let query: Query = ctx.query("{ heroes { name } echo { int } }", Variables::new()).await?;
        assert!(query.echo()?.is_none());
        let error = query.echo_or_throw().err().unwrap();
        Ok(Some(error.to_string()))
    });
    let module = module
        .field::<query::Heroes, _>(|_| async { Ok(vec![]) })
        .field::<query::Echo, _>(|_| async { Err(failure("no echo")) });
    let data = data(module, &summary()).await;
    let text = data["film"]["summary"].as_str().unwrap();
    assert!(text.contains("no echo"), "{text}");
}

#[tokio::test]
async fn a_query_can_leave_out_all_of_its_fields() {
    let module = with_summary(|ctx| async move {
        let query = "query ($more: Boolean!) { echo @include(if: $more) { int } }";
        let query: Query = ctx.query(query, Variables::new().with("more", false)).await?;
        Ok(Some(format!("nothing: {}", query.echo()?.is_none())))
    });
    assert_eq!(json!({ "film": { "summary": "nothing: true" } }), data(module, &summary()).await);
}

#[tokio::test]
async fn queries_cannot_be_deferred_or_invalid() {
    for (query, expected) in [
        ("{ ... @defer { echo { int } } }", "@defer is not allowed in ctx.query or ctx.mutation operations."),
        ("{ nothing }", "(FieldUndefined@[nothing]) : Field 'nothing' in type 'Query' is undefined"),
        ("heroes { name: id name }", "FieldsConflict"),
        ("mutation { renameFilm(input: { title: \"a\" }) { title } }", "ctx.query cannot run a mutation"),
        ("query ($id: ID!) { heroes { id } }", "Unused variable 'id'"),
    ] {
        let module = with_summary(move |ctx| async move {
            ctx.query::<Query>(query, Variables::new()).await?;
            Ok(None)
        });
        let Response { errors, .. } = run(module, &summary()).await;
        assert_eq!(1, errors.len(), "{query}");
        assert!(errors[0].contains(expected), "{errors:?}");
    }
}

#[tokio::test]
async fn a_mutation_can_run_another_one() {
    let titles = Log::default();
    let seen = titles.clone();
    let module = module().field::<mutation::RenameFilm, _>(move |ctx| {
        let seen = seen.clone();
        async move {
            let input = ctx.arguments().input()?;
            let Some(title) = input.title()? else {
                let by_id = input.by_id()?.unwrap();
                let input = RenameFilmInput::builder(&ctx).title(by_id.title()?).build()?;
                let mutation = "mutation ($input: RenameFilmInput!) { renameFilm(input: $input) { title } }";
                let mutation: Mutation = ctx.mutation(mutation, Variables::new().with("input", input)).await?;
                return mutation.rename_film();
            };
            seen.add(title.clone());
            Film::builder(&ctx).title(title).build().map(Some)
        }
    });
    let id = global_id("Film", "1");
    let input = format!("{{ byId: {{ id: \"{id}\", title: \"B\" }} }}");
    let mutation = format!("mutation {{ renameFilm(input: {input}) {{ title }} }}");
    assert_eq!(json!({ "renameFilm": { "title": "B" } }), data(module, &mutation).await);
    assert_eq!(["B"], titles.take()[..]);
}

#[tokio::test]
async fn a_reference_to_a_field_of_a_namespace() {
    let module = module()
        .field::<query::Film, _>(|ctx| async move {
            let arguments = StatisticsLatestFilmArguments::builder(&ctx).episode(Episode::Jedi).build()?;
            let film = ctx.root_field_ref(statistics::LatestFilm, arguments)?;
            assert!(film.title().unwrap_err().to_string().contains("unresolved root field reference"));
            Ok(Some(film))
        })
        .field::<statistics::LatestFilm, _>(|ctx| async move {
            let title = format!("latest {:?}", ctx.arguments().episode()?);
            Film::builder(&ctx).title(title).build().map(Some)
        });
    let query = format!("{{ film(id: \"{}\") {{ title }} }}", global_id("Film", "1"));
    assert_eq!(json!({ "film": { "title": "latest Some(Jedi)" } }), data(module, &query).await);
}

/// The client asks for fields, and the query of the resolver can have called them something else.
#[tokio::test]
async fn an_object_of_a_query_can_be_the_answer() {
    let film = |query: &'static str, change: fn(Film) -> Result<Film>| {
        let module = module()
            .field::<query::Film, _>(move |ctx| async move {
                let result: Query = ctx.query(query, Variables::new()).await?;
                let film = result.statistics()?.map(|statistics| statistics.latest_film_or_throw()).transpose()?;
                film.flatten().map(change).transpose()
            })
            .field::<statistics::LatestFilm, _>(|ctx| async move {
                Film::builder(&ctx).title("A").type_("B").build().map(Some)
            });
        let request = format!("{{ film(id: \"{}\") {{ title type }} }}", global_id("Film", "1"));
        async move { run(module, &request).await }
    };
    let swapped = "{ statistics { latestFilm { type: title title: type } } }";
    let expected = json!({ "film": { "title": "A", "type": "B" } });
    assert_eq!(expected, film(swapped, Ok).await.data);
    let changed = film(swapped, |film| film.to_builder().title("C").build()).await;
    assert_eq!(json!({ "film": { "title": "C", "type": "B" } }), changed.data);

    // A value that takes the place of an aliased one is that of the field.
    let replace = |film: Film| {
        let mut builder = ObjectBuilder::from_object(&film);
        builder.put_alias("title", "other", "D".to_owned());
        builder.build()
    };
    let aliased = film("{ statistics { latestFilm { other: title kind: type } } }", replace).await;
    assert_eq!(json!({ "film": { "title": "D", "type": "B" } }), aliased.data);
    let twice = film("{ statistics { latestFilm { one: title other: title type } } }", replace).await;
    assert_eq!(json!({ "film": { "title": "D", "type": "B" } }), twice.data);

    let result = film("{ statistics { latestFilm { type: title } } }", Ok).await;
    assert_eq!(json!({ "film": { "title": "A", "type": null } }), result.data);
    let error = &result.errors[0];
    assert!(error.contains("type"), "{error}");
}

/// The alias of a query must not decide which field a value is taken for.
#[tokio::test]
async fn an_alias_with_the_name_of_another_field() {
    let module = with_summary(|ctx| async move {
        let query = "{ statistics { latestFilm { title: type director: title } } }";
        let query: Query = ctx.query(query, Variables::new()).await?;
        let film = query.statistics()?.unwrap().latest_film()?.unwrap();
        let title = film.title().unwrap_err().to_string();
        let json = object_to_json(&ctx, film).unwrap_err().to_string();
        Ok(Some(format!("{title} | {json}")))
    });
    let module = module.field::<statistics::LatestFilm, _>(|ctx| async move {
        Film::builder(&ctx).title("A").type_("B").build().map(Some)
    });
    let summary = data(module, &summary()).await["film"]["summary"].to_string();
    let expected = ["the selection with this name is another field", "is an alias"];
    assert!(expected.iter().all(|part| summary.contains(part)), "{summary}");
}
