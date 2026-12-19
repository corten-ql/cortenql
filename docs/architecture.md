# Architecture

## Crates

```
viaduct            what a service depends on: re-exports and a prelude
  viaduct_service         builder, schema registry with scopes, executing operations, GraphiQL
  viaduct_tenant_runtime  tenant modules, #[resolver] registration, adapters from resolvers to the engine
    viaduct_tenant_api    resolver traits, contexts, global IDs, connections, generated-type support
    viaduct_macros        the #[resolver] attribute (proc macro)
  viaduct_engine          planning and execution
    viaduct_graphql       documents, schemas, validation, the schema model
      viaduct_errors      Throwable and the error classes
viaduct_codegen    Rust types from a schema; used in build scripts only
```

A crate depends only on crates below it. The engine knows nothing about services or tenants: it sees resolvers as executors behind traits in `viaduct_engine::api`.

## What happens to a request

1. **Service.** `StandardViaduct::execute` picks the schema for the `SchemaId` of the request. Each schema of a scope has its own engine, and all of them share the full schema for resolvers.
2. **Document.** The engine parses and validates the operation against the client's schema. Prepared documents are cached by their text.
3. **Plan.** `runtime::query_plan` turns the operation into a plan: the fields to resolve, and for each resolver the *required selections* it declared, as child plans. Plans are cached.
4. **Execution.** `runtime::execution` walks the plan. Each object has a result store (`object_data`) where a field is resolved once, however many resolvers and selections need it. Fields of one level start together; a field waits only for what its resolver requires.
5. **Resolvers.** `runtime::resolvers` calls the executors of tenant modules. Calls to the same resolver that start in the same tick are collected into one batch (`dataloader`). Node references are resolved by the node resolver of their type, again in batches.
6. **Completion.** Values are checked against the schema, errors get their path and location, and nulls move up to the nearest nullable field.
7. **Result.** Without `@defer` there is one result. With it, `runtime::incremental` delivers an initial result and then updates as deferred groups finish.

## Inside the engine

| Module | Concern |
| --- | --- |
| `api` | the traits and values that the service and the tenant runtime use |
| `runtime::query_plan` | building and caching plans |
| `runtime::select` | selection sets as resolvers see them |
| `runtime::execution` | walking the plan, completing values, collecting errors |
| `runtime::resolvers` | calling field and node resolvers, access checks |
| `runtime::object_data` | results of one object, resolved lazily and once |
| `runtime::mat` | selective resolvers: running a resolver again when more of its fields are needed |
| `runtime::incremental` | `@defer`: groups, the order of updates, validation |
| `runtime::instrumentation` | hooks around operations, fields and resolvers |
| `runtime::tenant_loading` | checks at startup: missing resolvers, invalid required selections, variables |
| `wiring` | creates an engine from a schema and modules; the built-in `node` and `nodes` fields |
| `dataloader`, `deferred` | batching by tick, and results that are either ready or pending |

## Tenant modules

A `TenantModule` is a list of resolvers with what the engine has to know about each: the field or node type, whether it batches, whether it is selective, and its required selections. `#[resolver]` adds an entry to a list that the linker collects (`inventory`), and `tenant_module!` takes the entries of its Rust module. `load_modules` turns modules into the executors that the engine calls.

Resolvers are ordinary values. What they share, such as a database, comes from the `Services` of their module by type.

## Errors

`Throwable` holds an error with a class name, because the messages and classifications of upstream depend on it. A failed resolver fails its field, not the request. Errors at startup are `GraphQLBuildError`s and stop `build()`.

## Schemas and scopes

A schema is the SDL of all modules plus Viaduct's own definitions (`Node`, `Query`, directives, scalars). `@scope` on a type or field says which clients see it. `SchemaConfiguration::with_scopes` declares the client schemas, and a request names one with its `SchemaId`. Resolvers always work on the full schema.
