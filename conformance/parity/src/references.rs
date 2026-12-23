//! Namespaces, and references to root fields.
use crate::authors::{author_ref, genre, AUTHORS};
use crate::books::BOOKS;
use crate::support::*;

#[resolver]
async fn library_stats_resolver(ctx: FieldContext<library::Stats>) -> FieldResult<library::Stats> {
    log(&ctx, "Library.stats".into());
    let count = |it: Genre| {
        let count = (1..=BOOKS).filter(|n| genre(*n) == it).count() as i32;
        GenreCount::builder(&ctx).genre(it).count(count).build()
    };
    let counts =
        [Genre::Fiction, Genre::NonFiction, Genre::Science].map(count).into_iter().collect::<Result<Vec<_>>>()?;
    LibraryStats::builder(&ctx)
        .books(BOOKS)
        .authors(AUTHORS)
        .ratio(BOOKS as f64 / 7.0)
        .per_genre(counts)
        .build()
        .map(Some)
}

#[resolver]
async fn library_make_cover(ctx: FieldContext<library::MakeCover>) -> FieldResult<library::MakeCover> {
    let (color, range, size) = (ctx.arguments().color()?, ctx.arguments().range()?, ctx.arguments().size()?);
    let text =
        range.as_ref().map(|it| Ok::<_, Throwable>(format!("{}..{}", it.from()?, it.to()?.show()))).transpose()?;
    log(&ctx, format!("Library.makeCover {color} {} {}", text.show(), size.show()));
    if color == "bad" {
        return state("bad color");
    }
    let artist = range.map(|it| author_ref(&ctx, it.from()?)).transpose()?;
    Cover::builder(&ctx).color(color).size(size).artist(artist).build().map(Some)
}

#[resolver]
async fn deep_answer(ctx: FieldContext<deep_library::Answer>) -> FieldResult<deep_library::Answer> {
    Ok(Some(42 + ctx.arguments().plus()?.unwrap_or(-42)))
}

#[resolver]
async fn deep_feature(ctx: FieldContext<deep_library::Feature>) -> FieldResult<deep_library::Feature> {
    let arguments = QueryPlainFeatureArguments::builder(&ctx).n(ctx.arguments().n()?).build()?;
    ctx.root_field_ref(query::PlainFeature, arguments).map(Some)
}

#[resolver]
async fn query_ref_cover(ctx: FieldContext<query::RefCover>) -> FieldResult<query::RefCover> {
    let range = Range::builder(&ctx).from(2).build()?;
    let mut arguments = LibraryMakeCoverArguments::builder(&ctx).color(ctx.arguments().color()?).range(range);
    if let Some(size) = ctx.arguments().size()? {
        arguments = arguments.size(size);
    }
    ctx.root_field_ref(library::MakeCover, arguments.build()?).map(Some)
}

#[resolver]
async fn query_ref_stats(ctx: FieldContext<query::RefStats>) -> FieldResult<query::RefStats> {
    ctx.root_field_ref(library::Stats, NoArguments).map(Some)
}

#[resolver]
async fn query_spin(ctx: FieldContext<query::Spin>) -> FieldResult<query::Spin> {
    let depth = ctx.arguments().depth()?;
    log(&ctx, format!("Query.spin {depth}"));
    let about: Option<SearchResult> = if depth > 0 {
        let arguments = QuerySpinArguments::builder(&ctx).depth(depth - 1).build()?;
        Some(ctx.root_field_ref(query::Spin, arguments)?.into())
    } else {
        None
    };
    Tip::builder(&ctx).text(format!("spin {depth}")).about(about).build().map(Some)
}
