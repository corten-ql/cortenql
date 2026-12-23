# Parity with Viaduct

The same app twice: in Rust on CortenQL (`src/`) and in Kotlin on the real Viaduct (`kotlin/`). Both have the schema in
`schema/` and resolvers with the same names that do the same. A request to both must give the same answer, and call the
same resolvers.

The tests in [`conformance/suite`](../suite/README.md) compare the engine with the specification. This compares everything
above it too, as an app uses it: resolvers, fragments, variables, global IDs, scopes and access checkers.

## How it is tested

- **For every pull request**, `cargo test` sends the requests in `golden/` to CortenQL and compares with the answers that
  Viaduct gave. This takes seconds and needs no Java.

## To add a request

Add a line to a file in `golden/`, with a `name` and a `query`, `variables` and a `viewer`. It can also have:

| Name | Meaning |
|---|---|
| `operationName` | which operation of the document |
| `schema` | `PUBLIC` for the schema with only the public scope |
| `runs_again` | whether selective resolvers give only what is selected, and run again if something needs more |

Then let Viaduct answer. This needs Java 17 or later, and Viaduct in `.port/upstream` or `$UPSTREAM`, at the commit that
[NOTICE](../../NOTICE) names:

```sh
conformance/parity/kotlin/answer.sh conformance/parity/golden/values.jsonl
cargo test -p cortenql_parity
```

The script replaces the answers in the file. Never change an answer by hand.

## What may differ

`src/compare.rs` decides when two answers are the same. It ignores what depends on time, how a number is written (`1.50`
and `1.5`), the names of packages and of the product. A few differences are known, and the test counts them:

- **Some nulls in variables**: Viaduct gives no response at all, or loses more than the field. CortenQL answers with an
  error for the field.
- **Fragments that contain themselves**: Viaduct gives no response, since its stack overflows. CortenQL answers with the
  validation error.
- **A global ID of another type**, where the field expects an author: both refuse it, with other words.
- **A reference to a root field with nothing selected in it**: Viaduct refuses it, CortenQL does not.
