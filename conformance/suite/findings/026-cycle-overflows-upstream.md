# 026: A cycle of fragments can overflow the stack of the Kotlin engine

Oracle: the Kotlin engine, see `mistake-75` in `golden/engine.jsonl`. Found by `tests/jvm_golden.rs`.

A document with a fragment that contains itself. The Kotlin engine ends with a `StackOverflowError` and no response. The port gives `Validation error (FragmentCycle@[F0]) : Fragment cycles not allowed`, which is right, and which the Kotlin engine gives for other cycles too.

Nothing has to be done in the port. It is listed so that the comparison knows about it.
