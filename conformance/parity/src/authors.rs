//! Nodes that are loaded one by one, fields that require others, and `@parent`.
use crate::books::{book_ref, tip};
use crate::magazines::{magazine_ref, pamphlet_ref};
use crate::support::*;
use cortenql::module::api::object::Object as _;
use cortenql::module::api::scalars::NaiveDate;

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

#[resolver]
async fn author_node(ctx: NodeContext<Author>) -> NodeResult<Author> {
    log(&ctx, format!("Author {}", ctx.id().internal_id()));
    author(&ctx, ctx.id().internal_id())
}

#[resolver(object = "name")]
async fn author_tag(ctx: FieldContext<author::Tag>) -> FieldResult<author::Tag> {
    let prefix = ctx.arguments().prefix()?.show();
    log(&ctx, format!("Author.tag {prefix}"));
    Ok(ctx.object_value().await?.name_or_throw()?.map(|name| format!("{prefix}{name}")))
}

#[resolver(object = "fragment _ on Author { name }")]
async fn author_display_name(ctx: FieldContext<author::DisplayName>) -> FieldResult<author::DisplayName> {
    let (upper, title) = (ctx.arguments().upper()?, ctx.arguments().title()?);
    log(&ctx, format!("Author.displayName {} {}", upper.show(), title.show()));
    let name = ctx.object_value().await?.name_or_throw()?.unwrap_or("anonymous".into());
    let text = title.map_or(name.clone(), |title| format!("{title} {name}"));
    Ok(if upper == Some(true) { text.to_uppercase() } else { text })
}

#[resolver(
    object = "fragment _ on Author { name born @include(if: $long) genres @skip(if: $long) }",
    variables(long = argument("long")),
)]
async fn author_label(ctx: FieldContext<author::Label>) -> FieldResult<author::Label> {
    let author = ctx.object_value().await?;
    let name = author.name()?.show();
    Ok(Some(if ctx.arguments().long()? {
        format!("{name} {}", author.born_or_throw()?.map(|it| it.to_string()).show())
    } else {
        format!("{name} {}", author.genres_or_throw()?.iter().map(Show::show).collect::<Vec<_>>().join("+"))
    }))
}

#[resolver(object = "secret")]
async fn author_secret_length(ctx: FieldContext<author::SecretLength>) -> FieldResult<author::SecretLength> {
    Ok(ctx.object_value().await?.secret_or_throw()?.map(|it| it.len() as i32))
}

#[resolver(object = "email name")]
async fn author_contact(ctx: FieldContext<author::Contact>) -> FieldResult<author::Contact> {
    log(&ctx, "Author.contact".into());
    let author = ctx.object_value().await?;
    Ok(Some(format!("{} <{}>", author.name_or_throw()?.show(), author.email_or_throw()?.show())))
}

#[resolver(object = "email name")]
async fn author_contact_soft(ctx: FieldContext<author::ContactSoft>) -> FieldResult<author::ContactSoft> {
    let author = ctx.object_value().await?;
    Ok(Some(format!("{} <{}>", author.name()?.show(), author.email()?.show())))
}

#[resolver(object = "rivalId rival { name }")]
async fn author_rival_name(ctx: FieldContext<author::RivalName>) -> FieldResult<author::RivalName> {
    let author = ctx.object_value().await?;
    let name = author.rival_or_throw()?.map(|it| it.name_or_throw()).transpose()?.flatten();
    Ok(Some(format!("{} {}", author.rival_id_or_throw()?.show(), name.show())))
}

#[resolver(object = "first: tag(prefix: \"1\") second: tag(prefix: \"2\") n: name")]
async fn author_aliased(ctx: FieldContext<author::Aliased>) -> FieldResult<author::Aliased> {
    let author = ctx.object_value().await?;
    let read = |alias: &str| author.base().read_or_throw::<Option<String>>("tag", Some(alias));
    let name = author.base().read::<String>("name", Some("n"))?;
    Ok(Some(format!("{} {} {}", read("first")?.show(), read("second")?.show(), name.show())))
}

#[resolver(object = "id")]
async fn author_profile(ctx: FieldContext<author::Profile>) -> FieldResult<author::Profile> {
    let n = number(ctx.object_value().await?.id_or_throw()?.internal_id());
    if n == 3 {
        Ok(None)
    } else {
        Profile::builder(&ctx).bio(format!("Bio {n}")).build().map(Some)
    }
}

#[resolver(object = "owner { name displayName(title: \"Dr\") }")]
async fn profile_owner_name(ctx: FieldContext<profile::OwnerName>) -> FieldResult<profile::OwnerName> {
    let owner = ctx.object_value().await?.owner_or_throw()?;
    owner.map(|it| Ok(format!("{} / {}", it.name_or_throw()?.show(), it.display_name_or_throw()?))).transpose()
}

#[resolver]
async fn profile_badges(ctx: FieldContext<profile::Badges>) -> FieldResult<profile::Badges> {
    (1..=ctx.arguments().n()?).map(|it| Badge::builder(&ctx).level(it).build()).collect::<Result<_>>().map(Some)
}

#[resolver(object = "level holder { bio owner { name } }")]
async fn badge_line(ctx: FieldContext<badge::Line>) -> FieldResult<badge::Line> {
    let badge = ctx.object_value().await?;
    let holder = badge.holder_or_throw()?.unwrap();
    let name = holder.owner_or_throw()?.map(|it| it.name_or_throw()).transpose()?.flatten();
    Ok(Some(format!("{} {} {}", badge.level_or_throw()?, holder.bio_or_throw()?.show(), name.show())))
}

#[resolver]
async fn query_author(ctx: FieldContext<query::Author>) -> FieldResult<query::Author> {
    let id = ctx.arguments().id()?;
    log(&ctx, format!("Query.author {}", id.show()));
    if id.internal_id() == "none" {
        Ok(None)
    } else {
        ctx.node_ref(&id).map(Some)
    }
}

#[resolver]
async fn query_authors(ctx: FieldContext<query::Authors>) -> FieldResult<query::Authors> {
    let (ids, limit) = (ctx.arguments().ids()?, ctx.arguments().limit()?);
    log(&ctx, format!("Query.authors {} {}", ids.show(), limit.show()));
    let ids = ids.unwrap_or_else(|| (1..=AUTHORS).map(|it| GlobalID::new(format!("a{it}"))).collect());
    let limit = limit.unwrap_or(99);
    if limit < 0 {
        return argument(format!("Requested element count {limit} is less than zero."));
    }
    ids.iter().take(limit as usize).map(|it| ctx.node_ref(it)).collect()
}

#[resolver]
async fn query_author_built(ctx: FieldContext<query::AuthorBuilt>) -> FieldResult<query::AuthorBuilt> {
    author(&ctx, &format!("a{}", ctx.arguments().n()?)).map(Some)
}

#[resolver]
async fn query_named(ctx: FieldContext<query::Named>) -> FieldResult<query::Named> {
    let n = ctx.arguments().n()?;
    let author = if n % 2 == 0 { author_ref(&ctx, n)? } else { author(&ctx, &format!("a{n}"))? };
    Ok(Some(author.into()))
}
