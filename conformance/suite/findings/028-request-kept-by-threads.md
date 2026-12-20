# 028: On several threads, some requests with a failing field are never freed

Oracle: nothing has the context of a request once it has been answered. Found by `many_requests` in `tests/service.rs`.

## Case

[`corpus/threads/028-failing-field.json`](../corpus/threads/028-failing-field.json), which `requests_are_freed` sends on three threads:

```graphql
type Query { foo: Foo }
type Foo { a: [Bar] c: [Bar]! d: [Bar!]! }
type Bar { x: Int! }
```

The query is `{ foo { a { x } c { x } d { x } } }`, without node resolvers, checkers or requirements. `d` fails, `c` gives up its thread twice, and `x` takes 1 ms. Still in memory 3 seconds after the last of 100,000 requests on 3 threads:

| Change | Kept |
| --- | --- |
| None | 7,977 |
| `d` does not fail | 0 |
| Without `a` | 0 |
| Without `c` | 0 |

Requests that a checker denies are kept too: about 4% with a node resolver and a batching resolver that requires another field. With one thread and 200,000 of those requests, none was kept.

The responses are right. Each such request stays in memory until the process ends, so a server grows with every failure of this kind.

Upstream was not checked. The JVM frees cycles by itself, so this kind of leak should not exist there.

## Probable cause

Not found. It needs several threads and an answer that is settled while other fields still run, so a race with the end of the request is likely. `RequestState::release` in `crates/engine/src/runtime/execution/context.rs` clears results and data loaders once. Something that is stored after that, or that `ObjectEngineResult::clear` does not reach because it is not complete, would keep the request.

It is not the order in which a task of `RequestScope::start` drops its count and its future: with the other order as many of the denied requests are kept.

## Effect on generation

Nothing is left out. With several threads, the check that a request is freed is skipped, apart from the case above. With one thread it is always made.

## Fixed

There were three causes, and none of them was the order of the end. All are references in a circle, which the garbage collector frees upstream:

- `completable_deferred` in `deferred_extensions.rs` gave a deferred no owner if the request was already cancelled. Nothing settled it then, and the callbacks that waited for it and cancel each other kept the parameters of the fields. This was the stored case. Such a deferred is now cancelled at once.
- `RequestState::release` reached results only from the root. An object whose field was cancelled while work on the object ran is not there. Now every object is registered (`RequestState::add_result`).
- Two objects can share a node reference, since a loader gives both the same value. If one of them was reached from a field of the other, the data of the reference has a context below an object whose source is the reference. Now the request also clears every reference that it resolved (`RequestState::add_reference`), which replaces `Mat::clear` of finding 023.

Afterwards none of 100,000 answered and 69,000 given up requests on 3 threads was kept. Nothing is excluded any more.
