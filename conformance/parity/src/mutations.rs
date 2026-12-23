//! Mutations and what they change within a request.
use crate::support::*;
use crate::values::failure;
use cortenql::tenant_api::object::Object as _;
use std::sync::atomic::Ordering;

field!(MutationBump, mutation::Bump, |ctx| {
    let by = ctx.arguments().by()?;
    log(&ctx, format!("Mutation.bump {by}"));
    if by == 13 {
        state("unlucky")
    } else {
        Ok(req(&ctx).counter.fetch_add(by, Ordering::SeqCst) + by)
    }
});

field!(MutationCounter, mutation::Counter, |ctx| Ok(Some(req(&ctx).counter.load(Ordering::SeqCst))));

field!(MutationAddBook, mutation::AddBook, |ctx| {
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
});

field!(MutationRename, mutation::Rename, |ctx| {
    let (id, name) = (ctx.arguments().id()?, ctx.arguments().name()?);
    log(&ctx, format!("Mutation.rename {} {}", id.show(), name.show()));
    if let Some(name) = name {
        req(&ctx).names.lock().unwrap().insert(id.internal_id().to_owned(), name);
    }
    ctx.node_ref(&id).map(Some)
});

field!(MutationPipeline, mutation::Pipeline, |ctx| {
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
});

field!(MutationFailing, mutation::Failing, |ctx| failure(ctx.arguments().kind()?));

field!(LibraryReset, library_mutations::Reset, |ctx| {
    req(&ctx).counter.store(0, Ordering::SeqCst);
    Ok(0)
});

field!(LibraryBumpTwice, library_mutations::BumpTwice, |ctx| {
    let query: Query = ctx.query("{ viewer }", Variables::new()).await?;
    query.viewer_or_throw()?;
    let by = ctx.arguments().by()? * 2;
    Ok(Some(req(&ctx).counter.fetch_add(by, Ordering::SeqCst) + by))
});

field!(MutationPurge, mutation::Purge, |_ctx| Ok(Some(true)));
