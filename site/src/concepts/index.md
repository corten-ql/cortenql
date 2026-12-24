# Documentation

How CortenQL works, one subject on each page. The code, the requests and the responses on these pages are compiled and run by the tests of the repository.

New here? [Getting started](../getting-started.md) builds a small app first.

## The basics

Read these three in order. The other pages build on them.

<div class="cq-cards">
<a class="cq-card" href="schema.html"><i>1</i><b>The schema</b><span>The schema comes first, in GraphQL's own language. The Rust types are generated from it.</span></a>
<a class="cq-card" href="modules.html"><i>2</i><b>Modules and composition</b><span>One team's part of the service: its schema files and resolvers. The host only lists the modules.</span></a>
<a class="cq-card" href="field-resolvers.html"><i>3</i><b>Field resolvers</b><span>The code behind one field: its arguments, and the database or client it uses.</span></a>
</div>

## Loading data

| Page | What it is for |
| --- | --- |
| [Required selections](required-selections.md) | A resolver says which other fields it needs, and the engine resolves them first. This is how one team uses data of another without calling its code. |
| [Nodes and global IDs](nodes.md) | Objects that can be loaded by their ID, such as a user or an order, with one resolver for each type. |
| [Batching](batching.md) | A list of 100 items makes one call and not 100. |
| [Connections and pages](connections.md) | Long lists in pages, as the Relay connection specification describes them. |

## Changing data

| Page | What it is for |
| --- | --- |
| [Mutations](mutations.md) | Fields of `Mutation`, and what is different about their resolvers. |

## Who may see what

| Page | What it is for |
| --- | --- |
| [Scopes](scopes.md) | Different schemas for different kinds of clients: the website, internal tools, partners. |
| [Access checks](access-checks.md) | Decisions for each request, by what the request carries. |

## Running a service

| Page | What it is for |
| --- | --- |
| [Errors](errors.md) | What a client gets when a resolver fails, and how to give it a message and a code. |
| [Subscriptions](subscriptions.md) | A client is told each time something happens. |
| [`@defer`](defer.md) | Parts of a response that may arrive later, so that a client does not wait for the slowest field. |
| [Instrumentation](instrumentation.md) | Metrics, traces and logs, through hooks of the engine and not in resolvers. |
| [Limits](limits.md) | What a query may ask for, when clients are not all your own. |

## Beyond these pages

- The [examples](../examples/index.md) are whole services that you can run.
- The [API reference](../api-reference.md) has every type and function.
