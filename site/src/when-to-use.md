# Why CortenQL

Most GraphQL services start with one team and one schema, and that works well. It gets hard when the fifth team adds its part. CortenQL is built for that moment: **one schema and one service, with many teams behind it.**

## What goes wrong without it

- **Nobody knows who owns what.** Types and resolvers of all teams are side by side, and a change to one breaks another.
- **Teams call each other's code.** A field of one team needs data of another, so it imports its functions. Soon everything depends on everything.
- **Requests get slow, and nobody sees why.** Each team loads what it needs. The same object is loaded five times, and a list of 100 items makes 100 calls.

## What CortenQL does about it

| You want | CortenQL gives you |
| --- | --- |
| Clear ownership | Each team has a [module](concepts/modules.md): a crate of its own with its part of the schema and its resolvers. Leaving out a module removes its fields, and nothing else changes. |
| Data of another team, without its code | A resolver [requires fields](concepts/required-selections.md) of the schema. The engine resolves them first, whoever implements them. |
| One place that loads an object | A [node resolver](concepts/nodes.md) for each type. Everybody else refers to the object by its ID. |
| One call for a list | A [batch resolver](concepts/batching.md) gets all items at once. |
| Mistakes found early | The Rust types come [from the schema](concepts/schema.md). A resolver for a field that does not exist does not compile, and a field without a resolver stops the service when it starts. |
| Different clients, different views | [Scopes](concepts/scopes.md) give clients different schemas, and [access checks](concepts/access-checks.md) decide for each request. |

These ideas are not new. They are those of [Viaduct](project/viaduct.md), which Airbnb built for its own service with many teams, and CortenQL is a port of its engine to Rust.

## How it compares

| | A library that derives the schema from Rust types | A gateway in front of several GraphQL services | CortenQL |
| --- | --- | --- | --- |
| The schema is written as | Rust types and attributes | GraphQL files, one set for each service | GraphQL files, one part for each team |
| Teams are separated by | modules of one program, by agreement | services and the network | crates, one module each |
| Data of another team comes from | a call to its code | another request through the gateway | fields that the resolver requires |
| It runs as | one program | a gateway and a service for each team | one program |

## When something else is better

- **A small service of one team.** Schema files, modules of their own and generated types have a cost that pays off with many contributors. A library that derives the schema from Rust types is simpler.
- **Resolvers in several languages or processes.** All modules of a service are Rust crates in one program. CortenQL is not a gateway.
- **Subscriptions over a WebSocket.** CortenQL gives [the result for each event](concepts/subscriptions.md), and the server sends it. There is ready code for plain HTTP, but not for a WebSocket.
- **A service that needs years of experience behind it.** The engine follows one that Airbnb runs, it is [tested against it](project/correctness.md), and [SideNote](https://sidenote.md) runs on this port. But it is at version 0.2, and few others have used it yet.

## Next

[Getting started](getting-started.md) builds a small app, on one page.
