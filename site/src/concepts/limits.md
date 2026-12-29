# Limits

A client decides what a query asks for, and a small query can ask for a lot. The engine measures a query before it does anything else with it, and refuses it if it asks for too much. The client gets one of two errors: `The query is too large.` or `The query is nested too deeply.`

| What is limited | Default | Method of the builder |
| --- | --- | --- |
| fields of an operation | 2,000 | `with_max_query_fields` |
| fields nested in each other | 50 | `with_max_query_depth` |
| memory for the arguments of an operation | 32 MiB | `with_max_argument_bytes` |
| questions about the schema | allowed, up to 500 fields and two lists such as `types` and `fields` within each other | `with_introspection(false)` refuses them |
| fragments with `@defer` | 100 | none |
| time for a request | 30 seconds | `with_request_timeout` |
| work to check a query | a fraction of a second | none |
| memory for remembered queries | about 192 MiB | `with_query_cache_bytes` |

A fragment counts wherever it is used, since that is how often its fields can be in the response. The items of a list do not count, because nobody knows how many there are before the resolver ran.

Every field gets a copy of its arguments, so a variable counts wherever it is used. A client that sends little is allowed less than the limit: 1 MiB, and 8 bytes for each byte of the query and its variables. So a text of 1 MB can be used about 9 times. If clients have to send more than 32 MiB, raise the limit.

The first two are enough for the queries of normal clients. If yours needs more, raise them. Fields and fragments together can be at most 250 levels deep, whatever the limit is. If your clients are not all your own, set both to a bit more than what your largest real query needs.

The memory for remembered queries counts for each schema. A third of it is for parsed queries, and each [scope](scopes.md) that clients use has that third for itself. The rest is shared. With the default and ten scopes, that is up to 640 MiB for parsed queries and 128 MiB for the rest.

A request that takes too long is stopped: its resolvers are cancelled, and the client gets the error `The request took too long.` with `"data": null`. The log names the operation. What a mutation has changed until then stays changed, so a client must not take this error as "nothing happened". Parts with `@defer` have to be there within the same time. A subscription can stay open for as long as it wants, and the time is for its start and for each event.

The limit uses the timers of Tokio. `#[tokio::main]` turns them on. If you build the runtime yourself, call `enable_all()`. A resolver that computes without an `await` cannot be stopped, so move such work to `tokio::task::spawn_blocking`.

## What you still have to do

- **Limit your lists.** A query for the friends of friends of friends is small, and it multiplies the lengths of three lists. Give long lists a largest page, as in [Connections and pages](connections.md).
- **Limit the size of a request** in the HTTP server. A query is rarely larger than 32 KB.
- **Limit how many operations run at once.** With hundreds at the same time, each of them costs more processor time and finishes late. `src/server.rs` of a project from `cortenql new` runs 32, and the others wait for their turn. If your resolvers mostly wait for a slow service, raise `OPERATIONS_AT_ONCE`, because the processors have nothing to do meanwhile. If they only make fast database queries, a smaller number can be better. Measure it with your own queries.
- **Decide who may ask.** Turning introspection off does not hide anything, since error messages name types and fields. Use [scopes](scopes.md) and [access checks](access-checks.md).
