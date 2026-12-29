# Parity with Viaduct

The same app twice: in Rust on CortenQL (`src/`) and in Kotlin on the real Viaduct (`kotlin/`). Both have the schema in
`schema/` and resolvers with the same names that do the same. A request to both must give the same answer, and call the
same resolvers.

The tests in [`conformance/suite`](../suite/README.md) compare the engine with the specification. This compares everything
above it too, as an app uses it: resolvers, fragments, variables, global IDs, scopes and access checkers.

## How it is tested

- **For every pull request**, `cargo test` sends the requests in `golden/` to CortenQL and compares with the answers that
  Viaduct gave. This takes seconds and needs no Java.
- **Every Monday**, `.github/workflows/parity.yml` makes 20,000 random requests with a new seed and sends them to both. It
  also runs for pull requests that change this folder, and can be started by hand on the Actions page.

## To add a request

Add a line to a file in `golden/`, with a `name` and a `query`, `variables` and a `viewer`. It can also have:

| Name | Meaning |
|---|---|
| `operationName` | which operation of the document |
| `schema` | `PUBLIC` for the schema with only the public scope |
| `runs_again` | whether selective resolvers give only what they are asked for. Viaduct then runs them again if something needs more, and CortenQL asks for everything at once |
| `defer` | whether `@defer` sends its parts later |

Then let Viaduct answer. This needs Java 17 or later, and Viaduct in `.port/upstream` or `$UPSTREAM`, at the commit that
[NOTICE](../../NOTICE) names:

```sh
conformance/parity/kotlin/answer.sh conformance/parity/golden/values.jsonl
cargo test -p cortenql_parity
```

The script replaces the answers in the file. Never change an answer by hand.

## Random requests

The same as every Monday, with a seed of your choice:

```sh
PARITY_REQUESTS=/tmp/parity.jsonl PARITY_SEED=1 PARITY_COUNT=5000 cargo test -p cortenql_parity --test viaduct
conformance/parity/kotlin/answer.sh /tmp/parity.jsonl
PARITY_ANSWERS=/tmp/parity.jsonl cargo test -p cortenql_parity --test viaduct -- --nocapture
```

If an answer is different, first ask Viaduct again a few times: it may depend on time. Then decide by the specification
and by the code of Viaduct who is right. Fix CortenQL, and add the smallest request that shows it to `golden/`.

## What may differ

`src/compare.rs` decides when two answers are the same. It ignores what depends on time, how a number is written (`1.50`
and `1.5`), the names of packages and of the product. A few differences are known, and the test counts them. An error of
CortenQL is only a known difference if the request has the mistake that the error names, since CortenQL could be wrong
about it:

- **Some nulls in variables**: Viaduct gives no response at all, or loses more than the field. CortenQL answers with an
  error for the field.
- **Variables of another type**, such as a number for a `String`: Viaduct converts them. CortenQL refuses the request, as
  the specification says.
- **Fragments that contain themselves**: Viaduct gives no response, since its stack overflows. CortenQL answers with the
  validation error.
- **A wrong ID in `nodes`**: CortenQL gives null and an error at its place in the list. Viaduct fails the whole list, and
  with it the answer. This counts only if both have the same error, at the list and at an item of it.
- **A global ID of another type**, where the field expects an author: CortenQL refuses it. Viaduct gives it to the
  resolver, which fails in some other way or answers with the wrong object.
- **Mutations of a resolver after a failed one**: in `ctx.mutation`, CortenQL runs none after a failure of one whose type is
  non-null. Viaduct runs them. This counts only for `pipeline`, whose first mutation fails for 13.
- **A field that a check requires and a resolver left out**: CortenQL denies access with an error. In Viaduct the check
  reads null. This counts only for `failItems`, which gives a review without its rating.
- **A node that is read again after a mutation**: CortenQL loads it again in the same request, since the mutation can have
  changed it. Viaduct answers with what it loaded before. The log of a request with mutations has each node once.
- **A reference to a root field with nothing selected in it**: Viaduct refuses it, CortenQL does not.
- **A null in `@skip` or `@include`**: CortenQL takes it for false. Viaduct gives no response, or `data: null` without an
  error that says why, if it runs a selective resolver of a list again.
- **A null of a variable where the schema has no nulls**: CortenQL has an error for the field. Viaduct has other words for
  one in a list, and if selective resolvers run again there, it can give null for a whole node without any error.
- **Dates and times**: CortenQL reads them by RFC 3339, Viaduct as Java does. This counts only if the request has a text that
  RFC 3339 does not allow, or a number.
- **Selective resolvers that run again in Viaduct**: it sometimes fails with "Parent job is Completed". The same request can
  succeed the next time.

These requests are not made, since the answer of Viaduct depends on time or is known to be wrong: two renaming mutations in
one request, selective resolvers that run again in mutations, and a viewer for whom a checker crashes in a subquery.
