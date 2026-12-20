// Ported from ConnectionsContractTest.kt
use cortenql_tenant_api::connection::{ConnectionBuilder, OffsetCursor};
use cortenql_tenant_api::input::ConnectionArguments;

use super::starwars::*;
use super::*;

const FILMS: [&str; 5] = ["a", "b", "c", "d", "e"];

fn build(ctx: &FieldContext<query::Films>, title: &str) -> Result<Option<Film>> {
    Film::builder(ctx).title(title).build().map(Some)
}
fn from_list() -> TenantModule {
    module().field::<query::Films, _>(|ctx| async move {
        let connection = FilmConnection::builder(&ctx);
        connection.from_list(ctx.arguments(), FILMS.into(), 2, |title| build(&ctx, title)).build().map(Some)
    })
}
fn cursor(offset: i32) -> String {
    OffsetCursor::from_offset(offset).unwrap().0
}
/// The titles of the page, and whether there are a next and a previous page.
async fn page(module: TenantModule, arguments: &str) -> (String, bool, bool) {
    let query = format!(
        "{{ films{arguments} {{ edges {{ node {{ title }} cursor }}
            pageInfo {{ hasNextPage hasPreviousPage startCursor endCursor }} }} }}"
    );
    let films = data(module, &query).await["films"].take();
    let (edges, info) = (films["edges"].as_array().unwrap(), &films["pageInfo"]);
    let text = |value: &JsonValue| value.as_str().unwrap().to_owned();
    let titles: Vec<_> = edges.iter().map(|edge| text(&edge["node"]["title"])).collect();
    for (title, edge) in titles.iter().zip(edges) {
        let position = FILMS.iter().position(|film| film == title).unwrap();
        assert_eq!(cursor(position as i32), text(&edge["cursor"]));
    }
    assert_eq!(edges.first().map(|edge| &edge["cursor"]).unwrap_or_default(), &info["startCursor"]);
    assert_eq!(edges.last().map(|edge| &edge["cursor"]).unwrap_or_default(), &info["endCursor"]);
    (titles.concat(), info["hasNextPage"] == true, info["hasPreviousPage"] == true)
}

#[tokio::test]
async fn pages_of_a_list() {
    let (after, before) = (cursor(1), cursor(3));
    for (arguments, titles, has_next, has_previous) in [
        (String::new(), "ab", true, false),
        ("(first: 3)".into(), "abc", true, false),
        ("(first: 9)".into(), "abcde", false, false),
        (format!("(first: 2, after: \"{after}\")"), "cd", true, true),
        (format!("(first: 3, after: \"{after}\")"), "cde", false, true),
        ("(last: 2)".into(), "de", false, true),
        ("(last: 9)".into(), "abcde", false, false),
        (format!("(last: 2, before: \"{before}\")"), "bc", true, true),
        (format!("(last: 9, before: \"{before}\")"), "abc", true, false),
    ] {
        let expected = (titles.to_owned(), has_next, has_previous);
        assert_eq!(expected, page(from_list(), &arguments).await, "{arguments}");
    }
}

#[tokio::test]
async fn invalid_arguments() {
    for arguments in ["(first: 0)", "(last: -1)", "(after: \"x\")"] {
        let query = format!("{{ films{arguments} {{ pageInfo {{ hasNextPage }} }} }}");
        let Response { data, errors } = run(from_list(), &query).await;
        assert_eq!((json!({ "films": null }), 1), (data, errors.len()), "{arguments}: {errors:?}");
    }
}

/// A backend that gets one item more than needed, to know if there are more.
fn from_slice() -> TenantModule {
    module().field::<query::Films, _>(|ctx| async move {
        let connection = FilmConnection::builder(&ctx);
        let arguments = ctx.arguments();
        let fetch = |offset: i32, limit: i32| {
            let items: Vec<_> = FILMS.into_iter().skip(offset as usize).take(limit as usize + 1).collect();
            let has_next = items.len() > limit as usize;
            (items, has_next)
        };
        let connection = if arguments.requires_total_count_for_offset_limit()? {
            let offset_limit = arguments.to_offset_limit_with_total(FILMS.len() as i32, 2)?;
            let (items, has_next) = fetch(offset_limit.offset, offset_limit.limit);
            connection.from_slice_at(offset_limit, items, has_next, |title| build(&ctx, title))
        } else {
            let offset_limit = arguments.to_offset_limit(20)?;
            let (items, has_next) = fetch(offset_limit.offset, offset_limit.limit);
            connection.from_slice(arguments, items, has_next, |title| build(&ctx, title))
        };
        connection.build().map(Some)
    })
}

#[tokio::test]
async fn pages_that_a_backend_gives() {
    let after = cursor(2);
    for (arguments, titles, has_next, has_previous) in [
        ("(first: 2)".into(), "ab", true, false),
        (format!("(first: 2, after: \"{after}\")"), "de", false, true),
        ("(last: 2)".into(), "de", false, true),
        (format!("(last: 1, before: \"{after}\")"), "b", true, true),
    ] {
        let expected = (titles.to_owned(), has_next, has_previous);
        assert_eq!(expected, page(from_slice(), &arguments).await, "{arguments}");
    }
}

#[tokio::test]
async fn a_slice_for_only_last_needs_the_number_of_items() {
    let module = module().field::<query::Films, _>(|ctx| async move {
        let connection = FilmConnection::builder(&ctx);
        connection.from_slice(ctx.arguments(), FILMS, false, |title| build(&ctx, title)).build().map(Some)
    });
    let Response { errors, .. } = run(module, "{ films(last: 2) { pageInfo { hasNextPage } } }").await;
    assert_eq!(1, errors.len());
    assert!(errors[0].contains("from_slice cannot resolve the offset for backward pagination"), "{errors:?}");
}

#[tokio::test]
async fn items_without_a_node_are_left_out() {
    let module = module().field::<query::Films, _>(|ctx| async move {
        let build = |title| if title == "b" { Ok(None) } else { build(&ctx, title) };
        FilmConnection::builder(&ctx).from_list(ctx.arguments(), FILMS.into(), 3, build).build().map(Some)
    });
    assert_eq!(("ac".to_owned(), true, false), page(module, "").await);
}
