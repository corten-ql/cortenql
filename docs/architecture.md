# Architecture

## Crates

Framework packages live directly under `crates/`. A directory `x` holds the package `cortenql_x`, except for two. The facade in `crates/cortenql` has the package and the library `cortenql`. The command line tool in `crates/cli` has the package `cortenql-cli` and the program `cortenql`.

| Directory | Owns | Direct dependencies within the framework |
| --- | --- | --- |
| `cortenql` | what consumers import: the prelude, modules and their composition | codegen, engine, errors, graphql, macros, module, service |
| `service` | startup, the schema registry, scopes, the request API | engine, errors, graphql |
| `module` | `api`: resolver traits, contexts, support for generated types. `runtime`: registration, services, adapters from resolvers to the engine | engine, errors, graphql, macros |
| `engine` | planning, execution, batching, wiring | errors, graphql |
| `graphql` | SDL, the schema model, coercion, validation, scopes | errors |
| `errors` | the shared errors | none |
| `macros` | `schema!` and `#[resolver]`, which run in the compiler | codegen |
| `codegen` | the generator of Rust types, for the macros and for build scripts | errors, graphql |
| `cli` | the command `cortenql`, and the templates of what it creates | none |

### Not part of the framework

The conformance tests live under `conformance/`. They are members of the same workspace and are not published. `conformance/suite/README.md` and `conformance/parity/README.md` explain them.

| Directory | Package | Owns | Direct dependencies in this repository |
| --- | --- | --- | --- |
| `conformance/model` | `cortenql_conformance_model` | test cases as data, their generators, the oracles | none |
| `conformance/suite` | `cortenql_conformance` | runs the cases through the engine and compares | conformance_model, engine, errors, graphql |
| `conformance/parity` | `cortenql_parity` | an app that also runs on Viaduct, to compare the answers | cortenql, conformance_model |

### What the tables say

These are the normal dependencies; tests may use more. `python3 .github/scripts/check_boundaries.py` compares both tables with `cargo metadata`, and CI runs it.

What follows from them:

- The engine knows nothing about services, modules or examples. It sees resolvers as executors behind traits in `cortenql_engine::api`.
- The service does not depend on the crate that modules are written with.
- In `module`, `runtime` uses `api` and not the other way around. No tool checks this one.
- Code generation runs on the build host only: `codegen` is reached through the proc-macro crate or a build script, never at run time. `cortenql` depends on it only to give build scripts `cortenql::build`, so that a service needs no other framework crate.
- No framework package depends on an example.
- The oracles of `conformance/model` cannot share a mistake with the engine, since they share no code with it.

## Composing a service

Each module of an app is a package in its folder `modules`, with SDL in a folder `schema` and `cortenql::module!()` in its `lib.rs`. `crates/cortenql/src/compose.rs` documents it.

**Types.** `module!` calls `schema!` without files, which reads the `schema` folders of all packages in `modules` and of the app itself. So every module has its own copy of the Rust types of the whole schema, and types of different modules can refer to each other without a dependency between their crates. The copies never meet: modules only exchange values through the engine, which knows types by their names. A field with `@backingData` exists only in the module that declares it. The price is that a change of any schema file rebuilds all modules of the app. `schema!` with a list of files has only the types of those.

**The service.** `module()` returns a `Module`: the SDL of the module's own files, and where its resolvers are registered. The host calls `compose` with the modules it wants, and `build()` makes their resolvers with the services that they need. The schema of the service is the SDL of the modules in order, and a module that is left out is gone with its fields. The service then only starts if the others do not need its types.

**A file with the types.** This is off by default. If the `build.rs` of a module calls `cortenql::build`, it writes the same code to `schema.rs` in `OUT_DIR`, and `module!` includes that file. It knows of it by the variable `CORTENQL_SCHEMA`, which the build script sets.

**New files.** Cargo rebuilds a crate when a file that it included changes or disappears, but it does not see a new file in a folder. In debug builds `compose` compares the folder with the files that were compiled in, and fails if one is missing. A module with `cortenql::build` does not need this, because its build script tells Cargo to watch the folders.

`crates/cortenql/tests/module.rs` tests `module!`, and `compose.rs` next to it tests `compose` with modules made by hand. `.github/scripts/check_consumer.sh` builds a service that `cortenql new` creates outside of this repository, so that it only works if a project really needs nothing but `cortenql`.

## What happens to a request

1. **Service.** `CortenQL::execute` picks the schema for the `SchemaId` of the request. Each schema of a scope has its own engine, and all of them share the full schema for resolvers.
2. **Document.** The engine parses and validates the operation against the client's schema. Valid documents are cached by their text, up to an estimated number of bytes.
3. **Plan.** `runtime::query_plan` turns the operation into a plan: the fields to resolve, and for each resolver the *required selections* it declared, as child plans. Plans are cached in the same way.
4. **Execution.** `runtime::execution` walks the plan. Before the first selective resolver is called, `needed_fields` goes through the plan and all plans that it leads to, to tell the resolver everything that is needed of its object. Each object has a result store (`object_data`) where a field is resolved once, however many resolvers and selections need it. Fields of one level start together; a field waits only for what its resolver requires.
5. **Resolvers.** `runtime::resolvers` calls the executors of modules. All of this runs in one Tokio task per request. Calls to the same resolver are collected until every part of the request waits, and then become one batch (`dataloader`). Node references are resolved by the node resolver of their type, again in batches. A list is answered in one step if nothing in it needs a result of its own: its nodes are loaded with one call, each batching resolver is called once for all objects, the same is done for the objects below them, and the JSON is made from all of that (`together`). If something is not as it should be, such as an object that fails, the list goes through the other steps one object at a time, with what was already loaded.
6. **Completion.** Values are checked against the schema, errors get their path and location, and nulls move up to the nearest nullable field.
7. **Result.** Without `@defer` there is one result. With it, `runtime::incremental` delivers an initial result and then updates as deferred groups finish.

A subscription goes through this once to start: its resolver returns a stream of events, and there is no result yet. For each event, `wiring::subscription` then executes the operation again from step 4, as a request of its own with the event as the value of the subscription field. So each event has new data loaders, and the access checks run again.

## Inside the engine

| Module | Concern |
| --- | --- |
| `api` | the traits and values that the service and the `runtime` of the module crate use |
| `runtime::query_plan` | building and caching plans |
| `runtime::select` | selection sets as resolvers see them |
| `runtime::execution` | walking the plan, completing values, collecting errors |
| `runtime::resolvers` | calling field and node resolvers, access checks |
| `runtime::object_data` | results of one object, resolved lazily and once |
| `runtime::incremental` | `@defer`: groups, the order of updates, validation |
| `runtime::instrumentation` | hooks around requests, operations and resolvers |
| `runtime::module_loading` | checks at startup: missing resolvers, invalid required selections, variables |
| `wiring` | creates an engine from a schema and modules; the built-in `node` and `nodes` fields |
| `dataloader` | runs the tasks of a request, and loads in batches when all of them wait |

## Resolvers of a module

A `Resolvers` is a list of resolvers with what the engine has to know about each: the field or node type, whether it batches, whether it is selective, and its required selections. `#[resolver]` is the only way to add one. It adds an entry to a list that the linker collects (`inventory`), and `module!` and `resolvers!` take the entries of their Rust module. `load_modules` turns modules into the executors that the engine calls.

Resolvers are ordinary values. What they share, such as a database, is found by its type: first in the `Services` that the app gives to all modules with `provide`, then in what the module makes with `#[provide]`. `build()` of the service makes the resolvers, when everything is given.

All three macros use the caller's Cargo package name, version and Rust module path. The collector selects the exact module and its descendants, so `app::films_extra` is outside `app::films`. Two versions of the same module can coexist. Two sources with identical package name, version and module path still share the same key. Only selected modules contribute resolvers.

## Errors

`Error` holds any Rust error, and next to it whose failure it is and what caused it. A failed resolver fails its field, not the request. Errors at startup are `GraphQLBuildError`s and stop `build()`.

## Schemas and scopes

A schema is the SDL of all modules plus CortenQL's own definitions (`Node`, `Query`, directives, scalars). `@scope` on a type, or on an extension of one with some of its fields, says which clients see it. It cannot be on a single field. `with_scopes` on the builder or the `SchemaConfiguration` declares the client schemas, and a request names one with its `SchemaId`. Resolvers always work on the full schema.
