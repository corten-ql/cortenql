//! Nodes and fields that are loaded in batches, input objects with defaults, unions and backing data.
use crate::authors::{author_ref, genre, AUTHORS};
use crate::magazines::magazine_ref;
use crate::support::*;
use cortenql::module::api::scalars::UtcDateTime;
use serde_json::json;

pub(crate) const BOOKS: i32 = 12;

pub struct StatsData {
    books: i32,
    word: String,
}

pub(crate) fn book_ref(ctx: &ResolverContext, n: i32) -> Result<Book> {
    ctx.node_ref(&GlobalID::new(format!("b{n}")))
}

pub(crate) fn book(ctx: &ResolverContext, id: &str) -> Result<Book> {
    let n = number(id);
    if !(1..=BOOKS).contains(&n) {
        return argument(format!("no book {id}"));
    }
    let time = |text: &str| text.parse::<UtcDateTime>().unwrap();
    let published = match n {
        3 => Some(time("2003-03-03T03:03:03.120Z")),
        6 => None,
        n => Some(time("2001-01-01T00:00:00Z") + chrono::Duration::seconds(n as i64 * 86461)),
    };
    let metadata = json!({ "n": n, "tags": ["x", null, true], "deep": { "f": 1.5, "e": {} } });
    let related: Option<Vec<Titled>> =
        if n > 10 { None } else { Some(vec![book_ref(ctx, n + 1)?.into(), magazine_ref(ctx, 1 + n % 4)?.into()]) };
    Book::builder(ctx)
        .id(GlobalID::new(id))
        .title(format!("Book {n}"))
        .genre(genre(n))
        .price((n % 4 != 0).then_some(n as f64 * 1.25))
        .pages(if n == 11 { 9007199254740993 } else { n as i64 * 100 })
        .published(published)
        .author(author_ref(ctx, if n == 7 { 9 } else { (n - 1) % AUTHORS + 1 })?)
        .metadata((n % 5 != 0).then_some(metadata))
        .score(format!("{n}.50").parse::<cortenql::module::api::scalars::BigDecimal>()?)
        .sales(
            (100_000_000_000_000_000_000i128 + n as i128)
                .to_string()
                .parse::<cortenql::module::api::scalars::BigInteger>()?,
        )
        .matrix(vec![Some(vec![Some(n), None]), None, Some(vec![])])
        .tags((1..=n % 3).map(|it| format!("t{it}")).collect::<Vec<_>>())
        .related(related)
        .cost(n as f64 * 0.5)
        .build()
}

pub(crate) fn review(ctx: &ResolverContext, rating: i32) -> Result<Review> {
    Review::builder(ctx)
        .code(format!("r{rating}"))
        .rating(rating)
        .text((rating % 2 != 0).then(|| format!("Text {rating}")))
        .reviewer(if rating == 0 { None } else { Some(author_ref(ctx, rating)?) })
        .reply(match rating {
            3 => Some(review(ctx, 2)?),
            4 => Some(review(ctx, 1)?),
            _ => None,
        })
        .build()
}

pub(crate) fn tip(ctx: &ResolverContext, n: i32) -> Result<Tip> {
    let about = if n % 2 == 0 { None } else { Some(author_ref(ctx, n)?.into()) };
    Tip::builder(ctx).text(format!("Tip {n}")).about(about).build()
}

#[resolver]
async fn book_node(contexts: BatchNodeContext<Book>) -> BatchNodeResult<Book> {
    let load = |ctx: NodeContext<Book>| {
        log(&ctx, format!("Book {}", ctx.id().internal_id()));
        (ctx.clone(), book(&ctx, ctx.id().internal_id()))
    };
    Ok(contexts.into_iter().map(load).collect())
}

#[resolver(object = "fragment _ on Book { title author { ...AuthorName displayName(upper: true) } }")]
async fn book_summary(ctx: FieldContext<book::Summary>) -> FieldResult<book::Summary> {
    let length = ctx.arguments().length()?;
    log(&ctx, format!("Book.summary {}", length.show()));
    let book = ctx.object_value().await?;
    let name = book.author_or_throw()?.map(|it| it.display_name_or_throw()).transpose()?;
    let text = format!("{} by {}", book.title_or_throw()?, name.show());
    Ok(Some(match length {
        Some(length) if length < 0 => {
            return argument(format!("Requested character count {length} is less than zero."))
        }
        Some(length) => text.chars().take(length as usize).collect(),
        None => text,
    }))
}

#[resolver(object = "id", query = "guarded(level: 1)")]
async fn book_stock(contexts: BatchFieldContext<book::Stock>) -> BatchFieldResult<book::Stock> {
    one_by_one(contexts, |ctx| async move {
        let n = number(ctx.object_value().await?.id_or_throw()?.internal_id());
        match n {
            2 => state("no stock for b2"),
            n if n % 4 == 0 => Ok(None),
            n => Ok(Some(n + ctx.query_value().await?.guarded_or_throw()?.unwrap().len() as i32)),
        }
    })
    .await
}

#[resolver(object = "id")]
async fn book_reviews(ctx: FieldContext<book::Reviews>) -> FieldResult<book::Reviews> {
    let n = number(ctx.object_value().await?.id_or_throw()?.internal_id());
    let min = ctx.arguments().min()?;
    log(&ctx, format!("Book.reviews b{n} {}", min.show()));
    (1..=n % 5).filter(|it| *it >= min.unwrap_or(0)).map(|it| review(&ctx, it)).collect()
}

#[resolver(object = "id")]
async fn book_isbn(ctx: FieldContext<book::Isbn>) -> FieldResult<book::Isbn> {
    let n = number(ctx.object_value().await?.id_or_throw()?.internal_id());
    if n % 5 == 0 {
        state(format!("no isbn for b{n}"))
    } else {
        Ok(format!("isbn-{n}"))
    }
}

#[resolver(object = "id")]
async fn book_sequel(ctx: FieldContext<book::Sequel>) -> FieldResult<book::Sequel> {
    let n = number(ctx.object_value().await?.id_or_throw()?.internal_id());
    if n % 2 == 0 {
        Ok(None)
    } else {
        book_ref(&ctx, n + 1).map(Some)
    }
}

#[resolver(object = "id")]
async fn book_co_author(ctx: FieldContext<book::CoAuthor>) -> FieldResult<book::CoAuthor> {
    author_ref(&ctx, number(ctx.object_value().await?.id_or_throw()?.internal_id()) % 7 + 1)
}

#[resolver(object = "rating")]
async fn review_score(ctx: FieldContext<review::Score>) -> FieldResult<review::Score> {
    Ok(Some(ctx.object_value().await?.rating_or_throw()? as f64 * ctx.arguments().weight()?))
}

#[resolver(object = "rating reviewer { name }")]
async fn review_verdict(contexts: BatchFieldContext<review::Verdict>) -> BatchFieldResult<review::Verdict> {
    one_by_one(contexts, |ctx| async move {
        let review = ctx.object_value().await?;
        let rating = review.rating_or_throw()?;
        if rating == 4 {
            return state("undecided");
        }
        let name = review.reviewer_or_throw()?.map(|it| it.name_or_throw()).transpose()?.flatten();
        Ok(format!("{rating} by {}", name.show()))
    })
    .await
}

#[resolver]
async fn query_book(ctx: FieldContext<query::Book>) -> FieldResult<query::Book> {
    ctx.node_ref(&ctx.arguments().id()?).map(Some)
}

pub(crate) fn describe(filter: &BookFilter) -> Result<String> {
    let any = filter.any()?.map(|any| any.iter().map(describe).collect::<Result<Vec<_>>>()).transpose()?;
    let range =
        filter.range()?.map(|it| Ok::<_, Throwable>(format!("{}..{}", it.from()?, it.to()?.show()))).transpose()?;
    Ok([
        filter.genre()?.show(),
        filter.min_pages()?.show(),
        filter.text()?.show(),
        filter.author_id()?.show(),
        any.map(|any| format!("({})", any.join(","))).show(),
        range.show(),
    ]
    .join("|"))
}

pub(crate) fn matches(filter: &BookFilter, n: i32) -> Result<bool> {
    let any = match filter.any()? {
        None => true,
        Some(any) => any.iter().map(|it| matches(it, n)).collect::<Result<Vec<_>>>()?.contains(&true),
    };
    let range = match filter.range()? {
        None => true,
        Some(range) => n >= range.from()? && range.to()?.is_none_or(|to| n <= to),
    };
    Ok(filter.genre()?.is_none_or(|it| it == genre(n))
        && filter.min_pages()?.is_none_or(|it| n as i64 * 100 >= it)
        && format!("Book {n}").contains(&filter.text()?.unwrap_or_default())
        && filter.author_id()?.is_none_or(|it| number(it.internal_id()) == (n - 1) % AUTHORS + 1)
        && any
        && range)
}

#[resolver]
async fn query_books(ctx: FieldContext<query::Books>) -> FieldResult<query::Books> {
    let (filter, order) = (ctx.arguments().filter()?, ctx.arguments().order()?);
    log(&ctx, format!("Query.books {} {}", filter.as_ref().map(describe).transpose()?.show(), order.show()));
    let mut books = vec![];
    for n in 1..=BOOKS {
        if filter.as_ref().map_or(Ok(true), |filter| matches(filter, n))? {
            books.push(book_ref(&ctx, n)?);
        }
    }
    if order == Some(Order::Desc) {
        books.reverse();
    }
    Ok(Some(books))
}

#[resolver]
async fn query_rate(ctx: FieldContext<query::Rate>) -> FieldResult<query::Rate> {
    ctx.arguments().ratings()?.into_iter().map(|it| review(&ctx, it)).collect::<Result<_>>().map(Some)
}

#[resolver(object = "id")]
async fn author_books(ctx: FieldContext<author::Books>) -> FieldResult<author::Books> {
    let n = number(ctx.object_value().await?.id_or_throw()?.internal_id());
    let (wanted, limit) = (ctx.arguments().genre()?, ctx.arguments().limit()?);
    log(&ctx, format!("Author.books a{n} {} {limit}", wanted.show()));
    if limit < 0 {
        return argument(format!("negative limit {limit}"));
    }
    let books = (1..=BOOKS).filter(|it| (it - 1) % AUTHORS + 1 == n || it % 5 == n);
    let books = books.filter(|it| wanted.is_none_or(|wanted| genre(*it) == wanted)).take(limit as usize);
    books.map(|it| book_ref(&ctx, it).map(Some)).collect::<Result<_>>().map(Some)
}

#[resolver(object = "id books(limit: 20) { id }")]
async fn author_book_count(contexts: BatchFieldContext<author::BookCount>) -> BatchFieldResult<author::BookCount> {
    one_by_one(contexts, |ctx| async move {
        let author = ctx.object_value().await?;
        let n = number(author.id_or_throw()?.internal_id());
        log(&ctx, format!("Author.bookCount a{n}"));
        if n == 5 {
            state("cannot count a5")
        } else {
            Ok(author.books_or_throw()?.unwrap().len() as i32)
        }
    })
    .await
}

#[resolver(object = "books(limit: $n, genre: $g) { title }", variables(n = argument("n"), g = argument("genre")))]
async fn author_book_titles(ctx: FieldContext<author::BookTitles>) -> FieldResult<author::BookTitles> {
    let books = ctx.object_value().await?.books_or_throw()?;
    let title = |book: Option<Book>| book.map(|book| book.title_or_throw()).transpose();
    books.map(|books| books.into_iter().map(title).collect()).transpose()
}

#[resolver(object = "bookCount name")]
async fn author_stats(ctx: FieldContext<author::Stats>) -> FieldResult<author::Stats> {
    let author = ctx.object_value().await?;
    let word = author.name_or_throw()?.unwrap_or("-".into());
    Ok(Some(BackingData::new(StatsData { books: author.book_count_or_throw()?, word })))
}

#[resolver(object = "stats")]
async fn author_stat_line(ctx: FieldContext<author::StatLine>) -> FieldResult<author::StatLine> {
    Ok(ctx.object_value().await?.stats_or_throw()?.map(|it| format!("{}: {}", it.word, it.books)))
}

#[resolver]
async fn query_find(ctx: FieldContext<query::Find>) -> FieldResult<query::Find> {
    let by = ctx.arguments().by()?;
    log(
        &ctx,
        format!("Query.find {} {} {} {}", by.author()?.show(), by.book()?.show(), by.name()?.show(), by.ids()?.show()),
    );
    if let Some(id) = by.author()? {
        return Ok(Some(ctx.node_ref(&id)?.into()));
    }
    if let Some(id) = by.book()? {
        return Ok(Some(ctx.node_ref(&id)?.into()));
    }
    Ok(Some(Tip::builder(&ctx).text(by.name()?.unwrap_or(by.ids()?.show())).build()?.into()))
}

#[resolver]
async fn query_fail_items(ctx: FieldContext<query::FailItems>) -> FieldResult<query::FailItems> {
    let item = |kind| match kind {
        0 => Ok(None),
        1 => Review::builder(&ctx).code("no rating").build().map(Some),
        2 => Review::builder(&ctx).code("no text").rating(2).build().map(Some),
        kind => review(&ctx, kind).map(Some),
    };
    ctx.arguments().kinds()?.into_iter().map(item).collect::<Result<_>>().map(Some)
}
