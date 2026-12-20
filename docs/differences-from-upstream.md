# Differences from Airbnb Viaduct

The engine follows upstream at the commit in `NOTICE`: what a query returns, how errors look, batching, selective resolvers and incremental delivery are the same, and upstream's tests for them are ported. This lists what is different on purpose.

## Not ported

- Engine 2 and the flags that choose between engines
- the Java API, the Gradle plugins and the build logic
- the bytecode generators and the Kotlin compiler plugin; `cortenql_codegen` replaces them
- the binary schema format, the schema builder and the converters to graphql-java
- loading modules, schema files and `scopes.yaml` from class path resources
- dependency injection through an injector of the service
- the generators of random schemas and values, and the JVM benchmarks

## Setting up a service

| Upstream | Here |
| --- | --- |
| `BasicViaductFactory`, `ViaductBuilder` find everything on the class path | `StandardViaduct::builder()` gets the schema and the modules as values |
| a flag manager | `MatSettings` and plain builder methods |
| `build()` | `build().await` |
| `registerSchema` (deprecated) | not there |

## Writing resolvers

| Upstream | Here |
| --- | --- |
| `@Resolver` on a class that extends a generated base class | `#[resolver]` on an `impl` of a trait for a generated field marker |
| the injector creates resolvers | resolvers are values; `#[resolver(database)]` fills fields from the module's `Services` |
| `ctx.arguments.name` | `ctx.arguments().name()?` |
| `getName()` and `getNameOrThrow()` | `name()` and `name_or_throw()`, both returning `Result` |
| `FieldValue.ofValue` / `ofError` | `Ok` / `Err` |
| interfaces and unions | enums |
| `@GraphQLOperation` and `@GraphQLFragment` objects | strings, and `with_named_fragments` on the module |
| the resolver name in errors is the class name | the Rust type name |
| values of generated enums `NEW_HOPE` | `NewHope` |

Builders of generated types collect the first error and report it from `build()`.

## Behaviour

- Syntax errors have other texts, because the parser is another one.
- An operation name `""` counts as no name when introspection is checked.
- Cancelling a request means dropping its future. Nothing runs afterwards, so there is no cleanup phase.
- A deferred that is created for a request that was already cancelled is cancelled at once. Upstream leaves it pending, which is harmless with a garbage collector; here it would keep the request in memory.
- A reference to a node or a root field that is read after its request ended fails as cancelled. Upstream still gives the data.
- SDL output keeps the `schema` definition and scalar extensions.
- Float literals in a schema keep the text they were written with.

## Instrumentation

One `Instrumentation` with per-request state from `for_request` replaces the chain of graphql-java instrumentations. The hooks for transforming the schema, the document or the execution context are not there.
