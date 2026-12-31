# API reference

Every public type, trait, function and macro of CortenQL, with its documentation. A service depends on one crate, `cortenql`, and most of what it needs is in the prelude.

<div class="cq-cards">
<a class="cq-card" href="api/cortenql/index.html"><i>::</i><b>The <code>cortenql</code> crate</b><span>Everything a service can use, by kind: structs, traits, functions and macros.</span></a>
<a class="cq-card" href="api/cortenql/prelude/index.html"><i>*</i><b>The prelude</b><span>What <code>use cortenql::prelude::*</code> brings in: resolvers, contexts and results.</span></a>
<a class="cq-card" href="api/cortenql/macro.module.html"><i>!</i><b><code>module!</code></b><span>The macro that reads the folder <code>schema</code>, generates its Rust types and finds the resolvers.</span></a>
</div>

The reference is made from the same commit as these pages. The reference of each release is at [docs.rs/cortenql](https://docs.rs/cortenql).

## Find it by task

| To do this | Look at |
| --- | --- |
| Make a crate a module, with the types of its schema | [`module!`](api:cortenql/macro.module.html) |
| Put a service together | [`compose`](api:cortenql/fn.compose.html), [`Module`](api:cortenql/struct.Module.html), [`CortenQLBuilder`](api:cortenql/struct.CortenQLBuilder.html) |
| Execute operations | [`CortenQL::execute`](api:cortenql/struct.CortenQL.html#method.execute), [`ExecutionInput`](api:cortenql/struct.ExecutionInput.html), [`OperationResult`](api:cortenql/struct.OperationResult.html), [`SchemaId`](api:cortenql/enum.SchemaId.html) |
| Write resolvers | [`#[resolver]`](api:cortenql/attr.resolver.html), [`#[provide]`](api:cortenql/attr.provide.html), [`#[fragment]`](api:cortenql/attr.fragment.html) |
| Use what a resolver gets | [`FieldContext`](api:cortenql/prelude/struct.FieldContext.html), [`NodeContext`](api:cortenql/prelude/struct.NodeContext.html), [`BatchFieldContext`](api:cortenql/prelude/type.BatchFieldContext.html), [`BatchNodeContext`](api:cortenql/prelude/type.BatchNodeContext.html), [`SubscriptionContext`](api:cortenql/prelude/struct.SubscriptionContext.html) |
| Give the result of a resolver | [`FieldResult`](api:cortenql/prelude/type.FieldResult.html), [`NodeResult`](api:cortenql/prelude/type.NodeResult.html), [`BatchFieldResult`](api:cortenql/prelude/type.BatchFieldResult.html), [`BatchNodeResult`](api:cortenql/prelude/type.BatchNodeResult.html), [`Batch`](api:cortenql/prelude/trait.Batch.html), [`SubscriptionResult`](api:cortenql/prelude/type.SubscriptionResult.html) |
| Fail | [`Error`](api:cortenql/struct.Error.html), [`FieldError`](api:cortenql/struct.FieldError.html) |
| Guard a field or a type of the module | [`#[access_check]`](api:cortenql/attr.access_check.html) |
| Guard fields of all modules | [`AccessChecks`](api:cortenql/struct.AccessChecks.html) |

## The other crates

The other crates, such as `cortenql_engine`, are parts of the framework. `cortenql` gives access to them as modules, and some features need that: [instrumentation](concepts/instrumentation.md), and [checks for whole objects](concepts/access-checks.md#checks-for-objects), are in `cortenql::engine`. Expect these modules to change more than the prelude.
