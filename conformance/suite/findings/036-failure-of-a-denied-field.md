# 036: A client without access to a field reads why the field failed

Oracle: D, the Kotlin engine. Found by a security review on 2026-12-24.

## Case

`{ aa }`, where the resolver of `aa` fails and its checker denies access. `015-denied-missing-node.json` has the same for a node that cannot be loaded.

| | |
| --- | --- |
| Kotlin engine | The error is that of the resolver, such as `row 5 not found`. |
| CortenQL | The error is that of the checker. |

## Decision

This is a deliberate difference. The message of a resolver can say what a client without access must not know, such as which rows exist. The model says the same as CortenQL. The failure still goes to the error reporter.

The checker of a type does not count if the object turns out to be null, as in the Kotlin engine. That of a field does, also then.
