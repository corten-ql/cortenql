//! Nodes that are loaded one by one, fields that require others, and `@parent`.
use crate::books::{book_ref, tip};
use crate::magazines::{magazine_ref, pamphlet_ref};
use crate::support::*;
use cortenql::tenant_api::object::Object as _;
use cortenql::tenant_api::scalars::NaiveDate;

pub(crate) const AUTHORS: i32 = 6;

pub(crate) fn genre(n: i32) -> Genre {
    [Genre::Fiction, Genre::NonFiction, Genre::Science][n.rem_euclid(3) as usize]
}

pub(crate) fn name_of(ctx: &Context, n: i32) -> Option<String> {
    let changed = req(ctx).names.lock().unwrap().get(&format!("a{n}")).cloned();
    changed.or_else(|| (n != 4).then(|| format!("Author {n}")))
}

pub(crate) fn author_ref(ctx: &ResolverContext, n: i32) -> Result<Author> {
    ctx.node_ref(&GlobalID::new(format!("a{n}")))
}

pub(crate) fn author(ctx: &ResolverContext, id: &str) -> Result<Author> {
    let n = number(id);
    if !(1..=AUTHORS).contains(&n) {
        return argument(format!("no author {id}"));
    }
    let is_last = n == AUTHORS;
    let favorite: Titled = match n {
        5 => book_ref(ctx, 99)?.into(),
        n if n % 2 == 1 => book_ref(ctx, n)?.into(),
        n => magazine_ref(ctx, n - 1)?.into(),
    };
    let liked: Vec<Option<SearchResult>> = vec![
        Some(book_ref(ctx, n)?.into()),
        None,
        Some(magazine_ref(ctx, n)?.into()),
        Some(tip(ctx, n)?.into()),
        Some(pamphlet_ref(ctx, n)?.into()),
        Some(author_ref(ctx, n)?.into()),
    ];
    Author::builder(ctx)
        .id(GlobalID::new(id))
        .name(name_of(ctx, n))
        .email(format!("{id}@x.org"))
        .born(NaiveDate::from_ymd_opt(1950 + n, n as u32, 10 + n as u32))
        .genres((0..n % 3).map(|it| genre(n + it)).collect::<Vec<_>>())
        .rival_id((!is_last).then(|| GlobalID::new(format!("a{}", n + 1))))
        .rival(if is_last { None } else { Some(author_ref(ctx, n + 1)?) })
        .favorite(favorite)
        .liked(liked)
        .secret(format!("secret {n}"))
        .build()
}

struct AuthorNode;
#[resolver]
impl NodeResolver<Author> for AuthorNode {
    async fn resolve(&self, ctx: NodeContext<Author>) -> Result<Author> {
        log(&ctx, format!("Author {}", ctx.id().internal_id()));
        author(&ctx, ctx.id().internal_id())
    }
}

field!(AuthorTag, author::Tag, object("name"), |ctx| {
    let prefix = ctx.arguments().prefix()?.show();
    log(&ctx, format!("Author.tag {prefix}"));
    Ok(ctx.object_value().await?.name_or_throw()?.map(|name| format!("{prefix}{name}")))
});

field!(AuthorDisplayName, author::DisplayName, object("fragment _ on Author { name }"), |ctx| {
    let (upper, title) = (ctx.arguments().upper()?, ctx.arguments().title()?);
    log(&ctx, format!("Author.displayName {} {}", upper.show(), title.show()));
    let name = ctx.object_value().await?.name_or_throw()?.unwrap_or("anonymous".into());
    let text = title.map_or(name.clone(), |title| format!("{title} {name}"));
    Ok(if upper == Some(true) { text.to_uppercase() } else { text })
});

field!(
    AuthorLabel,
    author::Label,
    object("fragment _ on Author { name born @include(if: $long) genres @skip(if: $long) }")
        .with_variable(from_argument("long", "long")),
    |ctx| {
        let author = ctx.object_value().await?;
        let name = author.name()?.show();
        Ok(Some(if ctx.arguments().long()? {
            format!("{name} {}", author.born_or_throw()?.map(|it| it.to_string()).show())
        } else {
            format!("{name} {}", author.genres_or_throw()?.iter().map(Show::show).collect::<Vec<_>>().join("+"))
        }))
    }
);

field!(AuthorSecretLength, author::SecretLength, object("secret"), |ctx| {
    Ok(ctx.object_value().await?.secret_or_throw()?.map(|it| it.len() as i32))
});

field!(AuthorContact, author::Contact, object("email name"), |ctx| {
    log(&ctx, "Author.contact".into());
    let author = ctx.object_value().await?;
    Ok(Some(format!("{} <{}>", author.name_or_throw()?.show(), author.email_or_throw()?.show())))
});

field!(AuthorContactSoft, author::ContactSoft, object("email name"), |ctx| {
    let author = ctx.object_value().await?;
    Ok(Some(format!("{} <{}>", author.name()?.show(), author.email()?.show())))
});

field!(AuthorRivalName, author::RivalName, object("rivalId rival { name }"), |ctx| {
    let author = ctx.object_value().await?;
    let name = author.rival_or_throw()?.map(|it| it.name_or_throw()).transpose()?.flatten();
    Ok(Some(format!("{} {}", author.rival_id_or_throw()?.show(), name.show())))
});

field!(AuthorAliased, author::Aliased, object("first: tag(prefix: \"1\") second: tag(prefix: \"2\") n: name"), |ctx| {
    let author = ctx.object_value().await?;
    let read = |alias: &str| author.base().read_or_throw::<Option<String>>("tag", Some(alias));
    let name = author.base().read::<String>("name", Some("n"))?;
    Ok(Some(format!("{} {} {}", read("first")?.show(), read("second")?.show(), name.show())))
});

field!(AuthorProfile, author::Profile, object("id"), |ctx| {
    let n = number(ctx.object_value().await?.id_or_throw()?.internal_id());
    if n == 3 {
        Ok(None)
    } else {
        Profile::builder(&ctx).bio(format!("Bio {n}")).build().map(Some)
    }
});

field!(ProfileOwnerName, profile::OwnerName, object("owner { name displayName(title: \"Dr\") }"), |ctx| {
    let owner = ctx.object_value().await?.owner_or_throw()?;
    owner.map(|it| Ok(format!("{} / {}", it.name_or_throw()?.show(), it.display_name_or_throw()?))).transpose()
});

field!(ProfileBadges, profile::Badges, |ctx| {
    (1..=ctx.arguments().n()?).map(|it| Badge::builder(&ctx).level(it).build()).collect::<Result<_>>().map(Some)
});

field!(BadgeLine, badge::Line, object("level holder { bio owner { name } }"), |ctx| {
    let badge = ctx.object_value().await?;
    let holder = badge.holder_or_throw()?.unwrap();
    let name = holder.owner_or_throw()?.map(|it| it.name_or_throw()).transpose()?.flatten();
    Ok(Some(format!("{} {} {}", badge.level_or_throw()?, holder.bio_or_throw()?.show(), name.show())))
});

field!(QueryAuthor, query::Author, |ctx| {
    let id = ctx.arguments().id()?;
    log(&ctx, format!("Query.author {}", id.show()));
    if id.internal_id() == "none" {
        Ok(None)
    } else {
        ctx.node_ref(&id).map(Some)
    }
});

field!(QueryAuthors, query::Authors, |ctx| {
    let (ids, limit) = (ctx.arguments().ids()?, ctx.arguments().limit()?);
    log(&ctx, format!("Query.authors {} {}", ids.show(), limit.show()));
    let ids = ids.unwrap_or_else(|| (1..=AUTHORS).map(|it| GlobalID::new(format!("a{it}"))).collect());
    let limit = limit.unwrap_or(99);
    if limit < 0 {
        return argument(format!("Requested element count {limit} is less than zero."));
    }
    ids.iter().take(limit as usize).map(|it| ctx.node_ref(it)).collect()
});

field!(QueryAuthorBuilt, query::AuthorBuilt, |ctx| author(&ctx, &format!("a{}", ctx.arguments().n()?)).map(Some));

field!(QueryNamed, query::Named, |ctx| {
    let n = ctx.arguments().n()?;
    let author = if n % 2 == 0 { author_ref(&ctx, n)? } else { author(&ctx, &format!("a{n}"))? };
    Ok(Some(author.into()))
});
