# Changelog

## Unreleased

### Added
- `#[access_check]` on an async function guards a field, and the app finds it by itself, as it finds a `#[resolver]`. Its first parameter, such as `FieldCheckContext<mutation::CreatePost>`, says for which field it is and has the arguments, and the others are services. `Ok(())` allows access, and an error denies it. A module can only guard the fields in its own schema files.
- `#[access_check]` with a `TypeCheckContext<Diary>` guards every object of a type. With `object = "owner"`, a check requires fields of the object and reads them with `ctx.object_value()`. If one of them failed, reading it fails, and access is denied. Before, both took an own implementation of `CheckerExecutorFactory`.
- An `#[access_check]` that is outside the Rust module of `module!()` is an error. Otherwise its field would be open without a word.
- `into_specification` of a result gives the response like `to_specification`, but moves the data into it and does not copy it. A server that `cortenql new` creates uses it.
- A server that `cortenql new` creates runs at most 32 operations at the same time, and the others wait for their turn. `OPERATIONS_AT_ONCE` in `src/server.rs` changes the number. In a measurement with 500 connections and fast database queries, it answered about 10% more requests per second with the limit.

### Changed
- The names of errors are those of Rust and no longer those of Java. **Breaking**, and the compiler finds each place: replace the names of the table. The names in what clients read stay as they are.

  | Before | Now |
  | --- | --- |
  | `Throwable` | `Error` |
  | `ErroneousFieldException` | `ErroneousFieldError` |
  | `IllegalArgumentException` | `InvalidArgumentError` |
  | `UsageException`, `ResolverException`, `FrameworkException` | `UsageError`, `ResolverError`, `FrameworkError` |
  | `UnsetFieldException`, `PanicException`, `CancellationException`, `MessageException` | the same with `Error` at the end |
  | `IllegalStateException::new(text)` | `Error::message(text)` |
  | `error.class_name()` | `error.type_name()` |
  | `ResolverErrorBuilder::exception_to_graph_ql_error` | `to_graphql_errors` |
  | `FieldErrorsException` | `FieldErrors` |
  | `SchemaNotFoundException`, `MissingResolversException`, `ModuleException` and all others of the engine and the service | the same with `Error` at the end |
  | the module `cortenql_engine::api::exceptions` | `errors` |
  | the modules `cortenql_errors::throwable`, `exceptions`, `unset_field_exception` | `error`, `types`, `unset_field` |

- `Date`, `DateTime` and `Time` are read as the standard RFC 3339 says. **Breaking** for clients that send other forms: times need seconds (`10:30:00Z`, not `10:30Z`), an offset needs minutes (`+01:00`, not `+01`), and years have four digits. A day that the month does not have, such as 31 February, is an error. Before, a `Date` became the last day of the month. A space in place of the `T` and the leap second `60` are accepted. The error messages are other ones.
- A list, an object or a large decimal that is given to a `String` or an `ID` becomes JSON, such as `["a",1]` and `10000000.0`. Before, it was what Java prints: `[a, 1]` and `1.0E7`. Messages about a wrong value show it as in the query and say what it is: `Expected an integer, but it was a string`.
- `operation_id` and `execution_id` of `ExecutionInput` and of its builder are gone. **Breaking** if a program calls them, and the compiler finds each place.
- `component_name` and `is_suboperation` of the `Metadata` that an `ErrorReporter` gets are gone. **Breaking** if a reporter reads them, and the compiler finds each place.
- `fetch_or_null` and `get_or_null` of the engine's objects are gone. **Breaking** only for a program that calls them or implements `EngineObjectData` itself, and the compiler finds each place.
- More names follow the habits of Rust. **Breaking**, and the compiler finds each place: `cortenql.reactive_execute(..)` is `execute_stream(..)`, `get_applied_scopes` is `applied_scopes`, and `with_meter_registry` of the builder is `with_metrics_recorder`. The types `GlobalID`, `GlobalIDCodec` and `GlobalIDCodecDefault` are `GlobalId`, `GlobalIdCodec` and `DefaultGlobalIdCodec`. Messages that name a `GlobalID` stay as they are.
- The strict getters of generated types begin with `try_` and no longer end in `_or_throw`, because nothing is thrown in Rust: `film.title_or_throw()` is `film.try_title()`, and `get_or_throw`, `get_alias_or_throw` and `read_or_throw` are `try_get`, `try_get_alias` and `try_read`. They return what they did. **Breaking**, and the compiler finds each place.
- A function with `#[resolver]` is the only way to write a resolver. The traits `FieldResolver`, `BatchFieldResolver`, `NodeResolver`, `BatchNodeResolver` and `SubscriptionResolver` are gone, and so are the methods `with_field`, `with_batch_field`, `with_node`, `with_batch_node` and `with_subscription` of `Resolvers`. **Breaking** if a module implements one of the traits itself: write a function with `#[resolver]` for each field or type. Functions with `#[resolver]` stay as they are.
- An argument of a connection field that is called like a function of `ConnectionArguments`, such as `validate` or `paging`, gets a getter with an underscore, `validate_()`. Before, the getter took the place of the function: `ctx.arguments().validate()?` read the argument and did not check the page. **Breaking** if a module reads such an argument: add the underscore.
- `to_offset_limit` and `to_offset_limit_with_total` fail if the default page size is not positive, as `from_list` does. Before, they gave a limit of zero or less.
- `isSelective: true` and `isBatching: true` on the resolver of a mutation or of a subscription are refused by the rules for schemas. So the error is listed together with all other mistakes of a schema, and a service checks it when it starts. Before, code generation refused them after all other rules, and named only the first.
- `generate` and `generate_from_sdl` of `cortenql_codegen` check the rules for schemas first, as its other functions do.
- `ObjectBase`, `InputBase` and `ObjectBuilder` of `cortenql_module` have public fields in place of functions that only gave them back: `context`, `object` and `data`. **Breaking** only for a program that calls these functions itself, which generated code did for it: `base.engine_object()` is `&base.object`.
- The engine keeps the valid documents of clients itself, as it did by default. `with_document_provider_factory` of the builder and the `document_provider` modules of the engine and the service are gone. **Breaking** if a service gave its own provider: leave the call out, and set the size with `with_query_cache_bytes`.
- `with_checker_executor_factory_creator` of the builder is gone. **Breaking** if a service calls it: give the factory to `with_checker_executor_factory`. Both of its functions get the full schema.
- Engines have one way to build query plans. `CachedQueryPlanFactory` is now `QueryPlanCache`, and the traits `QueryPlanFactory` and `FieldTypeChildPlans` and the type `DefaultQueryPlanFactory` are gone. The modules `query_plan::cached` and `query_plan::factory` of `cortenql_engine::runtime` are now `cache` and `builder`. **Breaking** only for a program that uses these modules itself, for example for `MeterRegistry`: change the path.
- Engines have one way to turn the failure of a field into errors, `FieldErrorHandler`, which was `CortenQLDataFetcherExceptionHandler`. The trait `DataFetcherExceptionHandler` and the module `resolvers::exception_handler` of `cortenql_engine::runtime` are gone. **Breaking** only for a program that creates engines without the service: set `resolver_error_reporter` and `resolver_error_builder` of `EngineConfiguration` in place of `data_fetcher_exception_handler`.
- `INTERNAL_FULL_SCHEMA` and `SchemaId::Internal` are gone. No request could use them, and `SchemaId::Full` is for requests of the service itself, against the full schema.
- The parts of a `CortenQLSchema` have public fields in place of functions that only gave them back, and so has `ValidationContext`. **Breaking** only for a program that reads a schema with `cortenql_graphql` itself, and the compiler finds each place: `field.ty()` is `field.data.ty`, `field.containing_def()` is `field.extension.def`, and `GraphQLSchema::make_view` is `GraphQLSchema::assemble`.
- A request names its schema itself: `cortenql.execute(ExecutionInput::new(query, SchemaId::Base))` in place of `cortenql.execute(ExecutionInput::new(query), &SchemaId::Base)`, and the same for `execute_stream`. With `ExecutionInput::builder()`, call `schema_id(..)`; without it, `build` fails. **Breaking**, and the compiler finds each place, except for a builder without `schema_id`.
- The values of an `ExecutionInput` are read as properties, without functions in between: `input.operation_name` in place of `input.operation_name()`, and the same for `schema_id`, `operation_text`, `variables`, `request_context` and `partial_response`. **Breaking** if an `Instrumentation` of the service reads them: remove the `()`, and add `.as_deref()` to `operation_name` where an `Option<&str>` is expected. The compiler finds each place.
- The field that a resolver is for is a `CoordinateRef` with the properties `type_name` and `field_name`, no longer a pair. **Breaking** for an own `Instrumentation` that reads `coordinate` of a `ResolverCall`: `coordinate.field_name` in place of `coordinate.1`, and `coordinate.to_string()` gives `Film.title`.
- A service has one engine, and the engine finds the schema that the client sees by the `SchemaId` of the request. Before, there was one engine object for each schema. What clients can use stays as it is. `with_query_cache_bytes` now limits the parsed documents of all schemas together, and not of each one. **Breaking** only for a program that uses the engine itself: `EngineRegistry` and `EngineFactory` are gone, `StandardEngine::new` creates the engine from the schemas, `cortenql.engine_registry()` is `cortenql.engine()` and `cortenql.schemas()`, `CortenQL::new` takes the engine, and `Engine::schema` is now `Engine::schemas`.
- `AccessChecks` is gone, because `#[access_check]` does the same next to the field. **Breaking**: write a function for each field in the module that has it. `AccessChecks::new().field(author::Email, signed_in)` becomes

  ```rust
  #[access_check]
  async fn email(ctx: FieldCheckContext<author::Email>) -> Result<()> {
      signed_in(&ctx)
  }
  ```

  A check for a field of an interface becomes one for each type that implements it. A rule for fields of all modules needs an own `CheckerExecutorFactory`.
- A service does not start if an access check of a mutation or a subscription requires fields of its object, because reading them would run other mutations and subscriptions. **Breaking** for an own `CheckerExecutor` that did this for a subscription.
- `with_lenient_resolver_validation` of the builder is `with_missing_resolvers_allowed`, because that is what it does: with `true`, a service starts although a field or type with `@resolver` has no resolver. **Breaking** if a service calls it, and the compiler finds each place.
- Texts, whole numbers and Booleans that already have the type of their field are not converted and copied again on their way into the response.
- A list is answered in one step, with everything below it, if all selected fields are read from the objects or have a batching resolver: the engine loads all nodes with one call, calls each resolver once for the whole list, and writes the response from what they give. In a measurement with a feed of 30 posts and their authors, the engine took 0.37 ms in place of 0.95 ms. Lists with access checks, resolvers without batching, `@defer`, an interface or a union as their type, or with an `Instrumentation`, take the usual way.
- Fields that were called `ty` say which type they hold. **Breaking** if a program reads them, and the compiler finds each place: `FieldData::ty` is `field_type`, `ArgData::ty` is `argument_type`, and `VariableUsageInfo::ty` is `expected_type`.

### Fixed
- A response with `@defer` has all fields if a fragment is used for an object and again for an object inside it, and has a `@defer` in a `@defer`. Before, a field of the upper object could be missing, without an error, although the response said that it was complete.
- What clients with some scopes see does not depend on the names of the types any more. If types refer to each other in a circle and one of them is hidden, the service could fail with `U has no member types`, or show a type that has nothing left.
- An object that was read from JSON can be written as JSON again if its type has a field of the type `BackingData!`. Before, this failed with `Got null value for non-null type BackingData!`.
- An `Instrumentation` gets the whole path of a resolver that the access check of a type requires, also in a list of lists: `/products[2][3]/owner`. Before, it was `/products[3]/owner`.
- `put` on the `EngineObjectDataBuilder` of the engine replaces what `put_selection` set for the same name. Before, the value still counted as that of the other field.
- Parsing an `OffsetTime` in Rust refuses text after the `Z`. Before, `10:30:00Z01` was read as `10:30:00+01:00`.

## 0.3.0 - 2026-12-28

Many fixes for small requests that could stop a server or never end, errors that show clients only what was written for them, and more mistakes found when a service starts. If you use 0.2.0, update: the changes under Security are not in it. The API has a few breaking changes, which are under Changed. Most modules compile as they are.

**What you may have to change:**

| In 0.2.0 | In 0.3.0 |
| --- | --- |
| `Throwable::new(MyError)`, if clients read its message | `Throwable::for_clients(MyError)` |
| `impl CortenQLException for MyError` | delete it, and keep `impl std::error::Error` |
| `Throwable::from_error(error)` | `?`, or `Throwable::new(error)` |
| `throwable_cause()`, `is_passthrough()` | `cause()`, `is_attributed()` |
| `(*error).to_string()` of a `Throwable` | `error.to_string()` |
| `with_data_fetcher_exception_handler` | `with_resolver_error_builder` and `with_resolver_error_reporter` |

- **Check your own error types first.** The compiler does not find this one: a client now reads `The field could not be loaded.` in place of their message, unless you use `for_clients`.
- **Clients** no longer get the class of a failure, neither at the start of a message nor as `fullyQualifiedErrorClass`.
- **Requests** can take 30 seconds, select 2,000 fields and nest 50 of them. The builder can change all three. A Tokio runtime from `Builder` needs `enable_time()` or `enable_all()`.
- **At the start**, a service finds more mistakes in its schema and its resolvers, so one that started before can refuse to. The error says what to correct.

The rest of this section has every change in detail.

### Security
- Clients no longer read the text of an error that nobody wrote for them, such as one of a database driver with the name of a table, or the text of a panic. They get `The field could not be loaded.`, and the log has the error with its causes, the path of the field and the operation. For development, `with_error_details(true)` on the builder puts all of it into the response. **Breaking:** this includes your own error types. Use `Throwable::for_clients(error)` if clients may read the message of one. `Throwable::message(text)` and `FieldError` are for clients, as before, and an error builder still sees the original error.
- The keys of a JSON variable are only data. Before, if a field with a `JSON` argument was selected below an object from `ctx.root_field_ref`, a key was read as a part of the query: a client could write fields and fragments into it, and 1 KB took more than 9 GB and stopped the server. A key such as `content-type` made the field fail.
- A query that has a field with required selections or an access check under many names no longer slows down the lists in the same query. Before, the plans of the whole query were copied for each object of a list: 9,000 names on one object and a list of 4,000 took 12 seconds together, and 1.7 seconds apart.
- An input object in the arguments of `ctx.root_field_ref` gets the default values of the fields that were left out. Before, required selections and access checks of the root field did not see them, so with `onlyMine: Boolean = true` and `variables(m = argument("filter.onlyMine"))` the filter was lost without an error.
- A `@defer` on a long list no longer keeps a CPU core busy until the last item is there. Before, all parts of the response were looked at each time one was done: 4 KB with 100 fragments and 500 items took 22 seconds of work, and now 4.
- A deferred part of a response that fails with thousands of errors no longer blocks a thread. Before, each error was compared with all others: a query of 5 KB took 8 seconds longer than without `@defer`, and now 2.
- Thousands of fields inside hundreds of nested `@include` and `@skip` take little memory. Before, each field had its own copy of all the conditions around it: 45 KB took 616 MB, and the cache kept them.
- A request with thousands of mutations no longer stops the whole server. Before, 2,500 mutations in 26 KB overflowed the stack if their resolver waits for something, such as a database.
- Two requests that run at the same time do not share what a reference leads to. Before, if a resolver kept a `ctx.root_field_ref` for all requests, one user could get the data of another one.
- The error about a wrong cursor or global ID shows at most 200 characters of it. Before, each object of a list repeated the whole text, so variables of 117 KB could give a response of 391 MB.
- A resolver that returns `ctx.root_field_ref` gives null or the error if the root field returns a reference itself, and that one leads to nothing, to a failure or to an object that an access check denied. Before, the object counted as there, so the client saw it as an object without data.
- A request no longer waits forever if a batch resolver requires a field that is computed with `ctx.query`, and that query needs the same batch resolver for another object. The loads of a query within the request are now a batch of their own.
- A query about the schema can only have two long lists within each other, such as `types { fields { name } }`. Before, `types { interfaces { possibleTypes { fields { name } } } }` listed all node types once for each node type: 69 bytes took 8 seconds with 200 types, and with many aliases all memory. The query of GraphiQL still works.
- A service does not start with an access check for a type that groups mutations (`@namespaceType` below `Mutation`), and the error says to check the field that leads to it. Before, the check ran after the mutations: the client got the denial, but the change was made.
- Required selections can copy at most as many bytes of arguments as `with_max_argument_bytes` allows, by default 32 MiB. This is about a resolver that takes one variable from an argument and another one from the object, because each object of a list then has its own copy. Before, a variable of 15 KB for 1,000 objects took 7 GB.
- A field of a list that has a very large argument no longer takes seconds. Before, the whole argument was read several times for each object: 100 KB for 1,000 objects with six such fields took 45 seconds, and now half a second.
- The limit for the memory of arguments also counts the default value of an input field or an argument if the query gives it a variable that has no value. Before, such a query could take more memory than the limit allows.
- A query that asks for the same node in many places no longer blocks a thread if the resolver of the node has `isSelective: true`. Before, the fields of all places were compared with each other at every level: 8 KB took more than 30 seconds, and 21 KB with hundreds of required selections took 44. Now the node is loaded again if a place needs other fields (see Changed).
- The check of a subscription for `@defer` takes little memory for a deeply nested document. Before, 59 KB took 750 MB, also in a service without subscriptions, because each selection got a copy of the path to it.
- An operation can have at most 100 fragments with `@defer`, where a fragment counts wherever it is used. Before, a query of 90 KB with 480 of them inside each other took 28 seconds for five objects.
- The limit for the memory of arguments counts the default values of the type that takes the most, if a field is selected on an interface. A type can have other defaults than its interface, and more arguments. Before, only those of the interface counted, so a query could take more memory than `with_max_argument_bytes` allows.

### Fixed
- `ctx.selections()` of a selective resolver has a name of its own for each field. Before, if a client gave a field the name of another one that a resolver or an access check requires (`{ user { name: email label } }`, where `label` requires `name`), both had the same name, so `selected_object_to_json` left one of them out. Now the required one has a number, such as `name_2: name`.
- A request no longer waits forever if a batch resolver uses `ctx.query` to read a `ctx.root_field_ref` that another place of the request is resolving, and that needs another object of the same batch.
- A batch resolver for nodes can read another node of its own batch with `ctx.query`. Before, this failed only if the client asked for both nodes. If the two need each other, the request ends when its time is over.
- Two references to the same root field with other arguments get all that they require, also if an argument decides about a `@include` or `@skip` in it and the resolver of the node there has `isSelective: true`. Before, one of them could fail with "A required value could not be read".
- A request no longer waits forever if a batch field that a resolver reads with `ctx.query`, or that the root field behind a reference requires, needs the same field of another object of its batch.
- A root field that requires its data with `object = "..."` works behind a `ctx.root_field_ref` like one with `query = "..."`. Before, the request could wait forever, or fail with "A required value could not be read".
- A root field behind a `ctx.root_field_ref` gets everything that it requires with `query = "..."`, also if the client reads other fields of the same node and the resolver of the node has `isSelective: true`. Before, it failed with "A required value could not be read".
- A request no longer waits forever if a batch resolver needs a `ctx.root_field_ref`, and the root field behind it requires the same batch field of another object, as in `viewer { displayName }`.
- A request with two mutations no longer waits forever if the first one gives a `ctx.root_field_ref`, the type of the object has an access check, and the client only asks for `__typename` or nothing that has to be loaded. Before, the second mutation could take the object away while the check was still running.
- If two places of a query have the same reference to a root field, each of them gets the fields that it selects, also if the root field gives another reference. Before, a field could be null without an error if a resolver behind the reference has `isSelective: true`.
- A resolver can keep a reference and give it again for another request, or for the next mutation of the same one. So a subscription can send the same one for each event, such as one `ctx.node_ref` that is made before the events start. Before, a reference to a root field failed from the second event on, and a field of a node with an access check failed or had old data.
- An object from `ctx.query` or from required selections knows if an alias has the name of another field, as in `{ film { title: director } }`. `title()` and `object_to_json` fail for it. Before, both gave the director as the title. Use `get_alias(film::Director, "title")` or another alias.
- A field with an access check waits until the node is loaded for its place in the query. Before, it could be null if another place had the same reference and the resolver of the node has `isSelective: true`.
- A node that fails or is missing no longer makes a batch field null for all other objects of the list. The batch resolver is only called for the objects that exist.
- `cortenql new` also refuses a service whose module `greetings` is a member of a workspace above, as with `**/modules/*`. Cargo refused the whole workspace after that.
- `cortenql new` also refuses a service that a workspace above has as a member by its full path and excludes at the same time. Cargo counts it as a member, so it could not be built.
- `cortenql add module` ends if a schema folder has links to a folder above. Before, it could run forever.
- A field fails if the function that computes its variables gives a null, or another wrong value, for a type such as `computed("Int!")`. Before, the null was used if the argument that gets the variable can be null, so a limit or a filter was left out without an error.
- A resolver that leads to itself through a list fails with the same error as one that leads to itself through an object. Before, the request went on until the memory was full. A request can have 10,000 operations that are started within three others.
- A resolver can use a typed variable inside a JSON value of its required selections, as in `log(event: { kind: $kind })`. Before, the service did not start, because the type of the variable was compared with `JSON`.
- `object_to_json` fails for an object that was selected with aliases, and says what to do instead. Before, `{ name: email }` became JSON that gives the email as the name, and any other alias was left out.
- A selective resolver is told every required field if a field is selected through an interface whose argument has another default value than the type. Before, this only worked for required fields of the same object, and others failed with "A required value could not be read".
- A reference to a root field that several places share is resolved for each of them if the resolver of the field has `isSelective: true`. Before, the resolver was told only what the first place selects, so a field of another place was null without an error.
- If a resolver gives up on a `ctx.query` that was resolving a shared reference to a root field, another place resolves the field. Before, all places got a `CancellationException`.
- `selected_object_from_json` and `selected_object_to_json` stay fast if a client selects fields under thousands of names. Before, each name was looked for among all others, so 100 objects took more than 30 seconds for a query of 113 KB, and now about 2.
- A query that selects a field of an interface many times no longer takes the memory of all required selections for each time. With 200 types, 104 KB took 770 MB, and now 86 MB.
- `ctx.query` and `ctx.mutation` accept a text with one fragment that uses a `#[fragment]` of the module, as the required selections of a resolver do. Before, the fragment had to be called `Main`.
- A schema file that starts with a comment and whose lines end with a single `\r` is read. Before, it was skipped as if it had only comments.
- A selective resolver is told everything that is needed of an object that is up to 250 levels deep, which is as deep as a query can be. Before, it was told only 100 levels if something was required that the client did not select, and the fields below were missing. If required selections go deeper than 250 levels, the field fails with an error that says so.
- A selective resolver is told the right default value of an argument if the client gives it a variable without a value, and the type has another default than the interface that the field is selected on. Before, the selections had the default of the interface if something was required that the client did not select, while the field itself was resolved with that of the type.
- `ctx.query`, `ctx.mutation` and required selections that select the same field several times read it once. Before, each place read it again with everything below all of them: a query of a resolver with six levels, each with the same field twice, took 172 seconds.
- With `@experimental_disableErrorPropagation`, a value that cannot be written, such as a text for an `Int!` or an unknown value of an enum, is null at its place. Before, it still made the object around it null, or the whole answer.
- A selective resolver is told both sets of arguments if a field has some on an interface and others on a type that implements it, such as `picture(size: 10)` for an access check and `... on Human { picture(size: 20) }` of the client. Before, it was only told those on the interface.
- A copy of an object can use an alias for another field than the object did. Before, `selected_object_to_json` and a resolver that returned the copy gave the new value for the old field.
- `selected_object_from_json` remembers that a field was selected without its optional arguments. Before, its value was also used for the same field with any arguments.
- JSON from `object_to_json` no longer gives out the value for some arguments as the value for others. Before, `price(currency: "USD")` was written as `price`, and after `object_from_json` it was the price in every currency. Now `object_to_json` fails for a field that was selected with other arguments than the default ones, and says to use `selected_object_to_json`. `object_from_json` takes a value as the one for the default arguments, so `selected_object_to_json` leaves the field out for others.
- `selected_object_to_json` writes the type of the object under each alias, such as `kind: __typename`. Before, it left them out.
- `selected_object_to_json` and `selected_object_from_json` fail for a field with the alias `__typename`. Before, its value was lost, because the JSON has the type of the object there.
- The mutations in one `ctx.mutation` stop after a failure of one whose type is non-null, as those of a request do, also if the client sent its request with `@experimental_disableErrorPropagation`. Before, the ones after it ran. Reading one that did not run is an error.
- A null for the field of a `@oneOf` input in a query, or in the default value of its variable, refuses the query. Before, only the field with it failed, after the mutations before it had run.

### Changed
- **Breaking for clients:** the message of an error no longer starts with the class of the failure, so `MessageException: Only for staff` is `Only for staff`, and the extension `fullyQualifiedErrorClass` is gone. A client that has to tell errors apart needs a code, which a `FieldError` or an error builder can put into the extensions. In Rust, `error.to_string()` of a `Throwable` gives the message (`(*error).to_string()` no longer compiles), and `{error:?}` has the name of the type and the causes, for logs.
- `?` works on any error in a resolver, both on those of other libraries and on your own types. A `Throwable` holds the error itself, so `downcast_ref` finds it. `Throwable::from_error` is no longer needed and is deprecated. In the other direction, `?` turns a `Throwable` into a `Box<dyn Error>`, for example in `main`.
- **Breaking:** the trait `CortenQLException` is gone. Delete `impl CortenQLException for ...` for each error type, and keep `impl std::error::Error`. What it answered with several methods, a `Throwable` says with `kind()`: `Usage`, `Resolver`, `Internal` or `Cancelled`. `throwable_cause()` is `cause()`, and `is_passthrough()` is `is_attributed()`. For code that uses `cortenql_errors` directly, `null_on_data_failure` is gone, and `UsageException`, `FrameworkException`, `ResolverException`, `InternalError`, `CancellationException` and `UnsetFieldException` no longer implement `std::error::Error`, only `Throwable` takes them.
- The error of a service that does not start says only what is wrong. Before, many of them began with `Illegal Argument found : ` or `Invalid DispatcherRegistryFactory configuration.`. In Rust, mistakes in resolvers and access checks are all a `GraphQLBuildError`, in place of ten types such as `BadResolverSelectionSetTypeException` and `VariableCycleException`.
- A request can take at most 30 seconds. Then its resolvers are cancelled, the client gets the error `The request took too long.` with `"data": null`, and the log names the operation. A subscription can go on for longer: the time is for its start, and for each event. `with_request_timeout` on the builder changes the time, and `None` turns it off. The engine now needs the timers of the Tokio runtime, which `#[tokio::main]` has. A runtime from `Builder` needs `enable_time()` or `enable_all()`, otherwise the first request panics.
- Lists whose items load more data in batches, such as posts with their author, take about 30% less time in the engine, and a third less memory while they are in progress. The engine now loads each such field in one task.
- Resolvers and access checks that wait for each other in a circle end with the request, with `The request took too long.` Before, the engine searched for such circles while a request ran, and answered with an error about two of them. It still refuses required selections that need each other when the service starts.
- A mistake in the engine itself is only `Internal error` for the client. What went wrong is in the log, with the line of the code. Before, a client could read texts such as `IllegalStateException: Expected parameters.field to be non-null.` An error reporter gets an `InternalError`, and `detail()` has the text. Errors that a module can do something about do not change.
- An operation can select 2,000 fields instead of 10,000, and nest 50 of them instead of 250. If a client needs more, raise the limits with `with_max_query_fields` and `with_max_query_depth`. The query of GraphiQL is well below both.
- A client whose query asks for too much gets one of two errors: `The query is too large.` or `The query is nested too deeply.` Before, there were nine texts for this, some with numbers that count in a way that a client does not know. The limits are in the documentation. A query is also measured before its fields are checked, so it only gets this error.
- `ValidationErrorType` of `cortenql_graphql` has `TooLarge` and `TooDeep` instead of `MaxQueryFieldsExceeded`, `BadFaithIntrospection`, `MaxValidationStepsExceeded` and `MaxQueryDepthExceeded`, and `query_size::MAX_LEVELS` replaces `validation::MAX_SELECTION_DEPTH`.
- A node resolver with `isSelective: true` can run several times for the same node in one request: once for each set of fields that is needed of it. Places that need exactly the same fields still share one call. Before, a place that needed fewer fields used the result of another one. The answers are the same. If the same node is needed in many ways and is expensive to load, cache it in the resolver, or leave out `isSelective`.
- A resolver that requires plain values of its object, such as the `id`, gets them without a small query if they are in memory. A list with two such batch fields takes about 20% less time in the engine. Fields with an access check or a resolver of their own take the same way as before.
- Queries, fragments and argument values can nest 250 levels instead of about 600. The memory for errors and nested filters grows with each level, and in a debug build a query of 490 levels ended the process.
- A service does not start if required selections use the same variable for a list and for a single value. Use two variables. Before, the resolver of the list got a single value, and the request failed.
- A service does not start if a type implements `Node` without `@resolver`. Before, `node(id:)` and references to such a type did not work, and only a request showed it.
- A service does not start if a `@parent` field has a type that no object above it can have. Before, the field was always null.
- A service does not start if the `pageInfo` of a `@connection` has another type than `PageInfo`. Before, each request for the page failed.
- A service does not start if a field of `Query`, `Mutation` or a `@namespaceType` has neither `@resolver` nor a resolver, and the error names all of them. Before, such a field was null in every response, so a mutation that forgot `@resolver` looked as if it had run. `with_lenient_resolver_validation(true)` still allows it.
- For code that uses `cortenql_engine` directly: `DispatcherRegistryFactory` has `Default` instead of `new`, and `allows_missing_resolvers` instead of the two validators. Services do not change.
- For code that uses `cortenql_engine` directly: most interfaces that had only one implementation are gone. `NodeReference` and `RootFieldReference` are types, and the selections of a query come from functions in place of a factory. Services do not change.
- For code that uses `cortenql_graphql` directly: `ScopedSchemaBuilder::build` returns the view itself, and there is no `SchemaView::Full`. A rule for schemas only has the methods that CortenQL's own rules use, and `validate` runs a list of rules. Services do not change.

### Removed
- `with_data_fetcher_exception_handler` of the builder. No service could write a handler for it, because its trait needs a type that is private in the engine. Use `with_resolver_error_builder` to decide what the client sees of a failed resolver, and `with_resolver_error_reporter` to hear of it.

## 0.2.0 - 2026-12-26

Subscriptions, partial results with `@defer`, one word for a module, and many fixes. If you use 0.1.0, update: the changes under Security are not in it. The API has breaking changes, which are under Changed. A service whose modules use `module!` and `#[resolver]` needs few changes.

**What you may have to change:**

| In 0.1.0 | In 0.2.0 |
| --- | --- |
| `Tenant`, `TenantModule`, `tenant_module!` | `Module`, `Resolvers`, `resolvers!` |
| `cortenql::tenant_api`, `cortenql::tenant_runtime` | `cortenql::module::api`, `cortenql::module::runtime` |
| `TenantUsageException`, `TenantResolverException`, also in what clients get | `UsageException`, `ResolverException` |
| `@tenantLocal` in a schema | `@inaccessible` |
| `Module::with_service(database)` on each module | `compose(modules)?.provide(database)` once for the app |
| `StandardResult` from `execute`, which could be cloned | `OperationResult`, which cannot |
| an instrumentation with `begin_*` and `instrument_*` | `around_request`, `around_operation` and `around_resolver` |
| `with_mat_settings`, `with_metrics_for_every_field`, `allow_subscriptions` | remove the call |

- **Clients** have to send variables of the declared type: `"5"` for an `Int` is now an error.
- **Resolvers** have to set every field that another resolver or an access check needs. A field that was left out was `null` before, and is an error now.
- **At the start**, a service finds more mistakes in its schema and its resolvers, so one that started before can refuse to. The error says what to correct.

The rest of this section has every change in detail.

### Security
- A text with many syntax errors in `ctx.query` or in required selections only reports the first one. Before, 20 KB took 20 seconds and 800 MB, because each error showed the text around it.
- The errors about an invalid query are not much longer than the query. Before, each error could repeat all of a long name in it, and conflicting fields below a long name also took memory for each conflict before the first one was reported: a query of 1 MB could take several hundred megabytes. Now validation stops when its messages have 256 KB together. The places in the query that an error names count too.
- A small query for the same node twice, or below a resolver that calls `ctx.owned_selections()`, can no longer block a thread or use up all memory. Each level of an interface multiplied the work by the number of types that implement it. Now the node is loaded again if a comparison takes too long, and `owned_selections` fails above 50,000 fields.
- The arguments of an operation can take at most 32 MiB of memory, where a variable counts wherever it is used. `with_max_argument_bytes` on the builder changes that. A client that sends little is allowed less: 1 MiB, and 8 bytes for each byte of its query and variables, because each object of a list can need the arguments again. Before, a request of 130 KB that used one variable 10,000 times in a list took 3 GB. The default values of arguments and of the fields of input objects count too, also if the query leaves them out: 29 KB with many `{}` could take 4 GB. Variables are measured before their default values are filled in.
- A `@parent` field is null if the object above has another type than the field. Before, it gave that object whatever its type was, so the fields of another object were read as those of the parent, and the access checks of the parent looked at the wrong object.
- An object from `selected_object_from_json` knows which field each value belongs to, whatever the client calls it. Before, a query like `{ user { name: email } }` made the engine take the email for the `name`, without the access check of `email`, and fields with an alias were missing. `selected_object_to_json` writes the selected field under each alias, also if the object was built without knowing them. A resolver that reads `name()` of such an object gets an error, and not the email. Also, `put_alias` in `to_builder()` replaces the value of an object from `ctx.query`; it had no effect if a resolver returned the object.
- A resolver gets a node that it requires also if the client asks for the same one with `node` and sees its type, but not that the type is a node. Before, the resolver got the error of the client.
- A client without access to a field gets the error of the access check also if the value of the field cannot be used, such as an object of a wrong type. Before, it got the error about the value. That error also no longer names a type that the scope of the client hides.
- `batch_by_same_selection` and `SelectionSet::structure` fail for selections with more than 10,000 fields that have selections of their own. With fragments, a query of a few hundred bytes could have millions of them. The structure of equal selections is also computed once for a batch, and not for each node.
- The objects of a list also share the arguments that a resolver or an access check passes on to the fields it requires, as in `variables(ids = argument("ids"))`. Before, each object had a copy of them, so a query of 15 KB took 3.8 GB for a list of 50 objects. Now it takes 85 MB.
- A query with a reference to another root field no longer stays in a cache that does not look at its size. The selections of the client below such a field were kept there, so many different large queries could fill the memory.
- The objects of a list share the arguments of a field. Before, each object had its own copy, so a query of 15 KB with a variable of 3 KB that it repeats in an argument took 2.3 GB for a list of 50 objects. Now it takes 24 MB. `Arguments::from_data` and `FieldSelector` have the arguments in an `Arc`, which only matters for code that calls them itself.
- A batch resolver that groups its items by what they select no longer hangs on a query that repeats a field under other names at several levels. Each level multiplied the work, so a query of a few hundred bytes could keep a processor busy for minutes.
- The validation of a query with fragments on thousands of types of the same interface takes milliseconds. Before, it looked up all types of the interface again for each fragment, which took more than a second for 5,000 types.
- The validation of a query takes little memory if the query selects many fields on an interface and also on the types that implement it. Before, it copied all these fields for each type before it counted its steps, so 150 KB took 1.4 GB in a schema with 300 types.
- A small query can no longer end the process of the server. If its fragments spread each other in several circles, 2.5 KB were enough to overflow the stack while the query was checked, before any resolver or access check. Now it only gets the errors about the circles.
- A client with a scope can no longer read a field that its scope hides through an interface. If a type implements an interface only in an extension for another scope, `... on` that interface gave the fields of the type to everybody, although asking for them directly was refused. Now such a fragment does not apply to the type for a client that does not see that it implements the interface.
- `ctx.query` and `ctx.mutation` fail if a variable has no value. Before, the argument was left out without a word: after `ctx.query("posts(author: $author)", variables)` with a value for `auther`, the resolver got the posts of everybody. To leave a value out on purpose, declare the variable with a nullable type, as in `query ($author: String) { posts(author: $author) }`. Fields without `query { .. }` around them now also have the types of their values checked.
- A client with a scope can no longer send an input field or an enum value that its scope hides. Written in the query they were refused, but as a variable they reached the resolver.
- Introspection no longer shows what a scope hides in the default value of an argument or an input field. Hidden input fields are left out of it, and a default with a hidden enum value is `null`. Resolvers still get the whole default.
- `node` and `nodes` treat the ID of a type that the scope of the client hides like the ID of a type that does not exist. Before, the client got no data either, but the resolver of the hidden type ran, and the error told that there is such a type. Resolvers can still load any node with `ctx.query`.
- `__schema` and `__type` always answer from the schema of the client. Below a field that returns `Query`, they showed the types and fields that the scope of the client hides.
- `AccessChecks::field` with a field of an interface, such as `character::Name`, guards the field in every type that implements the interface. Before, this compiled, but it had no effect.
- A service does not start if its own `CheckerExecutorFactory` has a check for an interface, a field of one, a union or a root type such as `Query`. The engine never runs such a check, so it had no effect either.
- A value that a data fetcher of the engine returns together with an error is guarded by the access check of its field. Before, the error let the value past the check. Resolvers with `#[resolver]` cannot return both.
- The caches of parsed queries and of query plans are limited by the memory that they take, about 192 MiB together, and no longer by the number of queries. Before, 30 different queries of 0.2 MB kept 2.7 GB. `with_query_cache_bytes` on the builder changes the limit. Queries with errors are not remembered anymore.
- The validation of a query stops after a million steps, which take a fraction of a second, and refuses the query with one error. Before, a query of 19 KB could keep a processor core busy for 27 seconds.
- An operation can select at most 10,000 fields, where a fragment counts wherever it is spread. `with_max_query_fields` on the builder changes that, and `with_max_query_depth` sets how many fields can be nested.
- A query about the schema can select at most 500 fields, and none of the lists of `__Type` below itself, as in `fields { type { fields { name } } }`. Before, 109 bytes could ask for 4.4 MB. The queries of GraphiQL and other tools fit.
- `with_checker_executor_factory` on the builder adds access checks, as `with_modules` adds modules. Before, a second call replaced the checks of the first without a word, so its fields were open to everybody. If several have a check for the same field or type, all of them must allow access.
- If several access checks deny the same field or type, a resolver can only read it if all of them allow that. Before, only the first one was asked, so the order of `with_checker_executor_factory` decided. `AccessChecks` was not affected, since it always denies resolvers too.
- A client without access to a field no longer learns why the field failed, such as `row 5 not found`, or that the object behind it does not exist. It gets the error of the access check. The failure still goes to the error reporter.
- An argument or an input field with `@idOf(type: "Book")` only takes the ID of a book. Before, a client could send the ID of an author, and the resolver got its internal ID as a `GlobalID<Book>`, so it could load or change the book with the same number.
- A selective resolver of a root field that another field refers to is told what access checks and other resolvers need of its object. Before, it was told only what the client selected. An access check that requires another field through the reference read `null` in place of its value, and could allow what it should refuse.
- A selective resolver is told every field that an access check or another resolver needs of its object, also if their `@include(if: $x)` or `@skip(if: $x)` depends on an argument. Before, if a query used such a field twice with different arguments, the resolver was told what the first one needs. The access check of the second read `null` in place of the value, and could allow what it should refuse.
- An access check that cannot read a value that it requires denies access with an error. Before, a field that a resolver had left out of its object, or that the engine had not asked a selective resolver for, was `null` for the check, which could allow access because of that. A null where the schema does not allow one is an error for the check too. If a service has a check that relied on such a `null`, the resolver has to set the field, and it can set it to null.
- The answer to a client with a scope never has a type or an enum value that its scope hides. If a resolver returned one, through an interface, a union, `node` or an enum, the client got it, even with the name of the type. Now that place is null, with an error that names neither.
- A schema is refused if the default value of an input field leads back to itself, as in `input Filter { not: Filter = {} }`. It has no end, so a request that used it overflowed the stack, which ends the whole process. The error names the fields, both when the schema is compiled and when the service starts.
- A client does not learn the name of an input field that its scope hides. If such a field is required, an input object without it cannot be used, and the error named the field and its type.
- With `with_meter_registry`, only the first 500 names of operations have metrics of their own, and all others share the name `(other)`. Clients choose these names, so one that sent a new name with each request could fill the memory of the process.
- A query of a kilobyte can no longer keep the server busy for minutes. If it selected a field on an interface and on a type that implements it, the engine wrote everything below twice for a selective resolver, at each level again. Now it is written once, and a resolver that would be told about more than 50,000 fields gives an error.
- A resolver that reads a field gets an error if another resolver left the field out of its object, or set it to a null that the schema does not allow, both in what it requires and in what it queries with `ctx.query`. Before, it read `null`, so its answer could be wrong, and so could an access check that requires that answer. If a service has a resolver that relied on such a `null`, the other resolver has to set the field, and it can set it to null if its type allows that. The client still gets `null` for a field that it selects itself.
- A `BigInteger` with an exponent, such as `1e20`, can have at most 500 zeros added to it. Before, it was 10,000, so a list of 100,000 short numbers took 4.4 GB. Longer numbers can still be sent with all their digits.
- A service made with `cortenql new` answers only requests for `localhost` and `127.0.0.1`. A website could let its own name point to the computer of a developer, and then send queries to the service that runs there. `src/server.rs` has the list of names.

### Added
- `compose(modules)?.provide(database)` gives a service to all modules, before `build()`. It is used in place of what a module makes for the same type with `#[provide]`, so a test can give a fake.
- `execute` can give a partial result. With `ExecutionInput::builder().partial_response(true)`, the parts with `@defer` come later: `is_partial()` says that some follow, and `into_payloads()` gives each one when it is ready. Without it, the result is complete as before.
- `with_introspection(false)` on the builder refuses `__schema` and `__type` in the queries of clients.
- Subscriptions. A field of `extend type Subscription` has `@resolver`, and its resolver gets a `SubscriptionContext` and returns a stream, as in `Ok(news.changes(id).map(move |id| ctx.node_ref(&id)).boxed())`. With `partial_response(true)` on the input, `execute` gives an `OperationResult` with `is_subscription()`, and its `into_payloads` has a result for each event. Each one sees new data, and the access checks run again.
- `ctx.arguments().check_page_size(100)?` in the resolver of a connection refuses a request for a page with more than 100 items.
- The GraphiQL page runs subscriptions, if the server sends the events as server-sent events. It loads a fixed version of each package now, because the newest ones do not work together.

### Changed
- A service does not start if its schema breaks a rule for schemas, such as that a field with arguments has `@resolver`. Before, only the generation of code checked them, so a schema that a service got as text could break them, and requests failed or got wrong values. The error names each mistake with its file. For a field with arguments, add `@resolver` and write its resolver.
- A service does not start if a variable from a field can be null where its use does not allow that: if `@skip` or `@include` can leave the field out, or if a computed variable is declared as nullable for an argument like `Int! = 5`. Before, the field failed with each such request. A variable from the object and a field of the query with the same name are no longer ambiguous.
- The error for `BackingData` as the type of an argument, and for a `@backingData` class that starts with `self::` or `super::`, names the field of the schema. Before, the generated code did not compile. Use the whole path, such as `crate::films::Cast`.
- A schema is refused if a connection has page info with a cursor that is not a text or a list in place of a boolean. Before, the service started and clients got an error for the field.
- A service does not start if a connection could never answer: if its `pageInfo` is a list or not an object, or if a field with pages in both directions has a default value for `first` or `last`, as in `posts(first: Int = 10, last: Int)`. Every request with `last: 5` failed there, because it also had `first: 10`. Leave out the default value, and give the size to `to_offset_limit`.
- A service does not start if a resolver passes a list that can contain null to an argument with a default value whose items cannot be null, such as `tags: [String!] = []`. It was accepted, but each request with such a null failed.
- A service does not start if a resolver passes a value that can be null to an argument that does not allow it, in two more cases: from a field to an argument with a default value, such as `b: Int! = 5`, and a single value to a list, such as `b: [Int]!`. Both were accepted, but each request in which the value was null failed. A value from an argument that the client can leave out still fits `b: Int! = 5`. A single value that can be null now fits `b: [Int!]`.
- A service does not start if a scope can see a field but not a required argument of it, or an input type but not a required field of it. Its clients could never use them: each request failed, with an error that named the hidden argument. Hide the field from the scope as well, or let the argument be null or have a default value.
- A variable has to be of the type that it is declared with, as the GraphQL specification says. A request with `"true"` for a `Boolean`, `"5"` for an `Int`, `"1.5"` for a `Float` or `5` for a `String` is now an error. Before, such values were converted, as old versions of graphql-java did. Variables that a resolver gives to its required selections follow the same rule. An `ID` can still be a number, and a `Long` or a `BigDecimal` text.
- `cortenql_tenant_api` and `cortenql_tenant_runtime` are one package, `cortenql_module`. `cortenql::tenant_api` is now `cortenql::module::api`, and `cortenql::tenant_runtime` is `cortenql::module::runtime`. `cortenql::module::runtime::tenant_module` is `cortenql::module::runtime::resolvers`.
- A tenant is now called a module, the word that `module!` and `cortenql add module` had already. `Tenant` is `Module`, `TenantModule` is `Resolvers` and `tenant_module!` is `resolvers!`. A service whose modules use `module!` compiles without a change.
- `TenantUsageException` is `UsageException`, and `TenantResolverException` is `ResolverException`. Clients see the first name in the message of an error, as in `UsageException: Invalid GlobalID: "junk"`, and in `fullyQualifiedErrorClass` of its extensions. A client that looks for the old name has to change. `TenantModuleException` of the engine is `ModuleException`.
- The engine and `cortenql_errors` say module too, for code that uses these packages directly. `TenantModuleMetadata` is `ModuleMetadata`, its field `tenant_metadata` is `module_metadata`, and `tenant_name` of a `Caller` is `module_name`. `is_tenant` and `is_tenant_usage` of an error are `is_module_error` and `is_usage_error`, and the `handle_tenant_errors` functions are `handle_module_errors`. `runtime::tenant_loading` is `runtime::module_loading`.
- The directive `@tenantLocal` is `@inaccessible`. It hides a field from every client, while the resolvers of all modules can still read it, so it was never local to one module. A service whose schema has the old name does not start, so no hidden field becomes visible by accident. A schema can no longer define an `@inaccessible` of its own.
- `execute` returns an `OperationResult` in place of a `StandardResult`. It has the same methods, but cannot be cloned.
- The stream of `reactive_execute` borrows neither the service nor the schema ID, so a web server can send it as the body of a response.
- `CachedQueryPlanFactory::new` takes the maximum in bytes instead of the number of plans, and `DEFAULT_MAXIMUM_SIZE` is now `DEFAULT_MAXIMUM_BYTES`. The metric `cortenql.query_plan.cache.eviction_weight` counts bytes.
- `MatSettings` and `with_mat_settings` are gone. With them, a selective resolver ran again when something needed more fields of its object. Now each call is told everything up front, so remove the setting. Only `@resolver(isSelective: true)` in the schema says that a field is selective.
- `Instrumentation` has three hooks: `around_request`, `around_operation` and `around_resolver`. Each gets the call that the engine is about to make as a future, and returns the one that is made instead. They replace `CortenQLResolverInstrumentation`, `with_resolver_instrumentation`, the `begin_*` and `instrument_*` methods with their observers, and `observes_fields`. Parsing, validation, access checks and fields without a resolver have no hook anymore, so large responses are always written the fast way.
- The metric `cortenql.field` is the time of the resolver itself, without the access checks and required fields that it waits for, and the label `field` is always like `Film.title`. `with_metrics_for_every_field` is gone, so fields without a resolver are not timed.
- `CortenQLBuilder::allow_subscriptions` is gone. It turned off the check that refused a schema with subscriptions, and there is no such check anymore.
- A selective resolver sees all fields that are needed of its object, also those that other resolvers and access checks require. Before, it saw only what the client selected. If it left out a field that a resolver needed, that was an error, unless `MatSettings` let the resolver run again.
- `Module::with_service` is gone. Give the service to the app instead, once for all modules: `compose([accounts::module(), posts::module()])?.provide(database)`. All modules get the same service of a type, so if two of them need different ones, each needs a type of its own, such as `struct PostsDatabase(SqlitePool)`.
- The resolvers of modules are made by `build()` and no longer by `compose()`. If a resolver needs a service that is not there, or a `#[provide]` function fails, `build()` gives the error.
- A service does not start with something that no module needs. The message names the services that it does need. Such a service is mostly there as the wrong type: with `Arc::new(FakeMailer)` in a test, a module that needs an `Arc<dyn Mailer>` used its own, real one.
- The type of a computed variable, as in `computed("String!")`, is compared with the places where the variable is used, when the service starts. Before, it could be anything, also a type that does not exist.
- A named fragment of a module cannot be called `Main`, and neither can one next to an operation in `ctx.query`. The engine gives this name to the selections that use the fragment, so the error was about a fragment that spreads itself.
- If two names of a schema become the same in Rust, such as the fields `fooBar` and `foo_bar`, the one that is already written like in Rust keeps it, and the other gets an underscore. Before, the first in the schema got it, so code could read the other field after a change of their order. The getter of a field `filmOrThrow` is always `film_or_throw`, and next to it that of `film` with the failure is `film_or_throw_`. The arguments of a field called `Self` or `self` are `QuerySelf_Arguments`.
- The same goes for the types for arguments. The arguments of `Film.setTitle` and of `FilmSet.title` both want `FilmSetTitleArguments`, and now the first in the alphabet gets it, here `Film`. Before, it was the first in the schema.
- The getter and setter of a field called `get`, `getAlias`, `isPresent`, `fromList`, `fromEdges`, `fromSlice` or `objectBuilder` end in an underscore, as in `get_()`. Before, they hid the function of the generated type with the same name.
- `cortenql::graphql` no longer has functions that nothing in the framework called: `schema::to_document`, `schema::invariants`, `get_default_sdl`, `raw_value`, `is_global_id`, `external_to_internal_value`, `to_sdl_filtered`, `TypeExpr::parse` and `effective_default_value`. `AddDefaults::force_add_root_types`, `IncludeNodeSchema::Always` and the locations of `SchemaDefinitionException` are gone with them. Services that only use the prelude do not notice.

### Fixed
- A connection from `from_edges` without edges says `hasNextPage: false`, also if the resolver said that there is a next page. There is no cursor to ask for that page with, so a client that trusted it was stuck.
- A service starts if the resolver and the access check of a field both take a variable from the same field. Before, it failed with `Ambiguous source`.
- An instrumentation that answers an operation with an error after it was executed also stops its parts with `@defer` and the events of its subscription. Before, the client got them although it was refused.
- A resolver or an access check that requires `node(id: ..)` of a type that the client does not see gets the node, also if the client asks for the same one in the same request. Before, it got the error that is meant for the client.
- The class of `@backingData` can contain `()`, as in `crate::Page<()>`.
- A query can select a field through several interfaces that give it different interfaces or unions as its type, as in `repo { ... on Ownable { owner { id } } owner { login } }`, where `owner` is a `Node` in `Ownable` and an `Actor` in `Repo`. Before, such a query gave no response at all, only the error `Cannot merge selection sets`.
- A variable inside a JSON value keeps its value. In `log(events: [{ kind: $kind }])` it got the type of the whole argument, so `"a"` became `["a"]` if the argument was a list, and null was refused if the argument could not be null. This happened to the variables that a resolver gives to its required selections, and to those of `ctx.query` and `ctx.mutation` without `query { .. }` around the fields.
- `selected_object_from_json` and `selected_object_to_json` keep all fields if a client selects a field on an interface and on its type, as in `doc { author { name } ... on Post { author { email } } }`. Before, the email was lost without an error.
- A panic in the error reporter or the error builder of a service no longer loses the whole response. The other fields keep their values, so the client learns that a mutation of the same request has run. If the builder panics, the client gets an error that says so, without the original message, which it may have wanted to hide.
- `ObjectBuilder::put_alias` refuses an alias that is the name of another field of the type. If a resolver returned such an object, a client that asked for that other field got the value.
- If one group of `batch_by_same_selection`, `batch_by_own_fields` or `batch_by_custom_grouping` panics, only the nodes of that group fail. Before, all nodes of the batch did.
- A page of a connection that has no items, such as the one before the first cursor, says that there is no next and no previous page. It has no cursors, so a client that trusted `hasNextPage: true` could not ask for that page.
- A number with the smallest possible exponent, `1e-9223372036854775808`, for an argument of another type such as `Int` gives the usual error in a debug build. Before, the request panicked. Release builds were not affected.
- A null in a `@oneOf` input is an error also if the client leaves out the brackets of the list, as in `find(by: { id: null })` for `by: [FindBy]`. Before, the resolver got the null.
- A subscription whose only field is left out by `@skip` or `@include` is refused with an error. Before, the client got an empty object, as if the subscription had started and ended.
- The response to a request that is refused before it runs, such as one with a syntax error, has no `data`. Before, `execute` gave `"data": null`, so a client could not tell it from a request that ran and failed. `is_data_present()` is false then, as it was for `reactive_execute`.
- No mutation runs after one that makes the answer null. With `mutation { pay ship }`, where `pay` is `Receipt!` and fails or is denied, `ship` still ran, and the client got `data: null` as if nothing had happened. If `pay` can be null, `ship` runs as before. The mutations after the failure also report no errors, not even for invalid arguments.
- Everything after a mutation sees what it changed. Nodes and required fields were loaded once in a request, so with `mutation { a: rename(name: "A") { name } b: rename(name: "B") { name } }`, `b` had the name `A`. A resolver that read a node with `ctx.query` before it changed it returned the old one too. What was saved was correct. An access check that reads fields also sees them as they are when its mutation starts.
- Nodes that wait for each other are an error. If the resolver of a node read its own node with `ctx.query`, or two nodes read each other, the request waited forever. Now the read fails and names the node.
- Resolvers can start at most 100 operations within each other, with `ctx.query`, `ctx.mutation` or references to fields, and one more is an error. Before, a resolver that led to itself overflowed the stack, which ends the whole process. That could happen at 50 operations already, and 100 always fit now.
- A reference to a root field that leads back to itself, as when the resolver of `latest` returns `ctx.root_field_ref(query::Latest, NoArguments)`, is an error of the fields below it. Before, it overflowed the stack, which ends the whole process. Two fields that refer to each other did the same.
- A resolver can return an object that it got from `ctx.query` or `ctx.object_value()`, whatever aliases it used. The engine looks up the fields by their names and arguments in the schema. Before, it used the aliases: after `viewer { name: email }`, the client got the email as the name. A field that the object does not have is an error that says so, and no longer a null without one.
- `node` and `nodes` answer with the ID as the server writes it. The ID of a client can be spelled in another way, such as without the padding of Base64. Before, the answer repeated that, and one request loaded the same node once for each spelling.
- An ID in `nodes(ids:)` that is malformed or names no node type gives null and an error at its place in the list. Before, one such ID made the whole answer null, with all other fields of the query.
- The tool for global IDs in GraphiQL encodes an ID with a colon in it, such as `Post:2024:5`, and writes and reads all characters as the server does. Before, it left out everything after the second colon.
- A resolver that fails with an `ErroneousFieldException` without errors in it gives the client an error. Before, the field was null, and nothing said that it had failed.
- `object_from_json` and `input_from_json` fail if the JSON has the `__typename` of another type. Before, they ignored it unless the type was an interface or a union.
- A resolver can read a `DateTime` or a `Time` with a dot and no digits after it, as in `10:15:30.Z`. The schema accepted it already, and the resolver failed when it read it.
- A resolver that passes on the failure of its own `ctx.query` keeps the reason, also if a field of that query has the same path as its own. Before, the error was `FieldFetchingException should not be recursively applied for the same field`.
- A function that gives the variables of required fields runs once for each field. It ran once to load the required fields and again to read them. If it gave something else the second time, or failed, such as one that reads the clock or a database, the request waited forever.
- A node resolver that gives an object with another ID than the requested one is an error for that node. Before, the client got the data of the other object with the ID that it asked for, for example if a batch mixed up two rows.
- `input_from_json` checks nested inputs too: a missing required field or a wrong `@oneOf` was only found when the value was read.
- `object_from_json` reads what `object_to_json` wrote if the type has a required field with backing data. It refused the `null` that stands for it.
- `"10:15+01:99".parse::<OffsetTime>()` is an error, and a very large offset no longer panics in a debug build. The times of clients were always checked.
- A page that starts at the largest position that a cursor can have, 2147483647, no longer panics in a debug build.
- An error at startup says what is wrong. For many mistakes, such as a variable from an argument that does not exist, it was only `Invalid DispatcherRegistryFactory configuration`, and the reason was in the source of the error.
- An object that is copied with `to_builder()` tens of thousands of times in a row no longer overflows the stack, which stopped the process.
- A page whose items are all left out, for example because the user may not see them, has a start and an end cursor. Before, it said `hasNextPage: true` without a cursor, so the client could not reach the items after it.
- `last: 3` with a `before` cursor beyond the end of the list gives the last three items. Items can be deleted after the client got its cursor, and then the page was empty.
- A batch goes on if the resolver that asked for its first item gives up, for example with a timeout around `ctx.query`. Before, a batch resolver that uses `ctx.query` itself failed for all of its items then, with "The request was cancelled".
- Access checks that need each other through references to root fields are an error, for example when the check of a user reads the boss and somebody is their own boss, or when it reads a `viewer` who is that user. Before, such a request waited forever.
- What an access check reads is only checked itself if somebody else asks for it. The result of that check was never used, but it ran. If the check of `User` read another `User`, such as the manager, that one was checked too, and so on until the request was over, which loaded hundreds of objects.
- A batch resolver waits for an object from a reference before the object goes into a batch. Before, a request waited forever if the access check of that object, or the resolver of the node, needed another item of the same batch.
- A panic in an access check, such as `unwrap()` on a missing user, denies only what it guards. Before, the whole request failed with an `Err` in place of a result.
- A required field can be called `subscription`, `mutation`, `query` or `fragment`. `#[resolver(object = "subscription { plan }")]` was read as a GraphQL operation, so the resolver got the field `plan` of the object itself. Only on the query type, `query { .. }` still means an operation. An operation there cannot give its variables default values, which were ignored.
- If a required selection passes an argument on, as in `books(limit: $limit)` with `variables(limit = argument("limit"))`, and the client leaves it out, it is left out there as well. The default value of the required field applies then. Before, the field got `null`.
- `ctx.query` and `ctx.mutation` use the default values of variables, as in `query ($count: Int = 5) { .. }`. They were ignored, so the field got its own default value, and `@skip(if: $flag)` failed.
- The values that a resolver gives to the variables of `ctx.query` and `ctx.mutation` are checked against their types, like those of a client. Before, a text for an `Int` or an unknown enum value reached the resolver of the other field, and an unknown field of an input object was left out without an error.
- `ctx.query` and `ctx.mutation` check their operation like that of a client, and the error says what is wrong. Before, two fields with one name and different arguments ran with the first arguments, variables that were not declared or not used went unnoticed, `mutation { .. }` ran as a query, and an unknown field was only "Failed to build QueryPlan for subquery execution". A value for a variable that the operation does not declare is an error as well.
- If `ctx.query` or `ctx.mutation` fails, the message has the reason. Before, it was only "Failed to build QueryPlan for subquery execution" or "Failed to resolve fields during subquery execution".
- `ctx.query` and `ctx.mutation` give an empty object if `@skip` or `@include` leaves out all of their fields, as for a client. Before, the resolver failed with "Failed to build QueryPlan for subquery execution".
- `ctx.query` and `ctx.mutation` with a fragment that spreads itself, directly or through another one, fail with an error that names the fragments. Before, they overflowed the stack, which stopped the whole server. The queries of clients were always checked for this.
- A module has only the resolvers, services and fragments of its own crate. Before, it also took those of another crate with the same name: of `src/main.rs` next to `src/lib.rs`, of a test file with the name of the package, and of the module itself if one of its test helpers depends on it. The service then did not start, with "more than one resolver", or used a service of the wrong crate without a word. If `src/main.rs` has a `#[provide]` that the library needs, give the service with `compose(...)?.provide(...)`.
- A fragment with `#[fragment]` or `with_named_fragments` has to fit the schema, also if no resolver uses it. Before, a mistake in it was found by the first request that used it. Two fragments with one name in one constant are a compile error, where the last one replaced the others without a word. The errors name the module.
- `#[resolver]` and `#[provide]` understand types that come from a `macro_rules!`, such as `$service:ty`. `#[provide]` took an `Arc<T>` from there for the service itself.
- `&Arc<T>` as a parameter of a resolver is a compile error that says to take `&T`. Before, it looked for a service of the type `Arc<T>`, and the service did not start.
- The error for a missing service lists what the module provides and the services that it was given, and the error of a function with `#[provide]` says which function failed.
- `#[resolver]` and `#[provide]` accept a function with lifetimes, a function called `context` or `injector`, and a module that imports a value called `Ok`. They give no warning of their own for a deprecated service.
- `object` or `query` on the resolver of a mutation is a compile error. Before, the service did not start. Variables next to an empty `object` or `query` are a compile error too, where they were ignored.
- The compiler says which context a resolver needs, also for batches and nodes, and that `#[cfg]` belongs on the function and not on a parameter.
- A request no longer waits forever if a resolver requires a field through an interface, and an argument of that field has another default there than in the object type. Such a schema is valid, as in `interface Named { name(size: Int = 1): String }` with `type User implements Named { name(size: Int): String }`.
- A type with `@namespaceType` that contains itself, as in `type Films @namespaceType { films: Films }`, is an error that names the fields. Before, the compiler never finished.
- A schema without a query field compiles, as in an app whose first module only has types. The query type gets the field `_` then, for which the generated code was not valid. A schema can use the name `_` itself too: in Rust it is `__`.
- Types can be called `Ok`, `Err`, `Some`, `None`, `From` and `SDL`, as in `union Result = Ok | Err`. In Rust, `SDL` is `SDL_`, because the text of the schema has that name.
- A field called `clone` is `clone_` in Rust, so that the types still have the `clone` of Rust.
- `cargo test` does not run code in the descriptions of a schema anymore if it is in `~~~`, in more than three backticks, in a quote or a list, or marked as `rust`. A description with a single `\r`, or with a character that changes the direction of text, compiles.
- The types of `module!` give no warnings, also if they are in the file of a `build.rs`. Some names of a schema, such as `a__b`, gave some.
- Mistakes with `@parent` are errors while compiling, such as `owner: Int @parent`, a list, or a parent type that does not contain the object. Before, they compiled, and each request that needed the field failed. `@inaccessible` on a field that is from an interface is an error with a clear message too. Before, the service did not start, and the message was about a missing field.
- A connection of the wrong shape is an error that names the field: `first` or `last` that is not an `Int`, `after` or `before` that is not a `String`, `edges` without a list, and an edge without a `cursor` of type `String`. Before, the error was in generated code, or every request failed.
- `@idOf` on `after`, `before` or the `cursor` of an edge is an error, and so is an edge whose `node` is `BackingData`. Before, the first gave an error in generated code or an `Invalid GlobalID` in the resolver, and the second an error in every other module of the app.
- `@idOf` on something other than an `ID` is an error, and so is one on the `id` of a node that names another type. Before, both had no effect. A field also needs the same `@idOf` as in the interfaces of its type, or one for a narrower type. Before, a resolver that read the field through the interface got an error or the encoded text.
- With `schema { query: Q }`, a type that happens to be called `Subscription` or `Mutation` is an ordinary type while compiling, as it is when the service starts.
- A type called `Int`, `Float`, `String`, `Boolean` or `ID` is an error. Before, it was left out without a message. A scalar whose name differs from a built-in one only in upper and lower case, such as `scalar date`, is an error while compiling and not only when the service starts.
- A `class` in `@backingData` that is not a Rust type, or that has no path, such as `"Cast"` instead of `"crate::films::Cast"`, is an error that names the field. Before, the error was in generated code or did not say where it was.
- The same goes for a `class` such as `"fn"`, `"crate::Cast<>"` or `"crate::Cast(i32)"`, which still gave an error in generated code.
- More mistakes in a schema name the file, the line and the column: two types with one name, a default value of the wrong type, which is shown as it is in the schema, `type Query` without `extend`, a type that CortenQL defines itself, and a query in a schema file. For two types with one name, the message has both places. The rules of CortenQL name at least the file, also for a `@namespaceType` type that no field returns.
- With `schema { query: Q }`, types can implement `Node`. The fields `node` and `nodes` are in `Q` then. Before, they were always added to a type called `Query`.
- The same goes for `extend schema { query: Q }`.
- A `@oneOf` input with a required field or a default value is an error, as the GraphQL specification says. Before, the service started, and then refused every request that chose another field.
- A schema file can have only comments.
- Links in a `schema` folder that go in a circle are left out. Before, a file was there 41 times, or the build did not end.
- A package in a folder called `modules` is a module of an app only if there is a `Cargo.toml` next to that folder. Before, an app in `~/modules/app` had the types of everything else in `~/modules`.
- With `cortenql::build()` in a `build.rs`, the types of a new `schema` folder are there as soon as the module is compiled again, as without a `build.rs`. Before, they were missing until something else made Cargo run the `build.rs`.
- A module with `cortenql::build()` compiles also if its app has thousands of schema files. Before, the paths of all of them went into one environment variable, and with about 2,900 files Linux refused to start the compiler.
- `cortenql add module` refuses a name whose field exists already, such as `greeting` in a new service, or `node`. Before, it said that it added the module, and the service did not compile or start.
- `cortenql add module` works in a service that is part of a larger Cargo workspace. If it fails halfway, it takes back what it wrote. It no longer changes a comment that has a call of `compose`.
- `cortenql add module` leaves `src/main.rs` as it is if it has several calls of `compose`, and says what to add. Before, it added the module to the first one, which could be a service for something else.
- `cortenql new` refuses names that Cargo or Windows cannot use, such as `build` and `con`.
- The install script names the file that the shell reads, which is `~/.zshrc` on a Mac. It fails if the program does not run, and says so if another `cortenql` comes first in the `PATH`.
- A service made with `cortenql new` says which port it cannot use, and why. The program `cortenql` for Windows needs no library of Visual C++ anymore.
- `cortenql new` refuses a folder that a Cargo workspace above it takes for a member, also with a pattern such as `app?` or `**`. Several `cortenql add module` can run at the same time, and the list of modules keeps the format of `cargo fmt`.
- The server of `cortenql new` answers malformed requests with a GraphQL error and not with plain text.
- A mutation in a type with `@namespaceType` can call `ctx.mutation`, like one that is directly in `Mutation`. It did not compile there. `#[resolver(query = "...")]` and `ctx.query_value()` compiled instead, although such a service did not start or the call failed. Now they do not compile either.
- An example in a description of the schema that starts with `no_run`, `should_panic` or `edition2021` is not run by `cargo test`, like one that starts with `rust`.
- `cargo test` runs no code at all in the descriptions of a schema. Before, it still ran some, such as a list item with five spaces before its text, or a block that starts with `{.rust}`. The documentation of `cargo doc` still shows all of it.
- A type of the schema can be called `Cortenql`, `Std`, `Vec` or `Box`. With the first two, `use schema::*` hid the crates `cortenql` and `std`, so their modules of fields are now `cortenql_` and `std_`. With the others, `@backingData(class: "Vec<...>")` meant the type of the schema.
- `#[provide]` works in a file with a constant called `error` or `service`.
- `#[provide]` and `#[resolver]` on a function with `impl Trait` say that the type of a service needs a name. Before, the errors were about generated code.
- `@resolver(isSelective: true)` on a field whose type is a scalar or an enum is an error. It had no effect, since nothing can be selected there. Remove `isSelective` from such a field.
- A service does not start if a default value for `@idOf` is not the ID of such a node, as in `id: ID = "x" @idOf(type: "Film")`. Before, each request that used the default failed.
- If the fields that a resolver requires have a mistake, the error that stops the start names the resolver and its field. Before, a message such as `found declarations for unused variables: x` did not say where to look.
- A module that provides a service twice with `#[provide]` never starts. Before, it did if nothing needed the service or the app gave one, so a test with a fake passed and the real app failed.
- `#[fragment]` gives no warning of its own for a deprecated constant, like `#[resolver]` and `#[provide]`.
- `#[cfg_attr(condition, cfg(...))]` on a parameter of a resolver or a `#[provide]` function gets the same clear error as `#[cfg(...)]`.
- `module!` works if there is an environment variable `CORTENQL_SCHEMA` that has nothing to do with it. It took it for a sign that a `build.rs` had made the types.
- A client with a scope can leave out an input field whose default is an enum value that the scope hides. If the input was sent as a variable, the whole request failed with an error of the engine, which most servers answer with the status 500.
- `cortenql add module` refuses a name that would keep the service from building: that of another package in the workspace, and one that `main.rs` uses already, as in `mod films { .. }`. It also looks for fields in schema files that end with `.graphql`, leaves out files that start with a dot, and says so if the query type is not called `Query`.
- A module of a service can be called `resolvers`. The prelude had something with this name, which hid it.
- The install script gives no command for `PATH` if the folder has a character such as `'` or `$`, because the command did not work. It also no longer ends with an error after the installation if `HOME` is not set.

### Known bugs
- A request can wait forever if two rare things come together: access checks of your own (`CheckerExecutorFactory`) that read objects whose checks lead back to each other, and a batch resolver of which one item needs another through such a check. `AccessChecks` reads no fields, so it is not affected. Most circles of this kind are an error already. A timeout for requests in the server ends the others. In a random test made for such circles, 2 of 30,000 setups waited forever.

## 0.1.0 - 2026-12-24

The first release on crates.io. It is unstable: the API will change between 0.1 versions, and it has not been used in production. The changes are those since the pre-release below.

### Added
- The command `cortenql`. `cortenql new my-app` creates a service that runs right away, and `cortenql add module films` adds a module to it. Install it with `cargo install cortenql-cli`. Releases have it as a program for Linux, macOS and Windows, with an install script and a Homebrew formula.
- `cortenql::module!()`, which makes a crate a module of the service with one line. The schema is every file in its folder `schema`, and it finds the resolvers. It replaces `mod schema`, `tenant_module!` and `pub fn module()`.
- `Tenant::with_service`, `Tenant::with_named_fragments` and `CortenQLBuilder::with_scopes`.
- `schema!()` without files takes every file in the folder `schema` of the package. In a package in a folder `modules` it also has the types of the other modules there, so types of modules can refer to each other without a contract crate.
- `FieldResult`, `NodeResult`, `BatchFieldContext`, `BatchFieldResult`, `BatchNodeContext` and `BatchNodeResult` name what resolvers get and return, so that no signature has a type such as `Result<Vec<Result<Option<Vec<Option<Film>>>>>>`. They are other names for the same types, so existing resolvers compile.
- `resolve_each`, `resolve_with` and `object_values` on the contexts of a batch make its results and read the required objects.
- `cortenql::build()`, for the `build.rs` of a module that wants its types in a file. This is optional. It generates what `schema!()` generates, but into the file `schema.rs` in `OUT_DIR`, which `module!` includes and an IDE can open. Cargo runs it again when a schema file is added, changed or removed.
- `isOneOf` in introspection, as in `{ __type(name: "Filter") { isOneOf } }`. A tool that asked for it had its whole request refused.
- `#[fragment]` on a constant, as in `#[fragment] const TITLE: &str = "fragment Title on Film { title }";`, makes its fragments known to the module, so that resolvers can spread them by name. The module no longer has to list them with `with_named_fragments`. A syntax mistake in the text is a compile error.
- `#[provide]` on a struct with `Default`, or on a function that returns the value, makes a service of the module that resolvers take as a parameter. The module no longer has to list it with `with_service`. A function can take other services as parameters. A service that the app gives with `with_service` is used in place of a provided one of the same type.
- `#[resolver]` on an async function makes it a resolver, as in `#[resolver] async fn user(ctx: FieldContext<query::User>, database: &Database) -> FieldResult<query::User>`. The first parameter says which field or node it resolves, or which batch of them. Every other parameter is a service.
- `#[resolver(object = "firstname lastname", query = "currentYear")]` declares the fields that a resolver needs before it runs. `variables(short = argument("short"))` next to them gives them variables.
- `#[resolver(..., variables(first = computed("Int!")), provider = function)]`: an async function computes the variables that are `computed`, from the arguments of the field. It must return exactly these names. Their values are not checked against the declared types.

### Changed
- `module!` takes no argument anymore. It took a function that finished the setup of the module, as in `module!(with_data)`. A module now declares a service with `#[provide]` and a fragment with `#[fragment]` where they are defined, and the error message for an argument says so.
- The message for a service that is missing ends with "which is not in the services and which the module does not provide".
- A module with two fragments of the same name does not start. Before, the one that was added last replaced the other.
- `#[resolver]` goes only on an async function. It does not go on the `impl` of a struct anymore, and `#[resolver(database)]` for the services of the struct is gone too. Make the method `resolve` a function, and each field of the struct a parameter. What the method `requires` returned goes into the properties `object`, `query` and `variables`.
- `FieldResolver`, `BatchFieldResolver`, `NodeResolver`, `BatchNodeResolver`, `Requirements`, `Variable` and `VariablesProvider` are not in the prelude anymore, because `#[resolver]` writes the code that uses them. For a resolver that is added by hand with `TenantModule::with_field`, they are in `cortenql::tenant_api::resolver`.
- The functions of `cortenql_errors::exceptions` that ended with `_suspend` end with `_async`.
- A schema is refused at the start if the default of an argument or input field does not fit its type, as graphql-java refuses it. Before, the mistake showed on the first request that needed the default.
- `schema!`, `module!` and `cortenql::build()` check the rules that the Gradle plugin of Viaduct checks, such as that a field with arguments has `@resolver` and that `first` of a connection can be null. A schema that breaks one does not compile, and the message names the file and the field.
- `cortenql_graphql::bit_vector` is removed. The crate `fixedbitset` does the same.
- `with_proxy_resolver_factory` and `ResolverMetadata::is_remote` are removed. They were an extension point ported from Viaduct, for running resolvers on another server. The framework only had a placeholder that did nothing.
- `DateTime` refuses an offset without a colon, such as `+0200`, as graphql-java does. `+02` and `+02:00` are still accepted.
- The results of an operation, such as `StandardResult` and `UpdateResult`, are plain types and no longer traits behind an `Arc`. Their methods are the same.
- `execute`, `reactive_execute` and `get_applied_scopes` are methods of `CortenQL`, so a call needs no import. The trait `CortenQLService` that had them is gone: remove it from your imports.
- A cursor with incomplete Base64 padding is refused, as global IDs already were.
- Log messages of the engine have the path of their module as the target, without the name of a type behind it.
- `cortenql_engine::api::tenant_name_context` is removed. Nothing read it.
- `Instrumentation::request_shadow_field_execution` is removed. It ran a resolver a second time to compare the results. No part of the framework ever asked for it; it was an extension point ported from Viaduct.
- The fields that are only read from a node wait for it together, which makes lists of nodes about twice as fast. An `Instrumentation` therefore sees such a field begin when the node is loaded, and no longer before.
- Fields that are only read from an object that a resolver returned are written straight into the response. A page of 30 comment threads, about 750 fields, takes 0.6 ms instead of 2.7 ms. This is off if an `Instrumentation` observes fields: return false from the new method `observes_fields` if yours does not. `with_metrics_for_every_field` also turns this off.
- A list that a resolver returned is written into the response in one go, if everything selected in it is in memory. A list of 30 objects takes 120 µs instead of 190, and a server with 4 threads answers about twice as many of these requests. This is off when the point above is.
- The response is made when all its fields are there, and no longer next to fetching them, which makes requests with many nodes 10 to 25% faster. After a failure it is made at once, as before. This is off if an `Instrumentation` observes fields, or if the operation has a `@defer`.
- A server with several threads answers lists of nodes about 25% faster, because threads share less. On 4 threads that is 5,300 instead of 4,200 requests per second for 30 nodes. On one thread it is about 10%.
- `with_meter_registry` times only the fields with a resolver in the histogram `cortenql.field`, and no longer every field. A list of 30 objects took about five times as long with metrics, and now takes about as long as without. If you need the other fields, add `with_metrics_for_every_field(true)`.
- `reactive_execute` is as fast as `execute` if the operation has no `@defer`. Lists of objects in memory took about four times as long.
- Requests on several threads slow each other down less. They counted pointers to the same parts of the engine for each object of a response; now a request has its own. The fields that a query selects are also kept with its plan, unless `@defer`, or a variable in `@skip` or `@include`, decides about them.
- A request runs as one Tokio task, which serves more requests per second when many arrive at once. The resolvers of a request still wait at the same time, but they calculate one after another. A resolver that calculates for long should use `tokio::task::spawn_blocking`.

### Removed
- `enable_airbnb_bypass_do_not_use` and the directive `@bypassPolicyCheck`, with which a query could turn off access checks. A schema that defines the directive still can, but it has no effect and clients can see its definition.
- `with_field_rss_origin_filtering_kill_switch`, which turned off the rule that a field runs only its own required selections.

### Fixed
- A deeply nested query whose resolvers wait no longer overflows the stack, which ended the process. In a release build, lists nested 300 levels deep were enough.
- A mistake in a schema of several files no longer panics if it has text like emoji or Chinese. Errors about a schema are listed as message, file, line and column.
- The column in the location of an error counts characters, as in graphql-java. It counted bytes, so it was too high behind letters like `ü` or an emoji.
- An error about the name of the operation, such as `Unknown operation named 'C'.`, no longer has an empty list of locations.
- The literal `-0` for an `ID` is `"0"`, as in graphql-java.
- The messages about `BigInteger` and `BigDecimal` literals, and the error class of a null in a non-null variable, are those of graphql-java.
- A null variable in `@skip` or `@include`, as in `query($hide: Boolean = false) { name @skip(if: $hide) }` with `{"hide": null}`, counts as false. The whole request failed without a response.
- A null variable for a non-null argument, as in `query($id: ID = "1") { user(id: $id) { name } }` with `{"id": null}`, is an error of that field, and the other fields are answered. The whole request failed without a response.
- A subquery of a resolver, such as `ctx.query` with `user { name @include(if: $named) }`, no longer waits forever if everything below one of its objects is skipped.
- A reference to a root field gives the object, here `{}`, if everything that the client selects on it is skipped. It failed with a syntax error that showed internal text.
- If an item of a list does not fit its type, such as an object of a type that the interface does not have, only that item is null. The whole list was null.
- If a selective resolver returns an object with a field that fails, only that field is null. The whole object was null, if the field has an object, an interface or a union as its type.
- A field with an access check or a resolver that requires other fields, as in `parent { parent { name } }`, is answered below a field with the same name if the data is from a selective resolver. It was null with an internal error.
- The error for a wrong `Date`, `Time` or `DateTime` says what is wrong, such as `could not be parsed at index 10` or `Invalid value for MonthOfYear (valid values 1 - 12): 13`.
- A `DateTime` in a variable keeps all digits of its seconds, so a resolver gets `10:00:00.123456Z` and not `10:00:00.123Z`. A `DateTime` written into the query already kept them.
- If a resolver gives up on loading a node, for example after a timeout, others that wait for the same node load it again. They failed with a `CancellationException`.

## Pre-release of 0.1.0 - 2026-12-20

The first public release. It is unstable: the API will change between 0.1 versions, and it has not been used in production. It was only on GitHub, under the tag `v0.1.0` that the release above has now.

The port of the current engine of Airbnb Viaduct: schema handling, planning, execution, batching, selective resolvers, incremental delivery, scopes, the tenant API and code generation, with the tests of upstream.

### Added
- The `cortenql` package and library, for Rust 1.89 and newer.
- `schema!`, `Tenant` and `compose` support independent tenants without consumer build scripts.
- The `cortenql` crate, which re-exports what a service needs and has a prelude.
- `#[resolver]` and `tenant_module!`, which register resolvers without a list.
- `ResolverContext` in the prelude, for helpers that make objects with references to nodes.
- `AccessChecks`, which guards fields by the request context without the types of the engine.
- `FieldError` and `ErroneousFieldException` at the root of `cortenql`, for errors that reach the client as they are.
- `batching`, `CortenQLException`, `IllegalArgumentException`, `GlobalIDCodec` and `GlobalIDCodecDefault` at the root of `cortenql`.
- The examples `cli-starter`, `todo-app`, `blog-app`, `starwars` and `tutorials`.
- Benchmarks of the engine in `examples/tutorials/benches`.
- CI, `rustfmt` and `clippy` settings, and the documents in `docs/`.
- A documentation site in `site/`, with code that the tests run.

### Changed
- The project is named CortenQL. The packages were `viaduct-rs` and `viaduct_*` and are now `cortenql` and `cortenql_*`, and services import `cortenql` in place of `viaduct`.
- The code has the new name too: `StandardViaduct` is `CortenQL` with a `CortenQLBuilder`, the trait `Viaduct` is `CortenQLService`, and other types named `Viaduct…` are `CortenQL…`. Metrics are named `cortenql.…`, canonical schema paths start with `cortenql/`, and the placeholder member in printed schemas is `CORTENQL_IGNORE`.
- **Breaking for clients:** cursors have the prefix `__cortenql:idx:`, so cursors that clients hold from before are refused, and the error codes start with `CORTENQL_` in place of `VIADUCT_`.
- The workspace has nine crates in place of one for each module of upstream.
- The nine crates require exactly each other's version, so that the generated code and the runtime always fit.
- Tenant modules are Rust values that a service passes to its builder. Loading modules, schema files and `scopes.yaml` from resources is gone.
- The modules of the engine are grouped by what they do, and most of them are private.

### Fixed
- Linking multiple versions of the same tenant keeps their registrations separate.
- Required selections that define their own fragment can use the named fragments of their module.
- A request with a selective resolver is freed at its end.
- A request on several threads is freed at its end, also if a field failed or background work was cancelled.
- A denied access check on a node that cannot be loaded fails its field and not the whole response.
- A selective resolver finds its data again below an argument with a whole `BigDecimal` from a variable.
- A variable with a wrong `DateTime`, `@oneOf` input or unknown input field gives a response with an error.
