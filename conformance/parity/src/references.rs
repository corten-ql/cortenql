//! Namespaces, and references to root fields.
use crate::authors::{author_ref, genre, AUTHORS};
use crate::books::BOOKS;
use crate::support::*;

field!(LibraryStatsResolver, library::Stats, |ctx| {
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
});

field!(LibraryMakeCover, library::MakeCover, |ctx| {
    let (color, range, size) = (ctx.arguments().color()?, ctx.arguments().range()?, ctx.arguments().size()?);
    let text =
        range.as_ref().map(|it| Ok::<_, Throwable>(format!("{}..{}", it.from()?, it.to()?.show()))).transpose()?;
    log(&ctx, format!("Library.makeCover {color} {} {}", text.show(), size.show()));
    if color == "bad" {
        return state("bad color");
    }
    let artist = range.map(|it| author_ref(&ctx, it.from()?)).transpose()?;
    Cover::builder(&ctx).color(color).size(size).artist(artist).build().map(Some)
});

field!(DeepAnswer, deep_library::Answer, |ctx| Ok(Some(42 + ctx.arguments().plus()?.unwrap_or(-42))));

field!(DeepFeature, deep_library::Feature, |ctx| {
    let arguments = QueryPlainFeatureArguments::builder(&ctx).n(ctx.arguments().n()?).build()?;
    ctx.root_field_ref(query::PlainFeature, arguments).map(Some)
});

field!(QueryRefCover, query::RefCover, |ctx| {
    let range = Range::builder(&ctx).from(2).build()?;
    let mut arguments = LibraryMakeCoverArguments::builder(&ctx).color(ctx.arguments().color()?).range(range);
    if let Some(size) = ctx.arguments().size()? {
        arguments = arguments.size(size);
    }
    ctx.root_field_ref(library::MakeCover, arguments.build()?).map(Some)
});

field!(QueryRefStats, query::RefStats, |ctx| ctx.root_field_ref(library::Stats, NoArguments).map(Some));

field!(QuerySpin, query::Spin, |ctx| {
    let depth = ctx.arguments().depth()?;
    log(&ctx, format!("Query.spin {depth}"));
    let about: Option<SearchResult> = if depth > 0 {
        let arguments = QuerySpinArguments::builder(&ctx).depth(depth - 1).build()?;
        Some(ctx.root_field_ref(query::Spin, arguments)?.into())
    } else {
        None
    };
    Tip::builder(&ctx).text(format!("spin {depth}")).about(about).build().map(Some)
});
