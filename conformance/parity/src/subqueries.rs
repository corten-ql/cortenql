//! What resolvers read from the query type: requirements with variables, named fragments and `ctx.query`.
use crate::support::*;
use cortenql::tenant_api::object::Object as _;

field!(
    QueryCombined,
    query::Combined,
    Requirements::query("fragment _ on Query { author(id: $id) { name books(limit: $n) { title } } }")
        .with_variable(from_argument("id", "id"))
        .with_variable(from_argument("n", "n")),
    |ctx| {
        let Some(it) = ctx.query_value().await?.author_or_throw()? else { return Ok(None) };
        let name = it.name_or_throw()?.show();
        let titles = it.books_or_throw()?.map(|books| {
            let titles = books.into_iter().map(|it| Ok(it.map(|it| it.title_or_throw()).transpose()?.show()));
            titles.collect::<Result<Vec<_>>>().map(list)
        });
        Ok(Some(format!("{name} {}", titles.transpose()?.show())))
    }
);

field!(
    QueryChained,
    query::Chained,
    Requirements::query(
        "fragment _ on Query { one: author(id: $id) { name } two: author(id: $id) { tag(prefix: $rid) } }"
    )
    .with_variable(from_argument("id", "id"))
    .with_variable(Variable::from_query_field("rid", "one.name")),
    |ctx| {
        let two = ctx.query_value().await?.base().read_or_throw::<Option<Author>>("author", Some("two"))?;
        Ok(two.map(|it| it.tag_or_throw()).transpose()?.flatten())
    }
);

field!(
    QueryViaProvider,
    query::ViaProvider,
    {
        let types = ["id: ID!", "up: Boolean"];
        let provider = VariablesProvider::new(&types, |ctx: VariablesContext<QueryViaProviderArguments>| async move {
            let id = Variables::new().with("id", GlobalID::<Author>::new("a2"));
            Ok(match ctx.arguments().kind()?.as_deref() {
                Some("up") => id.with("up", true),
                Some("null") => id.with("up", None::<bool>),
                Some("omit") => id,
                Some("extra") => id.with("up", true).with("more", 1),
                Some("bad") => return state("bad provider"),
                _ => id.with("up", false),
            })
        });
        Requirements::query("author(id: $id) { displayName(upper: $up) }").with_variables_provider(provider)
    },
    |ctx| ctx.query_value().await?.author_or_throw()?.map(|it| it.display_name_or_throw()).transpose()
);

field!(
    QueryViaFragment,
    query::ViaFragment,
    Requirements::query("fragment Main on Query { author(id: $id) { ...AuthorCard } }")
        .with_variable(from_argument("id", "id")),
    |ctx| {
        let Some(it) = ctx.query_value().await?.author_or_throw()? else { return Ok(None) };
        let born = it.born_or_throw()?.map(|it| it.to_string());
        Ok(Some(format!(
            "{} {} {} {}",
            it.id_or_throw()?.show(),
            it.name_or_throw()?.show(),
            born.show(),
            it.display_name_or_throw()?
        )))
    }
);

field!(QueryViaSub, query::ViaSub, |ctx| {
    let short = ctx.arguments().short()?.unwrap_or(true);
    let operation = "query($id: ID!, $short: Boolean!) { author(id: $id) { ...AuthorCard books(limit: 1) @skip(if: $short) { title summary(length: null) } } }";
    let query: Query =
        ctx.query(operation, Variables::new().with("id", ctx.arguments().id()?).with("short", short)).await?;
    let Some(author) = query.author_or_throw()? else { return Ok(Some("nobody".into())) };
    let name = author.display_name_or_throw()?;
    let books = if short {
        "-".into()
    } else {
        let summary = |it: Option<Book>| Ok(it.map(|it| it.summary_or_throw()).transpose()?.flatten().show());
        author
            .books_or_throw()?
            .map(|it| it.into_iter().map(summary).collect::<Result<Vec<_>>>().map(list))
            .transpose()?
            .show()
    };
    Ok(Some(format!("{name} {books}")))
});

field!(QueryViaNode, query::ViaNode, |ctx| {
    let operation = "query($id: ID!) { node(id: $id) { __typename id ... on Titled { title } ... on Named { name } } }";
    let query: Query = ctx.query(operation, Variables::new().with("id", ctx.arguments().id()?)).await?;
    Ok(Some(match query.node_or_throw()? {
        Some(Node::Author(it)) => format!("author {}", it.name_or_throw()?.show()),
        Some(Node::Book(it)) => format!("book {}", it.title_or_throw()?),
        Some(Node::Magazine(it)) => format!("magazine {}", it.title_or_throw()?),
        Some(Node::Pamphlet(it)) => format!("pamphlet {}", it.title_or_throw()?),
        None => "nothing".into(),
        #[allow(unreachable_patterns)]
        _ => "other".into(),
    }))
});
