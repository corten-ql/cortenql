//! Selective resolvers, which give only what is selected, and interfaces and unions.
use crate::authors::{author, author_ref};
use crate::books::{book_ref, tip};
use crate::support::*;
use cortenql::batching::batch_by_own_fields;

pub(crate) fn magazine_ref(ctx: &ResolverContext, n: i32) -> Result<Magazine> {
    ctx.node_ref(&GlobalID::new(format!("m{n}")))
}

pub(crate) fn pamphlet_ref(ctx: &ResolverContext, n: i32) -> Result<Pamphlet> {
    ctx.node_ref(&GlobalID::new(format!("p{n}")))
}

#[resolver]
async fn magazine_node(ctx: NodeContext<Magazine>) -> NodeResult<Magazine> {
    let id = ctx.id().internal_id();
    let n = number(id);
    let selections = ctx.selections();
    let full = !req(&ctx).runs_again;
    log(&ctx, format!("Magazine {id} {} {}", fields(&selections), fields(&ctx.owned_selections()?)));
    if !(1..=4).contains(&n) {
        return argument(format!("no magazine {id}"));
    }
    let mut magazine = Magazine::builder(&ctx);
    if full || selections.contains(magazine::Id)? {
        magazine = magazine.id(ctx.id().clone());
    }
    if full || selections.contains(magazine::Title)? {
        magazine = magazine.title(format!("Magazine {n}"));
    }
    if full || selections.contains(magazine::Issue)? {
        magazine = magazine.issue(n);
    }
    if full || selections.contains(magazine::Editor)? {
        magazine = magazine.editor(author_ref(&ctx, n)?);
    }
    if full || selections.contains(magazine::Cover)? {
        let inner = selections.selection_set_for(magazine::Cover)?;
        let mut cover = Cover::builder(&ctx);
        if full || inner.contains(cover::Color)? {
            cover = cover.color((n != 2).then(|| format!("red{n}")));
        }
        if full || inner.contains(cover::Size)? {
            cover = cover.size(n);
        }
        if full || inner.contains(cover::Artist)? {
            cover = cover.artist(author_ref(&ctx, n + 1)?);
        }
        magazine = magazine.cover(cover.build()?);
    }
    if full || selections.contains(magazine::Articles)? {
        let inner = selections.selection_set_for(magazine::Articles)?;
        let mut articles = vec![];
        for it in 1..=n {
            let mut article = Article::builder(&ctx);
            if full || inner.contains(article::Title)? {
                article = article.title(format!("Article {n}.{it}"));
            }
            if full || inner.contains(article::Words)? {
                article = article.words(it * 50);
            }
            if full || inner.contains(article::Writer)? {
                article = article.writer(if it == 2 { None } else { Some(author_ref(&ctx, it)?) });
            }
            articles.push(article.build()?);
        }
        magazine = magazine.articles(articles);
    }
    magazine.build()
}

#[resolver(object = "title issue")]
async fn magazine_headline(ctx: FieldContext<magazine::Headline>) -> FieldResult<magazine::Headline> {
    let it = ctx.object_value().await?;
    Ok(Some(format!("{} #{}", it.title_or_throw()?, it.issue_or_throw()?.show())))
}

#[resolver(object = "issue")]
async fn magazine_sponsor(ctx: FieldContext<magazine::Sponsor>) -> FieldResult<magazine::Sponsor> {
    author_ref(&ctx, ctx.object_value().await?.issue_or_throw()?.unwrap() + 2).map(Some)
}

#[resolver(object = "cover { size artist { name } caption(lang: \"de\") }")]
async fn magazine_cover_line(ctx: FieldContext<magazine::CoverLine>) -> FieldResult<magazine::CoverLine> {
    let Some(it) = ctx.object_value().await?.cover_or_throw()? else { return Ok(None) };
    let name = it.artist_or_throw()?.map(|it| it.name_or_throw()).transpose()?.flatten();
    Ok(Some(format!("{} {} {}", it.size_or_throw()?.show(), name.show(), it.caption_or_throw()?.show())))
}

#[resolver(object = "color")]
async fn cover_caption(ctx: FieldContext<cover::Caption>) -> FieldResult<cover::Caption> {
    Ok(Some(format!("{}:{}", ctx.arguments().lang()?.show(), ctx.object_value().await?.color_or_throw()?.show())))
}

#[resolver(object = "title words")]
async fn article_teaser(ctx: FieldContext<article::Teaser>) -> FieldResult<article::Teaser> {
    let it = ctx.object_value().await?;
    Ok(Some(format!("{} ({})", it.title_or_throw()?, it.words_or_throw()?.show())))
}

#[resolver]
async fn pamphlet_node(contexts: BatchNodeContext<Pamphlet>) -> BatchNodeResult<Pamphlet> {
    batch_by_own_fields(contexts, |group| async move {
        let ids = || group.contexts.iter().map(|it| it.id().internal_id().to_owned());
        let key = sorted(group.key.iter().map(|it| it.field_name.clone()));
        log(&group.contexts[0], format!("Pamphlet group {} {key}", sorted(ids())));
        if ids().any(|id| id == "p6") {
            return state("group with p6");
        }
        let load = |ctx: &NodeContext<Pamphlet>| {
            let full = !req(ctx).runs_again;
            let n = number(ctx.id().internal_id());
            if !(1..=5).contains(&n) || n == 4 {
                return argument(format!("no pamphlet p{n}"));
            }
            let selections = ctx.selections();
            let mut pamphlet = Pamphlet::builder(ctx);
            if full || selections.contains(pamphlet::Id)? {
                pamphlet = pamphlet.id(ctx.id().clone());
            }
            if full || selections.contains(pamphlet::Title)? {
                pamphlet = pamphlet.title(format!("Pamphlet {n}"));
            }
            if full || selections.contains(pamphlet::Topic)? {
                pamphlet = pamphlet.topic(format!("Topic {n}"));
            }
            if full || selections.contains(pamphlet::Folds)? {
                pamphlet = pamphlet.folds(n);
            }
            if full || selections.contains(pamphlet::About)? {
                let about: SearchResult = match n {
                    1 => book_ref(ctx, 1)?.into(),
                    2 => magazine_ref(ctx, 2)?.into(),
                    n => tip(ctx, n)?.into(),
                };
                pamphlet = pamphlet.about(about);
            }
            pamphlet.build()
        };
        Ok(group.contexts.iter().map(|ctx| (ctx.clone(), load(ctx))).collect())
    })
    .await
}

#[resolver(object = "folds topic")]
async fn pamphlet_slogan(ctx: FieldContext<pamphlet::Slogan>) -> FieldResult<pamphlet::Slogan> {
    let it = ctx.object_value().await?;
    Ok(Some(format!("{}x{}", it.topic_or_throw()?.show(), it.folds_or_throw()?.show())))
}

#[resolver(object = "favorite { __typename id title ... on Book { price } ... on Magazine { issue } }")]
async fn author_favorite_title(ctx: FieldContext<author::FavoriteTitle>) -> FieldResult<author::FavoriteTitle> {
    Ok(Some(match ctx.object_value().await?.favorite_or_throw()? {
        Some(Titled::Book(it)) => {
            format!("book {} {}", it.title_or_throw()?, it.price_or_throw()?.unwrap_or(0.0) >= 2.0)
        }
        Some(Titled::Magazine(it)) => format!("magazine {} {}", it.title_or_throw()?, it.issue_or_throw()?.show()),
        None => "nothing".into(),
        _ => "other".into(),
    }))
}

#[resolver]
async fn query_magazine(ctx: FieldContext<query::Magazine>) -> FieldResult<query::Magazine> {
    magazine_ref(&ctx, ctx.arguments().n()?).map(Some)
}

#[resolver]
async fn query_pamphlets(ctx: FieldContext<query::Pamphlets>) -> FieldResult<query::Pamphlets> {
    let load = |n| if n == 0 { Ok(None) } else { pamphlet_ref(&ctx, n).map(Some) };
    ctx.arguments().ns()?.into_iter().map(load).collect::<Result<_>>().map(Some)
}

#[resolver]
async fn query_search(ctx: FieldContext<query::Search>) -> FieldResult<query::Search> {
    let find = |c: char| -> Result<Option<SearchResult>> {
        Ok(Some(match c {
            'a' => author_ref(&ctx, 1)?.into(),
            'b' => book_ref(&ctx, 2)?.into(),
            'm' => magazine_ref(&ctx, 1)?.into(),
            'x' => magazine_ref(&ctx, 3)?.into(),
            'p' => pamphlet_ref(&ctx, 2)?.into(),
            't' => tip(&ctx, 1)?.into(),
            'A' => author(&ctx, "a2")?.into(),
            c => match c.to_digit(10) {
                Some(n) => author_ref(&ctx, n as i32)?.into(),
                None => return Ok(None),
            },
        }))
    };
    ctx.arguments().text()?.chars().map(find).collect::<Result<_>>().map(Some)
}

#[resolver]
async fn query_titled(ctx: FieldContext<query::Titled>) -> FieldResult<query::Titled> {
    let find = |id: GlobalID<Titled>| -> Result<Option<Titled>> {
        let n = number(id.internal_id());
        Ok(Some(match id.type_name() {
            "Book" => book_ref(&ctx, n)?.into(),
            "Magazine" => magazine_ref(&ctx, n)?.into(),
            "Pamphlet" => pamphlet_ref(&ctx, n)?.into(),
            other => return argument(format!("not titled: {other}")),
        }))
    };
    ctx.arguments().ids()?.into_iter().map(find).collect::<Result<_>>().map(Some)
}
