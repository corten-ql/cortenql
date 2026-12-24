//! Resolvers that are functions with `#[resolver]`, in a running service.
use std::sync::Arc;

use cortenql::prelude::*;
use schema::{book, query, Author, Book, BookLabelArguments};
use serde_json::json;

mod schema {
    cortenql::schema!("tests/schema/functions.graphqls");
}

trait Names: Send + Sync {
    fn author(&self) -> String;
}
struct Tolkien;
impl Names for Tolkien {
    fn author(&self) -> String {
        "Tolkien".into()
    }
}

/// The titles, by the position in the list as the ID.
struct Titles(Vec<&'static str>);
#[provide]
fn titles() -> Titles {
    Titles(vec!["The Hobbit", "The Silmarillion"])
}

// The generated code has a parameter for the context too, which must not hide the function.
#[resolver]
async fn context(ctx: FieldContext<query::Featured>) -> FieldResult<query::Featured> {
    ctx.node_ref(&GlobalID::new("0"))
}

// Has the name of a parameter of other resolvers, and a parameter with the name of a function.
#[resolver]
async fn book(ctx: FieldContext<query::Book>, titles: &Titles) -> FieldResult<query::Book> {
    let id = ctx.arguments().id()?;
    assert!(id.parse::<usize>().is_ok_and(|id| id < titles.0.len()));
    ctx.node_ref(&GlobalID::new(id))
}

#[resolver]
async fn book_node(contexts: BatchNodeContext<Book>, Titles(titles): &Titles) -> BatchNodeResult<Book> {
    contexts.resolve_each(|ctx| {
        let title = titles[ctx.id().internal_id().parse::<usize>().unwrap()];
        Book::builder(ctx)
            .id(ctx.id().clone())
            .title(title)
            .author(ctx.node_ref::<Author>(&GlobalID::new("a"))?)
            .build()
    })
}

// A lifetime with a name is allowed.
#[allow(clippy::needless_lifetimes)]
#[resolver]
async fn author_node<'a>(ctx: NodeContext<Author>, names: &'a dyn Names) -> NodeResult<Author> {
    Author::builder(&ctx).id(ctx.id().clone()).name(names.author()).build()
}

#[resolver(
    object = "title author { name }",
    query = "featured { title @include(if: $quiet) }",
    variables(quiet = computed("Boolean!")),
    provider = quiet,
)]
async fn label(ctx: FieldContext<book::Label>, _: Arc<Titles>, names: Arc<dyn Names>) -> FieldResult<book::Label> {
    let book = ctx.object_value().await?;
    let (title, author) = (book.title_or_throw()?, book.author_or_throw()?.name_or_throw()?);
    assert_eq!(names.author(), author);
    if ctx.arguments().loud()? {
        return Ok(format!("{title}, {author}!").to_uppercase());
    }
    let featured = ctx.query_value().await?.featured_or_throw()?.title_or_throw()?;
    Ok(format!("{title}, {author}, like {featured}"))
}
async fn quiet(ctx: VariablesContext<BookLabelArguments>) -> Result<Variables> {
    Ok(Variables::new().with("quiet", !ctx.arguments().loud()?))
}

/// The number of books in the batch.
#[resolver]
async fn copies(contexts: BatchFieldContext<book::Copies>) -> BatchFieldResult<book::Copies> {
    contexts.resolve_each(|_| Ok(contexts.len() as i32))
}

#[tokio::test]
async fn functions_resolve_fields_and_nodes() -> Result<()> {
    let names: Arc<dyn Names> = Arc::new(Tolkien);
    let module = resolvers!("books", Services::default().with(names))?;
    let service = compose([Module::new(schema::SDL, module)])?.build().await?;
    let query = "{ featured { title copies label(loud: true) } book(id: 1) { copies label(loud: false) } }";
    let result = service.execute(ExecutionInput::new(query), &SchemaId::Base).await?;
    let expected = json!({
        "featured": { "title": "The Hobbit", "copies": 2, "label": "THE HOBBIT, TOLKIEN!" },
        "book": { "copies": 2, "label": "The Silmarillion, Tolkien, like The Hobbit" },
    });
    assert_eq!(json!({ "data": expected }), json!(result.to_specification()));
    Ok(())
}

#[test]
fn a_missing_service_names_the_function() {
    let error = resolvers!("books").err().map(|error| error.to_string()).unwrap_or_default();
    assert!(error.contains("author_node needs a dyn ") || error.contains("label needs a dyn "), "{error}");
}
