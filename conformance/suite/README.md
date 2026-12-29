# cortenql_conformance

Compares the engine with oracles on generated requests. The package is not published.

A *case* is data: a schema, a world of objects, how resolvers behave, a document and its variables. `cortenql_conformance_model` generates cases, shrinks them, and has oracle A, an executor written from the GraphQL specification. It does not know the engine. This crate builds a real engine from a case, runs it, and compares data, errors, resolver calls and the order of mutations.

Three rules hold it together:

- **The oracles share no code with the engine.** Otherwise a mistake could be in both, and nobody would notice.
- **Resolvers are witnesses.** A generated resolver computes its value from what the engine gave it. If that is the wrong object or variable, the response changes.
- **The tests are tested too.** Each property must show that its cases used the features it is about, and the canaries below are bugs that it has to find.

Two of the oracles have a letter. A is the executor from the specification, and D is the Kotlin engine, whose answers are recorded in `golden/`.

```text
cargo test -p cortenql_conformance                             # the corpus and a fixed set of cases
CONFORMANCE_SEED=7 CONFORMANCE_CASES=20000 \
    cargo test --release -p cortenql_conformance               # a larger search, with other cases
CONFORMANCE_CASE=002-argument.json \
    cargo test -p cortenql_conformance --test spec replay -- --nocapture
python3 conformance/suite/canaries/run.py                     # does the suite notice bugs?
```

The seed is fixed unless it is set, so that a run of CI only fails because of a change.

## The tests

| File | What | Oracle |
| --- | --- | --- |
| `spec.rs` | whole requests, on curated and random schemas, and subscriptions with the response to each event | A: the executor of `cortenql_conformance_model` |
| `cortenql.rs` | required selections, nodes, batches, checkers, subqueries, references and selective resolvers; mistakes that must stop the start | A, which knows these rules too |
| `service.rs` | one engine for many requests: at once, on several threads, given up halfway, with `@defer`, and what is left afterwards | A, and the answer of a second engine |
| `jvm_golden.rs` | 400 requests, 147 of them invalid: the whole response, with messages (except for how they write a value), places and order | D: the Kotlin engine, see `golden/` |
| `hostile.rs` | deep and large requests, each in a process of its own with a stack of 2 MiB | that there is an answer |
| `coercion.rs` | variables as a function, also what no resolver gets to see | A |
| `validation.rs` | documents with one mutation each, and the limits of depth and errors | `apollo-compiler`, with rules for `@oneOf` and CortenQL's scalars |
| `scalars.rs`, `codecs.rs` | scalars, global IDs and cursors | graphql-java and the JDK, see `golden/` |
| `schemas.rs` | SDL that is printed and read again, `@scope` and clients with scopes, introspection, mistakes in schemas | the model, `apollo-compiler` for introspection, and graphql-java for defaults |

Every request of every property must also end without a panic, within a bound of virtual time and polls, and without leaving a task, a running call or its context behind.

A resolver only knows its arguments and what it requires, so one that requires nothing gives the value of the first object of its type. What others read decides their result, so a wrong value there changes the response.

## When a property fails

The smallest case that still fails is now in `corpus/`, and the output has the command that replays it. From then on every run replays it first.

1. Decide whether the engine or the oracle is wrong, by the specification and by upstream.
2. If it is the oracle, fix it and keep the case.
3. If it is the engine, give the case a good name, describe the problem in `findings/NNN-title.md` and list it in `findings/known.toml`. Runs then report it and go on. When the engine is fixed, the run says so, and the entry is removed. The case stays.

Do not change an oracle, the comparison or a generator to make a failure disappear. If a finding keeps hiding others, its entry in `known.toml` can exclude a feature from generation. The features that can be excluded are in `EXCLUDABLE` of the generator.

A test without stored cases names what is different in `examples` of `known.toml`, and fails for anything else.

## Fuzzing

`fuzz/` has targets for `cargo fuzz`: `document`, `variables`, `global_id`, `cursor` and `schema`. It is a workspace of its own, since it needs a nightly toolchain:

```text
cd conformance/suite && cargo +nightly fuzz run document -- -max_total_time=600
```

A stable toolchain works too if `RUSTC_BOOTSTRAP=1` is set.

## Canaries

Each patch in `canaries/` adds one plausible bug. `run.py` applies them one by one to a copy of the repository and requires that a test notices. If a change of the engine makes a patch stale, make the same mistake again in the new code. CI finds that in the pull request, with `run.py --only-apply`, which takes a second.

## Coverage

Each property in `tests/spec.rs` names the features that its cases must have exercised, with a percentage. Run with `--nocapture` to see all counts. On 2026-12-20 the tests of this package alone ran 73% of the lines of `cortenql_engine` and 93%, 91% and 98% of `validation.rs`, `scalars.rs` and `values_resolver.rs`. What they never run in the engine is mostly instrumentation, the start with the modules of a service, and the builders of selections.

## Every night

`.github/workflows/conformance.yml` searches with a new seed, applies all canaries, fuzzes, and runs mutation testing on validation, scalars and coercion. It can also be started by hand. On 2026-12-20 the tests caught 329 of the 364 mutants that compile. Of the 35 others, 15 are in code for subscriptions, which CortenQL did not have then, and most of the rest change nothing that a client can see.

## What was left out

- The order in which the next field of a mutation starts after work that nobody needs (finding 012), variable names that a resolver and its checker share (013) and what is left when the runtime stops during a request (025) have no test. The findings describe how to see them.
- Arguments of resolvers that come from `@parent` are not generated.
- The data of a case does not change between the events of a subscription, only the value of its field. That each event loads its objects again is visible in the calls. That a checker can refuse a later event is tested in `crates/engine`.
- Relations between rewritten documents, such as a fragment in place of its fields, have no tests of their own. Oracle A decides both documents already.
- The public API of `cortenql` is not covered here, but in `crates/cortenql/tests`.
- Miri, loom and the thread sanitizer do not run.
