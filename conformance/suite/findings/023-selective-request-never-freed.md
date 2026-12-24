# 023: A request with a selective resolver is never freed

Oracle: the request context, which must have no other owner after the answer. Found by `many_requests` in `tests/service.rs`. `requests_are_freed` there shows it.

## Case

`{ i { s } }`, where `i` gives a node with a selective resolver, and the object that it loads has its `EngineExecutionContext`. The answer is right. It happens as soon as a plain field is read from what the selective resolver returned. A request that only selects `id` or `__typename` of the node is freed.

| | |
| --- | --- |
| Expected | After the answer nothing of the request is left. This holds for resolvers that are not selective. |
| Actual | The context of the request, all its results and everything that the resolver returned stay in memory. No task is running. |

Every such request leaks, so a service with selective resolvers grows until it runs out of memory.

## Upstream

On the JVM this is no leak, since the garbage collector frees cycles. **Only the port has the problem.**

## Probable cause

`crates/engine/src/runtime/execution/context.rs`, `RequestState::release`, breaks the cycles of a request on purpose, "if a resolver returned something that has its context". It calls `ObjectEngineResult::clear` in `object_engine_result.rs`, which forgets the cells of the objects, but not their `mat_source`. Its ledger (`mat/ledger_impl.rs`, `State::results`) has what the selective resolver returned. The cycle is: object, `mat_source`, ledger, returned data, context, execution parameters, object.

## Fixed

The cause was the probable one, and a second cycle next to it: a node reference keeps what its resolver returned, the context of that has the execution parameters of the node, and their source is the reference. `ObjectEngineResult::clear` now also clears the ledger of the object (`MatLedger::clear`), and `RequestState::release` the reference (`LazyEngineObjectData::clear`), so the end of the request breaks these cycles like the others. Nothing is excluded any more: the runtime looks for this leak after every request, and `requests_are_freed` still has the case.

## The code is gone

A selective resolver is not called a second time any more: it is told everything that is needed of its object before the first call (`crates/engine/src/runtime/execution/needed_fields.rs`). So an object has no ledger that could keep the request, and `MatLedger::clear` is gone. The test stays.
