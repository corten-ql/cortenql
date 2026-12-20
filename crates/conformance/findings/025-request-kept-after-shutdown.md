# 025: A request may never be freed if the runtime stops while it runs

Oracle: the context of the request, which something still has. Found by `many_requests` in `tests/service.rs`.

## Case

```graphql
type Query { z: [Int] }
type Mutation { z: [Int] }
mutation { z }
```

The resolver of `Mutation.z` runs a subquery for `Query.z`, whose resolver sleeps. The request runs as a task of a Tokio runtime, and the runtime is dropped before the sleep is over.

| | |
| --- | --- |
| Expected | Everything of the request is dropped with the runtime. |
| Actual | Now and then something still has the context of the request. The same case is freed most of the time. |

This only matters to a process that goes on after it has dropped a runtime, such as one with a runtime for each test. A request that is dropped while its runtime goes on is always freed.

## Probable cause

The results of a request refer to each other in a circle, and the code at the end of the request clears them. Tokio drops the tasks of a runtime in any order, and that code does not run in all of them. This was not examined further.

## Effect on generation

Nothing is left out. It depends on chance, so no test checks it and it is not in `known.toml`. The test only checks that the runtime can be stopped.
