//! Pages of a list, in each way to build one.
use crate::authors::genre;
use crate::books::{book_ref, BOOKS};
use crate::support::*;

#[resolver(object = "id")]
async fn author_books_connection(ctx: FieldContext<author::BooksConnection>) -> FieldResult<author::BooksConnection> {
    let n = number(ctx.object_value().await?.id_or_throw()?.internal_id());
    let all: Vec<_> = (1..=n * 2).collect();
    BookConnection::builder(&ctx)
        .total(all.len() as i32)
        .from_list(ctx.arguments(), all, 3, |it| if it == 4 { Ok(None) } else { book_ref(&ctx, it).map(Some) })
        .build()
        .map(Some)
}

#[resolver]
async fn query_books_page(ctx: FieldContext<query::BooksPage>) -> FieldResult<query::BooksPage> {
    BookConnection::builder(&ctx)
        .from_list(ctx.arguments(), (1..=BOOKS).collect(), 5, |it| book_ref(&ctx, it).map(Some))
        .build()
}

#[resolver]
async fn query_books_slice(ctx: FieldContext<query::BooksSlice>) -> FieldResult<query::BooksSlice> {
    let page = ctx.arguments().to_offset_limit(DEFAULT_PAGE_SIZE)?;
    let items: Vec<_> = (1..=BOOKS).skip(page.offset as usize).take(page.limit as usize).collect();
    let has_next = page.offset.wrapping_add(page.limit) < BOOKS;
    BookConnection::builder(&ctx)
        .from_slice(ctx.arguments(), items, has_next, |it| book_ref(&ctx, it).map(Some))
        .build()
        .map(Some)
}

#[resolver]
async fn query_books_edges(ctx: FieldContext<query::BooksEdges>) -> FieldResult<query::BooksEdges> {
    let page = ctx.arguments().to_offset_limit(DEFAULT_PAGE_SIZE)?;
    let wanted = ctx.arguments().genre()?;
    let items = (1..=BOOKS).filter(|it| genre(*it) == wanted).skip(page.offset as usize).take(page.limit as usize);
    let edge = |(i, n)| {
        let cursor = OffsetCursor::from_offset(page.offset + i as i32)?.0;
        BookEdge::builder(&ctx).cursor(cursor).note(format!("n{n}")).node(book_ref(&ctx, n)?).build()
    };
    let edges = items.enumerate().map(edge).collect::<Result<Vec<_>>>()?;
    BookConnection::builder(&ctx)
        .from_edges(edges, page.offset.wrapping_add(page.limit) < 4, page.offset > 0)
        .build()
        .map(Some)
}
