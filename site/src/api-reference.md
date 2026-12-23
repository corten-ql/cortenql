# API reference

Every public type, trait, function and macro of CortenQL, with its documentation. A service depends on one crate, `cortenql`, and most of what it needs is in the prelude.

<div class="cq-cards">
<a class="cq-card" href="api/cortenql/index.html"><i>::</i><b>The <code>cortenql</code> crate</b><span>Everything a service can use, by kind: structs, traits, functions and macros.</span></a>
<a class="cq-card" href="api/cortenql/prelude/index.html"><i>*</i><b>The prelude</b><span>What <code>use cortenql::prelude::*</code> brings in: resolvers, contexts and results.</span></a>
<a class="cq-card" href="api/cortenql/macro.schema.html"><i>!</i><b><code>schema!</code></b><span>The macro that generates the Rust types of a schema.</span></a>
</div>

The reference is made from the same commit as these pages. Once CortenQL is on crates.io, the reference of each release will also be at [docs.rs/cortenql](https://docs.rs/cortenql).

## Find it by task

| To do this | Look at |
| --- | --- |
| Generate the types of a schema | [`schema!`](api:cortenql/macro.schema.html) |
| Put a service together | [`compose`](api:cortenql/fn.compose.html), [`Tenant`](api:cortenql/struct.Tenant.html), [`CortenQLBuilder`](api:cortenql/struct.CortenQLBuilder.html) |
| Execute operations | [`CortenQL::execute`](api:cortenql/struct.CortenQL.html#method.execute), [`ExecutionInput`](api:cortenql/struct.ExecutionInput.html), [`SchemaId`](api:cortenql/enum.SchemaId.html) |
| Write resolvers | [`#[resolver]`](api:cortenql/attr.resolver.html), [`#[provide]`](api:cortenql/attr.provide.html), [`#[fragment]`](api:cortenql/attr.fragment.html), [`FieldResolver`](api:cortenql/prelude/trait.FieldResolver.html), [`NodeResolver`](api:cortenql/prelude/trait.NodeResolver.html), [`BatchFieldResolver`](api:cortenql/prelude/trait.BatchFieldResolver.html), [`BatchNodeResolver`](api:cortenql/prelude/trait.BatchNodeResolver.html) |
| Use what a resolver gets | [`FieldContext`](api:cortenql/prelude/struct.FieldContext.html), [`NodeContext`](api:cortenql/prelude/struct.NodeContext.html), [`BatchFieldContext`](api:cortenql/prelude/type.BatchFieldContext.html), [`BatchNodeContext`](api:cortenql/prelude/type.BatchNodeContext.html) |
| Give the result of a resolver | [`FieldResult`](api:cortenql/prelude/type.FieldResult.html), [`NodeResult`](api:cortenql/prelude/type.NodeResult.html), [`BatchFieldResult`](api:cortenql/prelude/type.BatchFieldResult.html), [`BatchNodeResult`](api:cortenql/prelude/type.BatchNodeResult.html), [`Batch`](api:cortenql/prelude/trait.Batch.html) |
| Fail | [`Throwable`](api:cortenql/struct.Throwable.html), [`FieldError`](api:cortenql/struct.FieldError.html) |
| Guard fields | [`AccessChecks`](api:cortenql/struct.AccessChecks.html) |

## The other crates

The other crates, such as `cortenql_engine`, are parts of the framework. `cortenql` gives access to them as modules, and some features need that: [instrumentation](concepts/instrumentation.md), and [checks for whole objects](concepts/access-checks.md#checks-for-objects), are in `cortenql::engine`. Expect these modules to change more than the prelude.
