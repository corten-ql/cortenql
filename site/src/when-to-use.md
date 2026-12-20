# When to use it

A GraphQL service tends to start with one team and one schema. When more teams add to it, three things get hard: who owns which part, how one part uses data of another without knowing its code, and how a request stays fast when nobody sees all of it. CortenQL is made for that situation.

| Problem | What CortenQL does |
| --- | --- |
| Many teams change one service | Each team has a [tenant](concepts/tenants.md), a crate of its own with a part of the schema and its resolvers. Leaving out a tenant removes its fields. |
| A field needs data that another team owns | The resolver [requires fields](concepts/required-selections.md) of the schema. The engine resolves them first, whoever implements them. |
| The same object is loaded in many places | One [node resolver](concepts/nodes.md) loads it. Everybody else refers to it by its ID. |
| A list of 100 items makes 100 calls | A [batch resolver](concepts/batching.md) gets all of them at once. |
| Clients may not see everything | [Scopes](concepts/scopes.md) give clients different schemas, and [access checks](concepts/access-checks.md) decide for each request. |

## When something else is better

- **A small service of one team.** The schema files, tenants and generated types have a cost that pays off with many contributors. A library that derives the schema from Rust types is simpler.
- **Resolvers in several languages or processes.** All tenants of a service are Rust crates in one program. CortenQL is not a gateway in front of other GraphQL services.
- **Subscriptions.** There are none. A service with a subscription type does not start.
- **Production, today.** The engine follows one that Airbnb runs, and it is [tested against it](project/correctness.md), but this port has not been used in production.
