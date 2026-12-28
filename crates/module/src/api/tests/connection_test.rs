// Ported from ConnectionArgumentsTest.kt and ConnectionBuilderTest.kt. The tests of tenant/shared cover the rules.
use super::starwars::*;
use super::*;
use crate::api::connection::{ConnectionBuilder, OffsetCursor};
use crate::api::input::{ConnectionArguments, Paging};
use crate::api::OffsetLimit;

fn arguments() -> QueryFilmsArgumentsBuilder {
    QueryFilmsArguments::builder(&context())
}
fn cursor(offset: i32) -> String {
    OffsetCursor::from_offset(offset).unwrap().0
}
fn film(title: &str) -> Result<Option<Film>, Throwable> {
    Film::builder(&context()).title(title).build().map(Some)
}

#[test]
fn offset_and_limit() {
    let none = arguments().build().unwrap();
    let expected = Paging::Multidirectional { first: None, after: None, last: None, before: None };
    assert_eq!(expected, none.paging().unwrap());
    assert_eq!(OffsetLimit { offset: 0, limit: 7 }, none.to_offset_limit(7).unwrap());
    let last = arguments().last(3).build().unwrap();
    assert!(last.requires_total_count_for_offset_limit().unwrap());
    assert!(!none.requires_total_count_for_offset_limit().unwrap());
    assert_eq!(OffsetLimit { offset: 7, limit: 3 }, last.to_offset_limit_with_total(10, 20).unwrap());
    assert_error("totalCount must be non-negative, got: -1", last.to_offset_limit_with_total(-1, 20));
    let after = arguments().first(2).after(cursor(4)).build().unwrap();
    assert_eq!(OffsetLimit { offset: 5, limit: 2 }, after.to_offset_limit(20).unwrap());
    assert!(after.validate().is_ok());
    assert!(arguments().first(2).last(2).build().unwrap().validate().is_err());
}

#[test]
fn a_page_needs_a_positive_default_size() {
    for size in [0, -5, i32::MIN] {
        // Also if the client gives a size: the mistake is in the resolver, and should not wait for one who does not.
        for arguments in [arguments(), arguments().first(2), arguments().last(2)] {
            let arguments = arguments.build().unwrap();
            let message = format!("defaultPageSize must be positive, got: {size}");
            assert_error(&message, arguments.to_offset_limit(size));
            assert_error(&message, arguments.to_offset_limit_with_total(10, size));
        }
    }
}

#[test]
fn errors_wait_until_the_connection_is_built() {
    let build = |arguments: QueryFilmsArgumentsBuilder, default_size: i32| {
        let connection = FilmConnection::builder(&context());
        connection.from_list(&arguments.build().unwrap(), vec!["a"], default_size, film).build()
    };
    assert!(build(arguments(), 1).is_ok());
    assert_error("defaultPageSize must be positive, got: 0", build(arguments().first(1), 0));
    assert!(build(arguments().first(-1), 1).is_err());
    let failing = |_| Err(crate::api::output_value::usage_error("bad item".into()));
    let connection = FilmConnection::builder(&context());
    let connection = connection.from_list(&arguments().build().unwrap(), vec!["a"], 1, failing);
    assert_usage_error("bad item", connection.build());
}

#[test]
fn huge_pages_do_not_overflow() {
    let titles = |arguments: QueryFilmsArgumentsBuilder| {
        let connection = FilmConnection::builder(&context());
        let connection = connection.from_list(&arguments.build().unwrap(), vec!["a", "b", "c"], 20, film);
        let connection = connection.build().unwrap();
        let edges = connection.edges().unwrap().unwrap();
        let title = |edge: Option<FilmEdge>| edge.unwrap().node().unwrap().unwrap().title_or_throw().unwrap();
        let has_next = connection.page_info_or_throw().unwrap().has_next_page_or_throw().unwrap();
        (edges.into_iter().map(title).collect::<String>(), has_next)
    };
    assert_eq!(("abc".to_owned(), false), titles(arguments().first(i32::MAX)));
    assert_eq!(("bc".to_owned(), false), titles(arguments().first(i32::MAX).after(cursor(0))));
    assert_eq!(("abc".to_owned(), false), titles(arguments().last(i32::MAX)));
    assert_eq!((String::new(), false), titles(arguments().first(1).after(cursor(99))));
    // There are fewer items than when the client got the cursor.
    assert_eq!(("bc".to_owned(), false), titles(arguments().last(2).before(cursor(50))));
}

#[test]
fn slices_have_at_most_the_limit() {
    let limit = OffsetLimit { offset: 3, limit: 2 };
    let connection = FilmConnection::builder(&context()).from_slice_at(limit, ["a", "b", "c"], true, film);
    let connection = connection.build().unwrap();
    let cursors = connection.edges().unwrap().unwrap().into_iter().map(|edge| edge.unwrap().cursor_or_throw().unwrap());
    assert_eq!([cursor(3), cursor(4)], cursors.collect::<Vec<_>>()[..]);
    let negative = OffsetLimit { offset: -2, limit: 2 };
    let connection = FilmConnection::builder(&context()).from_slice_at(negative, ["a"], true, film);
    assert_error("from_slice requires a resolved, non-negative offset, got: -2.", connection.build());
}

#[test]
fn a_page_without_visible_items_leads_to_the_next_one() {
    let page = |arguments: QueryFilmsArgumentsBuilder, items: &[&'static str]| {
        let visible = |title: &str| if title == "hidden" { Ok(None) } else { film(title) };
        let connection = FilmConnection::builder(&context());
        let connection = connection.from_list(&arguments.build().unwrap(), items.to_vec(), 2, visible).build().unwrap();
        let info = connection.page_info_or_throw().unwrap();
        let cursors = [info.start_cursor().unwrap(), info.end_cursor().unwrap()];
        let more = (info.has_previous_page_or_throw().unwrap(), info.has_next_page_or_throw().unwrap());
        (connection.edges().unwrap().unwrap().len(), cursors, more)
    };
    let items = ["a", "b", "hidden", "hidden", "c"];
    let cursors = |start, end| [Some(cursor(start)), Some(cursor(end))];
    assert_eq!((0, cursors(2, 3), (true, true)), page(arguments().after(cursor(1)), &items));
    assert_eq!((1, cursors(1, 1), (true, true)), page(arguments().last(2).before(cursor(3)), &items));
    // Without a cursor there is no way to go on.
    for beyond in [arguments().before(cursor(0)), arguments().after(cursor(4)), arguments().after(cursor(9))] {
        assert_eq!((0, [None, None], (false, false)), page(beyond, &items));
    }
    assert_eq!((0, [None, None], (false, false)), page(arguments(), &[]));
}

#[test]
fn a_page_has_limits() {
    for (page, error) in [
        (arguments().first(3), None),
        (arguments().first(4), Some("first must be at most 3, got: 4")),
        (arguments().last(i32::MAX), Some("last must be at most 3, got: 2147483647")),
    ] {
        let result = page.build().unwrap().check_page_size(3);
        assert_eq!(error, result.err().map(|error| error.to_string()).as_deref());
    }
}

#[test]
fn a_page_can_start_at_the_last_position() {
    let last_position = OffsetLimit { offset: i32::MAX, limit: 5 };
    let page = FilmConnection::builder(&context()).from_slice_at(last_position, ["a", "b"], false, film).build();
    assert_eq!(1, page.unwrap().edges().unwrap().unwrap().len());
}

#[test]
fn edges_need_a_cursor() {
    let edge = FilmEdge::builder(&context()).node(film("a").unwrap()).build().unwrap();
    let connection = FilmConnection::builder(&context()).from_edges(vec![edge], false, false);
    assert_error("Cursor not found in edge", connection.build());
}
