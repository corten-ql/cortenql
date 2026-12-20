# CortenQL

<div class="cq-hero">
<div>
<p class="cq-hero-title">One GraphQL schema, built by many teams</p>
<p class="cq-hero-lead">CortenQL is a GraphQL framework for Rust. Each team owns a part of the schema and its resolvers, and the service puts them together.</p>
<div class="cq-actions">
<a class="cq-button cq-primary" href="getting-started.html">Get started</a>
<a class="cq-button" href="concepts/index.html">Documentation</a>
<a class="cq-button" href="https://github.com/corten-ql/cortenql">GitHub</a>
</div>
</div>
<div class="cq-panel">
<p class="cq-panel-title">A schema, and the resolver of one of its fields</p>

```graphql
{{#include ../snippets/schema/greetings.graphqls}}
```

```rust,ignore
{{#include ../snippets/getting-started/main.rs:greet}}
```

</div>
</div>

> [!WARNING]
> CortenQL is at an early stage. It is **not yet on crates.io**, it has not been used in production, and its API can still change. For now Cargo takes it from GitHub, as [Getting started](getting-started.md) shows.

## How it works

Each team owns a *tenant*: a part of the schema and the resolvers for it. The service puts the tenants together. For every request, CortenQL plans which resolvers have to run, collects what can be fetched together into batches, and puts the response together.

`schema!` reads the schema while the code compiles, so a resolver for a field that does not exist, or with the wrong type, is a compile error. A field that has no resolver stops the service when it starts, and not a request later.

## Where to go next

<div class="cq-cards">
<a class="cq-card" href="getting-started.html"><i>&gt;_</i><b>Getting started</b><span>Install it and build a small app with two fields, in ten minutes.</span></a>
<a class="cq-card" href="concepts/index.html"><i>{}</i><b>Documentation</b><span>The schema, tenants, resolvers, batching and the rest, one page each.</span></a>
<a class="cq-card" href="examples/index.html"><i>ex</i><b>Examples</b><span>From a starter for the command line to a blog with a database.</span></a>
<a class="cq-card" href="api-reference.html"><i>fn</i><b>API reference</b><span>Every public item of the <code>cortenql</code> crate.</span></a>
<a class="cq-card" href="when-to-use.html"><i>?</i><b>Why CortenQL</b><span>What it is good at, how it compares, and when something else fits better.</span></a>
<a class="cq-card" href="project/correctness.html"><i>ok</i><b>How correctness is checked</b><span>The tests of upstream, and a comparison with the original engine.</span></a>
</div>

## A port of Airbnb Viaduct

CortenQL is a Rust port of the engine of [Airbnb Viaduct](https://github.com/airbnb/viaduct), which is written in Kotlin. The ideas on these pages are Viaduct's. [CortenQL and Airbnb Viaduct](project/viaduct.md) says what was ported and what is different.

**This project is not affiliated with or endorsed by Airbnb.** It has the Apache 2.0 license, like the original. See [LICENSE](repo:LICENSE) and [NOTICE](repo:NOTICE).
