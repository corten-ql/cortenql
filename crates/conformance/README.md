# viaduct_conformance

Compares the engine with oracles on generated requests. [The design](../../docs/test-system-design.md) has the whole plan; this is milestone 1 of it. The package is not published.

A *case* is data: a schema, a world of objects, how resolvers behave, a document and its variables. `viaduct_conformance_model` generates cases, shrinks them, and has oracle A, an executor written from the GraphQL specification. It does not know the engine. This crate builds a real engine from a case, runs it, and compares data, errors, resolver calls and the order of mutations.

```text
cargo test -p viaduct_conformance                             # the corpus and a fixed set of cases
CONFORMANCE_SEED=7 CONFORMANCE_CASES=20000 \
    cargo test -p viaduct_conformance --test spec             # a larger search, with other cases
CONFORMANCE_CASE=002-argument.json \
    cargo test -p viaduct_conformance --test spec replay -- --nocapture
python3 crates/conformance/canaries/run.py                    # does the suite notice bugs?
```

The seed is fixed unless it is set, so that a run of CI only fails because of a change.

## When a property fails

The smallest case that still fails is now in `corpus/`, and the output has the command that replays it. From then on every run replays it first.

1. Decide whether the engine or the oracle is wrong, by the specification and by upstream.
2. If it is the oracle, fix it and keep the case.
3. If it is the engine, give the case a good name, describe the problem in `findings/NNN-title.md` and list it in `findings/known.toml`. Runs then report it and go on. When the engine is fixed, the run says so, and the entry is removed. The case stays.

Do not change an oracle, the comparison or a generator to make a failure disappear. If a finding keeps hiding others, its entry in `known.toml` can exclude a feature from generation. The features that can be excluded are in `EXCLUDABLE` of the generator.

## Canaries

Each patch in `canaries/` adds one plausible bug. `run.py` applies them one by one to a copy of the repository and requires that a generated case notices. If a change of the engine makes a patch stale, make the same mistake again in the new code.

## Coverage

Each property in `tests/spec.rs` names the features that its cases must have exercised, with a percentage. Run with `--nocapture` to see all counts.
