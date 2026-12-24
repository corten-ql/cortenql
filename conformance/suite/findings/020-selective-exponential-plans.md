# 020: A short query can keep the engine busy without end if a resolver is selective

Oracle: the bound on real time in `src/runtime.rs`. Found by `selective` in `tests/cortenql.rs` with `CONFORMANCE_SEED=1 CONFORMANCE_CASES=60000`.

## Case

`Query.n` is a list of nodes with a selective resolver. `O` refers to itself with `next`. The resolver of `O.x` requires `next { next { leaf } }`. A client selects `next` twice at each level, which is valid and means the same as once:

```graphql
{ n { o {
  x
  next { x next { x … } next { x … } }
  next { x next { x … } next { x … } }
} } }
```

| Levels | Times that `next` is selected per level | Time |
| --- | --- | --- |
| 4 | 1 | below 10 ms |
| 4 | 3 | 420 ms |
| 5 | 2 | 230 ms |
| 6 | 2 | more than 20 s |
| 8 | 2, resolver not selective | 10 ms |

The thread is blocked for that time, so no timeout of the request can end it. With fragments the query is even shorter. A client alone can do this: it is enough that the schema has such a resolver.

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/MatParameters.kt`, `wrappedIn`: each occurrence of a field gets the whole selection set again, instead of one occurrence with it. The copies multiply at each level, and again with each run of the resolver, since the next plan is made from this one. By reading, upstream behaves the same; this was not run on the JVM.

## Probable cause

Ported faithfully: `crates/engine/src/runtime/mat/parameters.rs`, `wrapped_in`.

## Effect on generation

A case that hangs cannot be in the corpus, so this is not in `known.toml`. If a field would be there more than 8 times, `gen/exclusion.rs` made no resolver selective.

## The code is gone

A selective resolver is not called a second time any more: it is told everything that is needed of its object before the first call (`crates/engine/src/runtime/execution/needed_fields.rs`). All places that select a field share one entry there, so repeating a field adds nothing. The generator makes such cases again.
