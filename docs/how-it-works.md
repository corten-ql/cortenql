# How CortenQL works

CortenQL is a GraphQL framework for Rust. Several teams build one service with it: each team writes a *module*, which is a part of the schema and the code that gets the data for it. The *engine* of CortenQL answers the queries. It finds out which code has to run, runs it, and puts the answer together.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../site/src/images/how-it-works-dark.svg">
<img src="../site/src/images/how-it-works-light.svg" alt="A client sends a query to the engine. The engine checks it, plans it, runs the resolvers of the modules and builds the answer. A resolver reads its data from a database or a service, and can ask the engine for more.">
</picture>

## What happens to a query

1. **Check.** The engine compares the query with the schema that this client may see. If the query asks for something that is not there, the client gets an error, and no resolver runs.
2. **Plan.** It finds the *resolvers* that the query needs. A resolver is a function that gets the value of a field, or loads an object such as an author. Resolvers say which other fields they need, and those become a part of the plan.
3. **Run.** It calls the resolvers. Those that do not need each other run at the same time, and a resolver that needs other fields waits only for these. If many objects need the same resolver, it can get all of them in one call.
4. **Answer.** It checks that the values fit the schema and puts them together in the shape of the query. If a resolver failed, its field has an error, and the client still gets the rest that does not depend on it.

## An example

The [blog app](../examples/blog-app/README.md) has two modules. `accounts` has the authors, and `posts` has the posts. A post has a `byline`, which is made of its title and the name of its author:

```graphql
{
  posts(first: 3) {
    edges { node { byline } }
  }
}
```

```json
{
  "data": {
    "posts": {
      "edges": [
        { "node": { "byline": "Nanoseconds, by Grace" } },
        { "node": { "byline": "The first loop, by Ada" } },
        { "node": { "byline": "On go to, by Edsger" } }
      ]
    }
  }
}
```

The client only asks for the byline. This is what the engine does:

1. It calls the resolver of `posts`, which reads the posts from the database. Each post has its title and the ID of its author.
2. The resolver of `byline` needs the name of the author, so the engine gets the authors first. It asks the module `accounts` for all three in one call, which reads them with one statement.
3. It calls the resolver of `byline` for each post, with the title and the name.
4. It sends the three bylines. The client did not ask for the names, so they are not in the answer.

These are two database statements, and they would also be two for a hundred posts. The module `posts` does not know how authors are stored, and it does not use any code of `accounts`.

## How a resolver gets data of another module

There are two ways, and both go through the engine and never directly to the other module.

**It says what it needs.** The engine then has the fields ready when it calls the resolver. This is the usual way, and the resolver of `byline` does it:

```rust
#[resolver(object = "title author { name }")]
async fn byline(ctx: FieldContext<post::Byline>) -> FieldResult<post::Byline> {
    let post = ctx.object_value().await?;
    Ok(format!("{}, by {}", post.title_or_throw()?, post.author_or_throw()?.name_or_throw()?))
}
```

**It asks while it runs.** This is the dashed arrow in the picture. A resolver can send a query of its own to the engine, which goes through the same steps within the same request. The blog does this to find out who publishes a post:

```rust
let query: Query = ctx.query("{ viewer { id } }", Variables::new()).await?;
```

## What is checked before the first query

Many mistakes never reach a client:

- **When the code compiles**, the Rust types are made from the schema. A resolver for a field that does not exist, or one that returns the wrong type, does not compile.
- **When the service starts**, the engine checks that each field that needs a resolver has one, and that resolvers do not wait for each other in a circle. If something is wrong, the service does not start and says why.

## Where to go next

- [Getting started](getting-started.md) builds a small service.
- [The architecture](architecture.md) says which crate does what, for people who work on CortenQL itself.
