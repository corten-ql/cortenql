# Differences from Airbnb Viaduct

The engine follows upstream at the commit in `NOTICE`: what a query returns, how errors look, batching and incremental delivery are the same, and upstream's tests for them are ported. This lists what is different on purpose.

## Not ported

- Engine 2 and the flags that choose between engines
- the hook that replaces resolvers at startup, for example to run them on another server
- the Java API, the Gradle plugins and the build logic
- the bytecode generators and the Kotlin compiler plugin; `cortenql_codegen` replaces them
- the binary schema format, the schema builder and the converters to graphql-java
- loading modules, schema files and `scopes.yaml` from class path resources
- shadow field execution, which runs a resolver twice to compare the results
- dependency injection through an injector of the service
- what only Airbnb's own installation uses, such as the "Airbnb mode" of the builder with `@bypassPolicyCheck`, which turns off access checks from a query
- the generators of random schemas and values, and the JVM benchmarks

## Setting up a service

| Upstream | Here |
| --- | --- |
| `BasicViaductFactory`, `ViaductBuilder` find everything on the class path | `CortenQL::builder()` gets the schema and the modules as values |
| a flag manager | plain builder methods |
| `build()` | `build().await` |
| `registerSchema` (deprecated) | not there |

## Writing resolvers

| Upstream | Here |
| --- | --- |
| `@Resolver` on a class that extends a generated base class | `#[resolver]` on an async function, whose context names a generated field marker |
| the injector creates resolvers | what a resolver needs is a parameter, `database: &Database`, found by its type in what the app gives or the module makes |
| `ctx.arguments.name` | `ctx.arguments().name()?` |
| `getName()` and `getNameOrThrow()` | `name()` and `try_name()`, both returning `Result` |
| `FieldValue.ofValue` / `ofError` | `Ok` / `Err` |
| interfaces and unions | enums |
| `@GraphQLOperation` and `@GraphQLFragment` objects | strings, and `#[fragment]` on a constant for fragments that a module shares |
| the resolver name in errors, logs and metrics is the class name | the path of the function, such as `books::price` |
| values of generated enums `NEW_HOPE` | `NewHope` |

Subscriptions are not in upstream. Here a field of the subscription type has `@resolver`, and its function gets a `SubscriptionContext` and returns a stream. There is no batching and no selective resolver for them, they cannot require fields, and `ctx.query` only works before the resolver returns its stream.

Builders of generated types collect the first error and report it from `build()`.

## Behaviour

- Cursors start with `__cortenql:idx:` in place of `__viaduct:idx:` before they are encoded, and the rest of the format is the same. Cursors of this project and of upstream are not interchangeable: each refuses the other's.
- The error codes are `CORTENQL_INTERNAL_ENGINE_EXCEPTION`, `CORTENQL_FIELD_FETCHING_EXCEPTION` and `CORTENQL_RESOLVER_OUTPUT_MISSING_FIELD`. Upstream's start with `VIADUCT_`, so a client that matches on them has to know which service it talks to.
- Upstream's directive `@tenantLocal` is `@inaccessible`, the name that Apollo Federation has for a field that clients cannot see. It does the same as upstream's.
- `@parent` can lead to an object from a selective resolver, which is told every field that is needed of it, and `@inaccessible` can hide a field of any type. Upstream refuses both.
- Upstream's `TenantUsageException` and `TenantResolverException` are `UsageError` and `ResolverError`, because a tenant is called a module here. Only code and logs see these names.
- An error does not tell the client the class of the failure. Upstream begins each message with it, as in `java.lang.IllegalStateException: no broker`, and repeats it in the extension `fullyQualifiedErrorClass`.
- If a resolver fails with an error that was not written for clients, such as one of a database driver, or panics, the client gets `The field could not be loaded.`, and the log has the rest. Upstream shows the text of every exception.
- If the engine itself makes a mistake, the client gets `Internal error`, and the log has the rest. Upstream shows the text of its `IllegalStateException`.
- Syntax errors have other texts, because the parser is another one.
- `Date`, `DateTime` and `Time` are read as RFC 3339 says, and upstream follows Java. A day that the month does not have, such as 31 February, is an error, where a `Date` upstream becomes the last day of the month. Times need seconds, and offsets need minutes and have no seconds. A space in place of the `T`, the leap second `60` and more than nine decimals of a second are accepted. Years have four digits. The messages are other ones.
- A `String` or an `ID` that gets another value, such as a list, has it as JSON: `["a",1]` and `10000000.0`. Upstream gives what Java prints: `[a, 1]` and `1.0E7`.
- Messages about a wrong value show it as in the query and say what it is: `Expected an integer, but it was a string`. Upstream has names of classes there, such as `StringValue{value='a'}` and `LinkedHashMap`.
- An operation name `""` counts as no name when introspection is checked.
- A query that takes too much work to validate is refused. graphql-java can limit the size of queries, but upstream turns that off.
- An operation can select at most 2,000 fields, 50 of them nested in each other, and at most 500 about the schema, with fragments written out. The lists of `__Type`, such as `fields`, cannot be selected below themselves, and at most two of `types` and these lists can be within each other. graphql-java has such rules as well, except for the last one, but upstream turns them off.
- A request can take at most 30 seconds, and each event of a subscription too. Upstream has no limit, so resolvers that wait for each other wait forever.
- The arguments of an operation can take at most 32 MiB together, where a variable counts wherever it is used. Upstream needs no limit, since on the JVM all uses share one value.
- A client without access to a field only gets the error of the access check, also if the field failed or is an object that is not there. Upstream shows why the field failed, or null without an error. The same holds for a resolver that requires the field.
- A null in a `@oneOf` input is also an error if the input is written as a single value for a list, or for a list of lists. graphql-java lets it past.
- A document with a literal null in a `@oneOf` input, also in the default value of a variable, is refused as a whole, as the specification says. Upstream only fails the field with it, after the mutations before that field have run.
- The response to a request that was refused, because of its syntax, validation or variables, has no `data`, as the specification says. Upstream has `data: null`.
- The variables of a request have to fit the schema of the client, as the rest of the document does. The ported code checked them against the full schema.
- A variable has to be of the type that it is declared with, as the specification says: `"true"` is not a `Boolean`, `"5"` is not an `Int` and `5` is not a `String`. Upstream converts these with the `LegacyCoercingInputInterceptor` of graphql-java, which is there for clients from before graphql-java was strict. An `ID` can still be a number, and a `Long` or a `BigDecimal` can still be text, which JavaScript needs for large ones.
- A `BigInteger` with an exponent above 500, such as `1e10000`, is an error, because writing it out takes much more memory than the request. Upstream accepts it.
- No mutation runs after one that makes the data null, such as a failed field that is `Int!`, as the specification says. The same holds within the objects that group mutations, and for `ctx.mutation`. Upstream runs the others and then answers null.
- After each mutation field, nodes and required fields of the query type are loaded again, and `ctx.query` in the resolver of a mutation reads nodes again each time. Upstream loads them once for the whole request, so the second mutation of a request answers with the data from before it.
- A variable of required selections that comes from an argument has no value if the client leaves the argument out, so the default value of the required field applies. Upstream passes null.
- A variable that takes its value from a field and can be null does not fit an argument like `Int! = 5`, and a single value that can be null does not fit `[Int]!`. Upstream accepts both, and a request fails if the value is null.
- The declared type of a computed variable has to exist and to fit where the variable is used. Upstream only checks its form.
- The operations of `ctx.query` and `ctx.mutation` are validated against the full schema before they run. Upstream only looks up their fields, so it accepts a field with two different arguments, a variable that is not declared, and a mutation in `ctx.query`.
- A variable of `ctx.query` and `ctx.mutation` needs a value, unless its declared type is nullable or it has a default value. Upstream leaves out the argument, so a misspelled name can turn the list of one user into the list of all.
- `ctx.query` and `ctx.mutation` give an empty object if `@skip` or `@include` leaves out all of their fields, as the specification says. Upstream fails.
- If a field fails because of a field with the same path, as a required field or in `ctx.query`, the error has the reason. Upstream has an internal error in its place.
- Operations that resolvers start can be at most 100 within each other. Upstream has no limit.
- A resolver can return an object that the engine gave it, such as one from `ctx.query`. Its fields are found by name and arguments, and one that was not selected is an error. Upstream finds them by alias, and gives null for the others.
- A wrong ID in `nodes(ids:)` is null with an error at its place, and the other nodes stay. Upstream fails the field, which makes the whole answer null.
- If a node resolver sets another ID than the requested one, that node is an error. Upstream answers with the requested ID and the data of the other object.
- The ID of a node of another type is refused for an argument or a field with `@idOf`. Upstream passes it to the resolver, whose `internalID` is then that of the other object.
- A scope that can see a field but not its required argument, or an input type but not its required field, is an error when the service starts. Upstream starts, and each request of such a client fails.
- An object or an enum value that the schema of the client does not have is an error in the response. Upstream answers with it, since it only checks the query against that schema.
- `node(id:)` in the query of a client only knows the types of the schema of the client. Upstream calls the resolver of a hidden type.
- A fragment on an interface or a union only applies to the types that have it in the schema of the client. Upstream decides that with the full schema, so a client gets hidden fields if a type implements the interface in another scope.
- `__schema` and `__type` answer from the schema of the client at any depth. The ported code used the full schema below a field that returns `Query`.
- `defaultValue` in introspection has no input fields and enum values that the schema of the client does not have. Upstream shows the default as it is in the full schema.
- Cancelling a request means dropping its future. Nothing runs afterwards, so there is no cleanup phase.
- A result that is still pending is a future, which makes progress while something waits for it. Upstream has a `Deferred` with callbacks. Work that has to go on by itself is a task of the `RequestScope`.
- Every 16 levels of nested objects, fetching and completing go on in a task of their own, so that deep queries do not overflow the stack. On the JVM such a request fails with a `StackOverflowError`; here it would end the process.
- Only the `id` can be read from a reference to a node, and nothing from a reference to a root field. Other fields fail at once. In upstream they wait until the engine has loaded the object, which only happens after the resolver returned the reference.
- A variable can be used for a typed argument and inside of a `JSON` literal in the same request, as in `track(id: $id, properties: {id: $id})`. In upstream's code the two types are combined, which fails, because `ID!` is not `JSON`.
- A field can be selected through several interfaces that give it different interfaces or unions as its type. Upstream only combines a type with an object type that belongs to it, and throws an exception for any other pair.
- A variable that is null counts as false in `@skip` and `@include`, as the specification says. Upstream gives no response at all for such a request, only an exception to the caller (finding 001).
- A field whose argument is non-null but gets a null from a variable fails on its own, and the other fields are answered, as the specification says. Upstream gives no response at all for such a request, only an exception to the caller (finding 002).
- If everything below an object is skipped, in a subquery of a resolver or below a reference to a root field, the object is still resolved, with `__typename` selected on it. In upstream the subquery never ends, and the reference is an error (findings 022 and 021).
- If an argument has a default in an interface and another one, or none, in the object type, a resolver can require the field through the interface. It gets the value for the default of the object type, which is the one that the engine uses. In upstream it waits forever for the other one (finding 032).
- An item of a list that does not fit its type, such as an object of an impossible type, is null with an error, and the other items stay, as the specification says. In upstream the whole list is null (finding 006).
- If one field of an object from a selective resolver fails, only that field is null, as with other resolvers. In upstream the whole object is null if the field has an object, an interface or a union as its type (finding 016).
- A selective resolver is called once for a place in the request and is told everything that is needed of its object, also by other resolvers and by access checks. In upstream it only sees what is selected on its field. If the flag for materialization is on, it runs again for what is missing, and otherwise that is missing for the others.
- A selective node resolver is called again if the same node is needed in another place of the request with other fields. In upstream it is not called again if an earlier call was asked for at least these fields.
- An access check that requires a field that a resolver left out of its object gets an error, so access is denied. So it does for a null where the type does not allow one. In upstream it reads null, and can allow access because of that.
- A resolver that reads a field gets an error in the same cases, both in what it requires and in what it queries. In upstream it reads null (finding 038).
- A field that requires other fields of its object is answered directly below a field with the same name, as in `parent { parent { name } }`, also if the data is from a selective resolver. In upstream the inner field is null with an internal error (finding 018).
- The rules for schemas, such as that a field with arguments has `@resolver`, are also checked when a service starts, for the schema of all modules. The ported code checks them only when code is generated. So the engine never reads a field with arguments from the object of another resolver, except if the service allows missing resolvers (finding 033).
- A schema is refused if the default value of an input field leads back to itself, as in `input I { a: I = {} }`. The specification forbids it since September 2025. Here it would overflow the stack in a request, which ends the process.
- `@resolver(isSelective: true)` is refused on a field whose type is a scalar or an enum, because it has no effect there. The ported rules accept it.
- A default value for an argument or an input field with `@idOf` has to be the ID of such a node, or the service does not start. The ported code failed in each request that used the default.
- SDL output keeps the `schema` definition and scalar extensions.
- Float literals in a schema keep the text they were written with.

## Instrumentation

One trait, `Instrumentation`, replaces the instrumentations of graphql-java and those of resolvers. It has three hooks: around the request, around its operation and around each call of a resolver. State for a request comes from `for_request`. An instrumentation cannot watch or change what is inside these steps, such as parsing, validation, a field without a resolver, a list or an access check.

The engine writes fields that it only reads from memory straight into the response, without a result or parameters for each of them. The items of a list from a resolver only get theirs if somebody needs them, such as a resolver that requires the list. Upstream always creates these. The response is the same.

It also completes the response after fetching, unless something fails or the operation has a `@defer`. Upstream always completes while it fetches.

The histogram `cortenql.field` has the calls of the resolvers of fields, without the access checks and the fields that they wait for. Upstream times the fetch of every field.
