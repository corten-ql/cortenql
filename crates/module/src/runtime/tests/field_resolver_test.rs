// Ported from the contract tests of the tenant runtime: KotlinObjectContractTest.kt, InputTypeContractTest.kt,
// KotlinIdOfContractTest.kt, NestedListsContractTest.kt, BackingDataContractTest.kt, AccessorFormsContractTest.kt
use std::sync::Arc;

use crate::api::connection::ConnectionBuilder;
use crate::api::input::InputObject;
use crate::api::object::Object;
use crate::api::scalars::BackingData;
use crate::api::variables::Variables;

use super::starwars::*;
use super::*;

fn with_films() -> Resolvers {
    module().field::<query::Film, _>(|ctx| async move {
        let Some(id) = ctx.arguments().id().ok() else { return Ok(None) };
        let title = format!("Film {}", id.internal_id());
        Film::builder(&ctx).id(id).title(title).episode(Episode::NewHope).build().map(Some)
    })
}

#[tokio::test]
async fn arguments_have_the_types_of_the_schema() {
    let id = global_id("Film", "4");
    let query = format!("{{ film(id: \"{id}\") {{ id title episode __typename }} }}");
    let expected = json!({ "id": id, "title": "Film 4", "episode": "NEW_HOPE", "__typename": "Film" });
    assert_eq!(json!({ "film": expected }), data(with_films(), &query).await);
}

#[tokio::test]
async fn ids_have_to_be_global_ids() {
    let Response { data, errors } = run(with_films(), "{ film(id: \"nonsense\") { title } }").await;
    assert_eq!(json!({ "film": null }), data);
    assert_eq!(0, errors.len(), "reading the argument fails, which this resolver ignores");

    let strict = module().field::<query::Film, _>(|ctx| async move {
        ctx.arguments().id()?;
        Ok(None)
    });
    let Response { errors, .. } = run(strict, "{ film(id: \"nonsense\") { title } }").await;
    assert_eq!(1, errors.len());
    assert!(errors[0].contains("Invalid GlobalID: \"nonsense\""), "{errors:?}");
}

#[tokio::test]
async fn input_objects_tell_apart_null_missing_and_default() {
    let log = Log::default();
    let seen = log.clone();
    let module = module().field::<query::Search, _>(move |ctx| {
        let seen = seen.clone();
        async move {
            let filter = ctx.arguments().filter()?;
            let nested = filter.nested()?;
            let ids = filter.ids()?.map(|ids| ids.iter().map(|id| format!("{id:?}")).collect::<Vec<_>>());
            seen.add(json!([
                ctx.arguments().limit()?,
                filter.text()?,
                filter.is_present(search_filter::Text),
                filter.episode()?.map(crate::api::enums::Enum::name),
                filter.is_present(search_filter::Episode),
                ids,
                nested.map(|nested| nested.text()).transpose()?,
            ]));
            Ok(vec![])
        }
    });
    let id = global_id("Droid", "r2");
    let query = format!(
        "{{ a: search(filter: {{}}) {{ __typename }}
            b: search(limit: 3, filter: {{ text: null, episode: null, ids: [\"{id}\"], nested: {{ text: \"x\" }} }}) {{
                __typename
            }} }}"
    );
    assert_eq!(json!({ "a": [], "b": [] }), data(module, &query).await);
    let expected = [
        json!([10, null, false, "JEDI", true, null, null]),
        json!([3, null, true, null, true, ["GlobalId(Droid:r2)"], "x"]),
    ];
    assert_eq!(expected, log.take()[..]);
}

#[tokio::test]
async fn all_scalars_can_be_read_and_written() {
    let module = module().field::<query::Echo, _>(|ctx| async move {
        let Some(input) = ctx.arguments().scalars()? else { return Ok(None) };
        let output = Scalars::builder(&ctx)
            .int(input.int()?)
            .short(input.short()?)
            .byte(input.byte()?)
            .long(input.long()?)
            .float(input.float()?)
            .boolean(input.boolean()?)
            .string(input.string()?)
            .id(input.id()?)
            .date(input.date()?)
            .date_time(input.date_time()?)
            .time(input.time()?)
            .big_integer(input.big_integer()?)
            .big_decimal(input.big_decimal()?)
            .json(input.json()?);
        output.build().map(Some)
    });
    let query = r#"{ echo(scalars: {
        int: -2147483648, short: 32767, byte: -128, long: 9007199254740993, float: 1.5, boolean: false, string: "é",
        id: "any", date: "2024-02-29", dateTime: "2024-02-29T12:30:00.5Z", time: "12:30:00+01:00",
        bigInteger: 123456789012345678901234567890, bigDecimal: 0.1234567890123456789, json: { a: [1, null] }
    }) { int short byte long float boolean string id date dateTime time bigInteger bigDecimal json } }"#;
    let expected: JsonValue = serde_json::from_str(
        r#"{ "int": -2147483648, "short": 32767, "byte": -128, "long": "9007199254740993", "float": 1.5,
        "boolean": false, "string": "é", "id": "any", "date": "2024-02-29", "dateTime": "2024-02-29T12:30:00.500Z",
        "time": "12:30:00+01:00", "bigInteger": 123456789012345678901234567890,
        "bigDecimal": 0.1234567890123456789, "json": { "a": [1, null] } }"#,
    )
    .unwrap();
    assert_eq!(json!({ "echo": expected }), data(module.clone(), query).await);
    let all_null = data(module, "{ echo(scalars: {}) { int bigDecimal json time } }").await;
    assert_eq!(json!({ "echo": { "int": null, "bigDecimal": null, "json": null, "time": null } }), all_null);
}

#[tokio::test]
async fn interfaces_unions_and_nested_lists() {
    let module = module()
        .field::<query::Search, _>(|ctx| async move {
            let human = Human::builder(&ctx).id(ctx.global_id_for("1")).scores(vec![Some(vec![1, 2]), None]).build()?;
            let film = Film::builder(&ctx).id(ctx.global_id_for("2")).title("A").build()?;
            Ok(vec![human.into(), film.into()])
        })
        .field::<query::Heroes, _>(|ctx| async move {
            let droid = Droid::builder(&ctx).id(ctx.global_id_for("3")).name("R2").function("astromech").build()?;
            Ok(vec![Some(droid.into()), None])
        });
    let query = "{ search(filter: {}) { ... on Human { scores } ... on Film { title } } heroes { name __typename } }";
    let expected = json!({
        "search": [{ "scores": [[1, 2], null] }, { "title": "A" }],
        "heroes": [{ "name": "R2", "__typename": "Droid" }, null],
    });
    assert_eq!(expected, data(module, query).await);
}

#[tokio::test]
async fn a_failed_resolver_only_fails_its_field() {
    let module = with_films()
        .field::<query::Heroes, _>(|_| async { Err(failure("no heroes")) })
        .field::<film::Summary, _>(|_| async { panic!("a bug") });
    let id = global_id("Film", "1");
    let query = format!("{{ film(id: \"{id}\") {{ title summary }} statistics {{ filmCount }} }}");
    let Response { data, errors } = run(module.clone(), &query).await;
    assert_eq!(json!({ "title": "Film 1", "summary": null }), data["film"]);
    assert!(errors.iter().any(|error| error == "film.summary: The field could not be loaded."), "{errors:?}");

    let Response { data, errors } = run(module, "{ heroes { name } }").await;
    assert_eq!(json!(null), data);
    assert_eq!(1, errors.len());
    assert!(errors[0].starts_with("heroes: ") && errors[0].contains("no heroes"), "{errors:?}");
}

/// The text of an error of a library can be a secret, also if it is the cause of another error.
#[tokio::test]
async fn clients_do_not_read_errors_that_are_not_for_them() {
    let module = with_films()
        .field::<film::Summary, _>(|_| async { Err(std::io::Error::other("secret"))? })
        .field::<query::Echo, _>(|ctx| async move {
            let id = global_id("Film", "1");
            let query: Query = ctx.query(&format!("{{ film(id: \"{id}\") {{ summary }} }}"), Variables::new()).await?;
            let summary = query.try_film()?.unwrap().try_summary()?;
            Scalars::builder(&ctx).put("string", summary).build().map(Some)
        });
    let id = global_id("Film", "1");
    let query = format!("{{ film(id: \"{id}\") {{ summary }} echo {{ int }} }}");
    for show_details in [false, true] {
        let service = builder([module.clone()]).unwrap().with_error_details(show_details).build().await.unwrap();
        let result = service.execute(ExecutionInput::new(&query, SchemaId::Base)).await.unwrap().to_specification();
        let errors = result["errors"].as_array().unwrap();
        for path in [json!(["film", "summary"]), json!(["echo"])] {
            let error = errors.iter().find(|error| error["path"] == path).expect("each field has an error");
            let message = error["message"].as_str().unwrap();
            assert_eq!(show_details, message.contains("Error: secret"), "{message}");
            assert_eq!(!show_details, message.contains("could not be loaded"), "{message}");
        }
    }
}

#[tokio::test]
async fn wrong_values_fail_when_the_object_is_built() {
    let module = module()
        .field::<query::Film, _>(|ctx| async move { Film::builder(&ctx).put("title", 5).build().map(Some) })
        .field::<query::Echo, _>(|ctx| async move { Scalars::builder(&ctx).put("nothing", 5).build().map(Some) });
    let query = format!("{{ film(id: \"{}\") {{ title }} echo {{ int }} }}", global_id("Film", "1"));
    let Response { data, errors } = run(module, &query).await;
    assert_eq!(json!({ "film": null, "echo": null }), data);
    assert_eq!(2, errors.len());
    assert!(errors[0].contains("Field nothing not found on type Scalars"), "{errors:?}");
    assert!(errors[1].contains("Expected value of type String for field title"), "{errors:?}");
}

#[tokio::test]
async fn fields_that_were_not_set_are_null_for_clients() {
    let module =
        module().field::<query::Film, _>(|ctx| async move { Film::builder(&ctx).title("A").build().map(Some) });
    let query = format!("{{ film(id: \"{}\") {{ title type }} }}", global_id("Film", "1"));
    assert_eq!(json!({ "film": { "title": "A", "type": null } }), data(module, &query).await);
}

#[tokio::test]
async fn backing_data_is_for_other_resolvers() {
    let module = module()
        .field::<query::Film, _>(|ctx| async move {
            let notes = BackingData::new(Notes(vec!["a".into(), "b".into()]));
            Film::builder(&ctx).title("A").notes(notes).build().map(Some)
        })
        .field_with::<film::Summary, _>(
            || Requirements::object("notes"),
            |ctx| async move {
                let notes = ctx.object_value().await?.notes()?;
                Ok(notes.map(|notes| notes.0.join("+")))
            },
        );
    let id = global_id("Film", "1");
    let query = format!("{{ film(id: \"{id}\") {{ summary }} }}");
    assert_eq!(json!({ "film": { "summary": "a+b" } }), data(module.clone(), &query).await);
    let Response { data, errors } = run(module, &format!("{{ film(id: \"{id}\") {{ notes }} }}")).await;
    assert_eq!(json!(null), data);
    assert_eq!(1, errors.len(), "clients cannot see the field");
}

#[tokio::test]
async fn selective_resolvers_see_what_is_selected() {
    let log = Log::default();
    let seen = log.clone();
    let module = with_films().field::<film::Characters, _>(move |ctx| {
        let seen = seen.clone();
        async move {
            let selections = ctx.selections();
            let friends = selections.selection_set_for(human::Friends)?;
            seen.add([
                selections.contains(character::Name)?,
                selections.contains(human::Homeworld)?,
                selections.contains(droid::Function)?,
                selections.requests_type::<Human>()?,
                friends.contains(character::Name)?,
                friends.contains(character::Id)?,
            ]);
            Ok(Some(vec![]))
        }
    });
    let id = global_id("Film", "1");
    let query =
        format!("{{ film(id: \"{id}\") {{ characters {{ id ... on Human {{ homeworld friends {{ name }} }} }} }} }}");
    assert_eq!(json!({ "film": { "characters": [] } }), data(module, &query).await);
    assert_eq!([[false, true, false, true, true, false]], log.take()[..]);
}

#[tokio::test]
async fn the_request_context_has_to_have_the_expected_type() {
    let module = module().field::<query::Echo, _>(|ctx| async move {
        assert!(ctx.request_context::<String>().is_none());
        Scalars::builder(&ctx).int(ctx.request_context::<i32>().copied()).build().map(Some)
    });
    let input = ExecutionInput::builder()
        .schema_id(SchemaId::Base)
        .operation_text("{ echo { int } }")
        .request_context(Arc::new(5))
        .build();
    let expected = Response { data: json!({ "echo": { "int": 5 } }), errors: vec![] };
    assert_eq!(expected, execute([module], input.unwrap()).await);
}

#[tokio::test]
async fn an_object_can_be_copied_with_changes() {
    let module = module().field::<query::Film, _>(|ctx| async move {
        let film = Film::builder(&ctx).title("A").type_("film").build()?;
        let copy = film.to_builder().title("B").build()?;
        assert_eq!("A", film.try_title()?);
        assert_eq!("film", copy.try_get(film::Type)?.unwrap());
        Ok(Some(copy))
    });
    let query = format!("{{ film(id: \"{}\") {{ title type }} }}", global_id("Film", "1"));
    assert_eq!(json!({ "film": { "title": "B", "type": "film" } }), data(module, &query).await);
}

#[tokio::test]
async fn a_connection_can_have_fields_of_its_own() {
    let module = module().field::<query::Films, _>(|ctx| async move {
        FilmConnection::builder(&ctx).from_edges(vec![], true, true).build().map(Some)
    });
    let query = "{ films { edges { cursor } pageInfo { hasNextPage hasPreviousPage startCursor } } }";
    let page_info = json!({ "hasNextPage": false, "hasPreviousPage": true, "startCursor": null });
    assert_eq!(json!({ "films": { "edges": [], "pageInfo": page_info } }), data(module, query).await);
}
