//! Mutations and what they change within a request.
use crate::support::*;
use crate::values::failure;
use cortenql::module::api::object::Object as _;
use std::sync::atomic::Ordering;

#[resolver]
async fn mutation_bump(ctx: FieldContext<mutation::Bump>) -> FieldResult<mutation::Bump> {
    let by = ctx.arguments().by()?;
    log(&ctx, format!("Mutation.bump {by}"));
    if by == 13 {
        state("unlucky")
    } else {
        Ok(req(&ctx).counter.fetch_add(by, Ordering::SeqCst) + by)
    }
}

#[resolver]
async fn mutation_counter(ctx: FieldContext<mutation::Counter>) -> FieldResult<mutation::Counter> {
    Ok(Some(req(&ctx).counter.load(Ordering::SeqCst)))
}

#[resolver]
async fn mutation_add_book(ctx: FieldContext<mutation::AddBook>) -> FieldResult<mutation::AddBook> {
    let input = ctx.arguments().input()?;
    Book::builder(&ctx)
        .id(GlobalID::new("b77"))
        .title(input.title()?)
        .genre(input.genre()?)
        .price(input.price()?)
        .published(input.published()?)
        .metadata(input.metadata()?)
        .author(ctx.node_ref(&input.author_id()?)?)
        .build()
        .map(Some)
}

#[resolver]
async fn mutation_rename(ctx: FieldContext<mutation::Rename>) -> FieldResult<mutation::Rename> {
    let (id, name) = (ctx.arguments().id()?, ctx.arguments().name()?);
    log(&ctx, format!("Mutation.rename {} {}", id.show(), name.show()));
    if let Some(name) = name {
        req(&ctx).names.lock().unwrap().insert(id.internal_id().to_owned(), name);
    }
    ctx.node_ref(&id).map(Some)
}

#[resolver]
async fn mutation_pipeline(ctx: FieldContext<mutation::Pipeline>) -> FieldResult<mutation::Pipeline> {
    let operation = "mutation($n: Int!, $id: ID!) { a: bump(by: $n) b: bump(by: 2) rename(id: $id, name: \"Piped\") { name displayName(upper: true) } }";
    let variables = Variables::new().with("n", ctx.arguments().n()?).with("id", GlobalID::<Author>::new("a2"));
    let result: Mutation = ctx.mutation(operation, variables).await?;
    let names: Query = ctx.query("{ authors(limit: 2) { name } }", Variables::new()).await?;
    let names =
        names.authors_or_throw()?.iter().map(|it| Ok(it.name_or_throw()?.show())).collect::<Result<Vec<_>>>()?;
    let bump = |alias: &str| result.base().read_or_throw::<i32>("bump", Some(alias));
    let (a, b) = (bump("a")?, bump("b")?);
    let renamed = result.rename_or_throw()?.map(|it| it.display_name_or_throw()).transpose()?;
    Ok(Some(format!("{} {} {} {}", a, b, renamed.show(), list(names))))
}

#[resolver]
async fn mutation_failing(ctx: FieldContext<mutation::Failing>) -> FieldResult<mutation::Failing> {
    failure(ctx.arguments().kind()?)
}

#[resolver]
async fn library_reset(ctx: FieldContext<library_mutations::Reset>) -> FieldResult<library_mutations::Reset> {
    req(&ctx).counter.store(0, Ordering::SeqCst);
    Ok(0)
}

#[resolver]
async fn library_bump_twice(
    ctx: FieldContext<library_mutations::BumpTwice>,
) -> FieldResult<library_mutations::BumpTwice> {
    let query: Query = ctx.query("{ viewer }", Variables::new()).await?;
    query.viewer_or_throw()?;
    let by = ctx.arguments().by()? * 2;
    Ok(Some(req(&ctx).counter.fetch_add(by, Ordering::SeqCst) + by))
}

#[resolver]
async fn mutation_purge(_ctx: FieldContext<mutation::Purge>) -> FieldResult<mutation::Purge> {
    Ok(Some(true))
}
