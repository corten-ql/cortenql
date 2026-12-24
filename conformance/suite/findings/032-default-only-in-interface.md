# 032: A request never ends if a required field has a default in the interface, but not in the object type

Oracle: the engine has to answer. Found by `selective` in `tests/cortenql.rs`, though no resolver of the smallest case is selective.

## Case

[`corpus/032-default-only-in-interface.json`](../corpus/032-default-only-in-interface.json). `Obj1.i00` is a list of the interface `Face1`. A resolver requires `i00 { i10 }`. The argument `a2` of `i10` has the default `[]` in `Face1`, and none in `Obj1`, which is valid.

| | |
| --- | --- |
| Expected | `{"q0": {"i00": [{"i12": null}]}}` |
| Actual | No answer. The resolver that requires `i00 { i10 }` waits forever, and the request with it. |

## Upstream

`core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/SyncEngineObjectDataFactory.kt`, `oerKey`: it asks for the arguments with `engineSelection.typeCondition`, the type that the selection is written on, so it gets the defaults of the interface. The engine has stored the result under the arguments of the object type. By reading, upstream waits as well; this was not run on the JVM.

## Probable cause

Ported faithfully: `crates/engine/src/runtime/object_data/sync.rs`, `Reader::read_object`.

## Effect on generation

Nothing is left out.

## Fixed, as a difference on purpose

`read_object` asks for the arguments with the type of the object, as the engine does when it runs the field. `docs/differences-from-upstream.md` has it too.
