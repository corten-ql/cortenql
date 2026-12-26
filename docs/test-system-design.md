# Conformance test system: design

Status: the plan of 19 December 2026, kept because the tests refer to its sections. It is not updated. The suite is smaller than this plan, and `conformance/suite/README.md` says what it has.

The goal is to find out whether the Rust engine behaves like Airbnb Viaduct at the commit in `NOTICE`, and whether it has faults that only Rust can have (panics, hangs, leaks, stack overflow, scheduling races). The system generates schemas, resolvers, checkers and operations, runs them through the real engine, and compares the result with oracles that share no code with the engine.

## 1. What the review found

These facts shape the design. Check them again before relying on them; file paths are relative to the repository root.

1. **The port is not uniformly mechanical.** Tenant-facing classes follow upstream closely, but everything that upstream gets from the JVM ecosystem was written by hand:
   - `crates/graphql/src/validation.rs` (1365 lines) re-implements graphql-java's `Validator`.
   - `crates/graphql/src/scalars.rs` and `values_resolver.rs` re-implement literal and variable coercion.
   - `crates/engine/src/runtime/execution/` re-implements what upstream delegates to graphql-java (field collection, completion, null propagation, introspection).
   - `crates/engine/src/dataloader/next_tick_dispatcher.rs` runs a request as one Tokio task, where upstream counts what runs on several threads. `Value::Pending` holds a shared future instead of a `Deferred`, and a `CancellationToken` and a `TaskTracker` of Tokio replace `Job`.
   - Cancellation is "drop the future" (`docs/differences-from-upstream.md`), which has no upstream counterpart.

   These are where bugs are most likely, and where a line-by-line comparison with Kotlin cannot find them.
2. **Existing tests are ported examples.** `cargo test --workspace --locked` on 2026-12-19: 1404 passed, 0 failed, 39 ignored. Nearly all are hand-written cases translated from upstream. They prove the cases upstream thought of, so a green run says little about the hand-written parts above.
3. **There is one randomized test**, `crates/engine/src/runtime/tests/arbitrary_conformance_test.rs`. It has a fixed schema of 7 types, a hand-rolled LCG, no shrinking, plain data fetchers only (no resolvers with required selections, no checkers, no nodes, no batching, no `@defer`), `String` as the only scalar, and no input types. Its reference executor is the right idea and is the seed of oracle A below.
4. **Upstream's generators were deliberately not ported** (`viaduct.arbitrary.*`, listed under "Not ported"). Upstream's `ArbitraryConformanceTest` compares against graphql-java on random schemas; nothing here does the same.
5. **Rust-specific surface in non-test engine code:** no `unsafe`; about 70 `unwrap`/`expect`, 6 `panic!`/`unreachable!`, about 220 index expressions; 84 uses of `std::sync::Mutex`; 2 `tokio::spawn`; 9 `Weak`/`downgrade` sites (so there are `Arc` graphs that would otherwise be cycles); 44 identity comparisons (`Arc::ptr_eq`, `as_ptr`); recursion in validation with a depth limit of 610 and no equivalent limit visible for execution or for values. `loom` is in `Cargo.lock` only as a transitive dependency. No proptest, fuzzing, Miri or mutation testing is set up.
6. **The engine can be driven from outside its crate.** `crates/engine/src/wiring/tests/harness.rs` builds a whole engine from closures using only `cortenql_engine::{api, runtime, wiring}` items that are `pub`. A separate test crate can do the same.
7. **The original is available as an oracle.** `.port/upstream` has the Kotlin sources at the pinned commit, JDK 21 is installed, and a Gradle cache exists. `.port/` is git-ignored, so anything that depends on it must be optional in CI.
8. **Toolchain:** `cargo` is not on the Windows `PATH`; it is in WSL (`Ubuntu-24.04`, stable and 1.89). Miri needs a nightly toolchain, which is not installed.

### What upstream already worked out

Read these before implementing; they are the closest prior art and are in `.port/upstream`.

| Upstream | What to take from it |
| --- | --- |
| `core/shared/arbitrary` (`configs.kt`, `GraphQLRuntimeWirings.kt`, `CheckedArb.kt`) | the list of generator knobs; data that is a function of `seed xor hash(arguments, subselection keys, path)` so that any engine in any order produces the same values; "smallest failing sample" as a fallback when structural shrinking is hard |
| `core/engine/runtime/src/test/.../Conformer.kt` | the checks: data equal and equally ordered; errors sorted then compared on message, path, locations, extensions; one fetch per path |
| `.../NullBubblingConformanceTest.kt` | two cases are disabled because upstream itself fails them (serial mutation bubbling, random resolver exceptions). A difference from the specification can therefore be faithful to upstream; oracle D decides |
| `core/engine/runtime2/impldocs/testing/strategy.md`, `property-tests.md`, `correctness/claims.md` | the design of the newest upstream property system. Engine 2 is not ported, but its oracle is engine-independent |
| `runtime2/.../correctresolution/` (`ConformsToResolvers.kt`, `ResolverInputReplay.kt`) | the oracle re-derives every value by running the deterministic resolver on inputs rebuilt from the result, and never trusts recorded outputs. Oracle B does the same |
| `runtime2/.../contract/` (`ResolverPropertyCoverage`, `CheckerPropertyCoverage`) | coverage needs both "generated" and "activated" evidence: a feature that is in the case but never ran counts as missing. Reuse the signature names |
| `runtime2/.../arbitrary/AGENTS.md` | when a generator is narrowed, make the same random draws and discard, so stored seeds keep their meaning |
| `runtime2/impldocs/integration/feature-tests.md` | the list of intentional differences between upstream's two engines; do not report these as bugs of the port without checking which engine the port follows (the older `runtime`) |

## 2. Principles

1. **A case is data.** Schema, world, resolver behaviours, checker behaviours, operation, variables, engine configuration and schedule seed are one serializable value (`Case`). No closures in a case. This is what makes shrinking, a regression corpus, and replay on the JVM possible.
2. **Oracles share no code with the engine.** The model crate must not depend on any `cortenql_*` crate. `check_boundaries.py` enforces it.
3. **Several weak oracles instead of one strong one.** A reference executor for what the GraphQL specification defines; a model for what Viaduct adds; metamorphic relations where no model exists; the Kotlin engine where exact messages and ordering matter.
4. **Resolvers are witnesses.** A generated resolver computes its value from everything the engine gave it. If the engine gives it the wrong parent, a stale object, the wrong variable or another item's selections, the response changes and the oracle notices. Resolvers also record what they saw.
5. **Generators must prove they are interesting.** Every property asserts minimum counts of the features it exercised, as the existing test does in its last line.
6. **The suite is tested too.** Seeded engine bugs and mutation testing decide whether the suite is good enough, not the number of tests.
7. **A failing property is a finding, not something to make green.** See section 10.

## 3. Layout

```text
conformance/
  model/                    package cortenql_conformance_model, publish = false
    src/
      case.rs               Case and its parts, serde
      gen/                  proptest strategies: schema, world, behaviours, operation, variables, config
      reference/            oracle A: specification executor
      viaduct_model/        oracle B: required selections, nodes, checkers, batching expectations
      rewrite/              metamorphic rewrites of operations and cases
      normalize.rs          comparison of responses and errors
      coverage.rs           feature counters
  suite/                    package cortenql_conformance, publish = false
    src/
      adapter.rs            Case -> engine (FieldResolverExecutor, NodeResolverExecutor, CheckerExecutor)
      observe.rs            the journal that witnesses write
      runtime.rs            deterministic and adversarial schedulers, cancellation, leak probes
    tests/
      spec.rs  cortenql.rs  metamorphic.rs  robustness.rs  validation.rs  scopes.rs  defer.rs  jvm_golden.rs  facade.rs
    corpus/                 regression cases, JSON, one file per finding
    golden/                 results recorded from the Kotlin engine
    canaries/               patches that each insert one bug into the engine
    findings/               one Markdown file per confirmed difference
    fuzz/                   cargo-fuzz targets
tools/jvm-oracle/           Kotlin test source and a script that copies it into .port/upstream and runs it
```

`cortenql_conformance_model` depends on `apollo-compiler`, `serde`, `serde_json`, `proptest` and nothing from this workspace. `cortenql_conformance` depends on the model, `cortenql_engine`, `cortenql_graphql`, `cortenql_errors`, and for `facade.rs` on `cortenql`. Add both to the table in `docs/architecture.md` and to `check_boundaries.py`.

Use `proptest` (shrinking of composed strategies, `proptest-regressions` files, `ProptestConfig` from the environment). Use `cargo-fuzz` only for byte-level targets in section 8.

## 4. The case

```rust
pub struct Case {
    pub schema: SchemaSpec,          // typed model; prints SDL. Never raw text, so it can shrink.
    pub world: World,                // the truth about data
    pub resolvers: Vec<ResolverSpec>,
    pub nodes: Vec<NodeResolverSpec>,
    pub checkers: Vec<CheckerSpec>,  // keyed by "Type.field" or "Type"
    pub operation: OperationSpec,    // typed model; prints a document
    pub variables: serde_json::Map<String, Value>,
    pub config: ConfigSpec,          // flags of EngineConfiguration, client scope
    pub schedule: ScheduleSpec,      // runtime flavour, seed, yields, cancellation point
}
```

### World

A world is a set of objects with identity: `(type, id) -> { field -> WorldValue }`, plus the root object. `WorldValue` is a scalar, an enum value, null, a reference to an object, or a list of these. It is generated to satisfy the schema, except where a behaviour says otherwise (a null in a non-null position is a behaviour, not a property of the world). Cycles between objects are allowed and wanted.

### Behaviours

A field without a `ResolverSpec` is plain data of its parent object, as in upstream. A `ResolverSpec` has:

| Part | Values |
| --- | --- |
| `coordinate` | `Type.field` |
| `object_selections`, `query_selections` | optional required selection sets, as typed selections; may contain aliases, arguments, fragments, `@skip`/`@include`, and variables |
| `variables` | each from an argument path, from a field of the object or query selections, or a constant |
| `is_batching`, `is_selective` | flags |
| `result` | `World` (the world's value) · `Digest` (a scalar that is a hash of the coordinate, the arguments and the canonical JSON of everything read through the required selections) · `Object { fields }` · `NodeRef` / `NodeRefs` · `RootFieldRef` · `Subquery { selections }` · `Null` · `Fail { class, message }` · `FailItem(n)` for one item of a batch · `FailBatch` |
| `timing` | ready immediately, or after `n` yields, or after `n` ticks of virtual time |
| `per_object` | optional overrides keyed by object id, so that one resolver can succeed for one parent and fail for another |

`Digest` is the important one. Its text is the coordinate, `#`, and the first 8 bytes of a SHA-256 in hexadecimal, so that a wrong one can still be read. A field with `Digest` must be a `String` (or `ID`); its expected value is computable by the model from the world alone, and it changes if the engine delivers any wrong input.

A `CheckerSpec` has required selection sets by key, and a decision: `Allow`, `Deny { message }`, `DenyIf { key, path, equals }` (deny when a value read through the required selections equals a constant), with optional `bypassed_by` directive and the same `timing`. Type checkers are the same with a type name as key.

A `NodeResolverSpec` is per node type: batching, selective, `per_id` results (`World`, `Fail`, `Missing`), timing.

### Generators

Generate in this order, each from the previous: schema, world, behaviours, operation, variables, config, schedule. Every level has size parameters, read from one `GenConfig` so that a property can focus (upstream's `Config` with `SchemaSize`, `FragmentSpreadWeight`, `ResolverExceptionWeight` and so on is the model; reuse its knob names where they exist).

Schemas come from two sources, and every property runs on both:

- **Curated:** the schemas of upstream's `ArbitraryConformanceTest` (field merging on objects, unions, interfaces, overlapping unrelated interfaces, inputs, `@oneOf`, nodes) plus the Star Wars schema of `examples/starwars`. Small, so shrinking is fast.
- **Random:** objects, interfaces (including interfaces implementing interfaces), unions, enums, input objects (recursive, with defaults, `@oneOf`), all built-in scalars and Viaduct's own (`Long`, `BigInteger`, `BigDecimal`, `Date`, `DateTime`, `JSON` and whatever `crates/graphql/src/scalars.rs` defines), lists nested up to three levels with every nullability, `Node` types with `id: ID!`, `@idOf`, `Mutation`, `@scope`, `@connection`/`@edge` types that satisfy `connection_rules.rs`, `@namespaceType`, `@parent`, `@inaccessible`, `@backingData`, `@deprecated`, custom directives with arguments on every location.

Operations are valid by construction: selections are generated against the type at hand, and merged fields are kept compatible. Required features: aliases (including the same alias for the same field with equal arguments in different fragments), arguments as literals and as variables, variable defaults, null and absent variables, named fragments (nested, reused, on object, interface and union types, on types that cannot match), inline fragments with and without type condition, `@skip` and `@include` on every selection kind with literals and variables, both directives on one selection, `__typename` everywhere, several operations in one document with `operationName`, mutations with several root fields, introspection fields mixed with data fields, `node` and `nodes` with global IDs, `@defer` with and without `label` and `if`.

Required selection sets are generated the same way against the object type or `Query`, and the generator must keep the graph of requirements acyclic for valid cases (cyclic ones belong to the startup-validation property in 6.6).

Shrinking order: fewer root fields, shallower selections, fewer fragments, fewer behaviours (replace a resolver by plain data), simpler timing (ready immediately), smaller world, smaller schema. Implement schema shrinking as "remove a type or field and everything that refers to it" so that cases stay valid.

## 5. Oracles

### A. Specification executor

`reference::execute(schema, world_with_behaviours_resolved, operation, variables) -> Response`. A direct transcription of the GraphQL specification (October 2021 plus `@oneOf`): CoerceVariableValues, CollectFields, ExecuteField, CompleteValue, null propagation, serial execution of mutations, response key order. Written for clarity, synchronous, recursive, no caching, no plan. Start from the `Reference` struct of the existing test and extend it; do not read `crates/engine/src/runtime/execution/` while writing it. Upstream differs from the specification in how it turns scalars into text. There the oracle follows upstream, as recorded from graphql-java in `conformance/suite/golden/`.

Introspection is not transcribed. `apollo-compiler` executes introspection itself (`apollo_compiler::introspection`); use that as the oracle for `__schema` and `__type`, against the client schema of the request.

Validation has its own oracle: `apollo_compiler::ExecutableDocument::parse_and_validate`. Compare accept/reject only, not messages. It does not know `@oneOf` and accepts any literal for a custom scalar, so the model has rules for both.

### B. Viaduct model

`viaduct_model::resolve(case) -> World'` turns a case into a world in which every field has its final value or a failure, and oracle A then executes the operation on it. It also produces expectations about the journal. Write the rules below from upstream's documentation (`.port/upstream/docs`) and Kotlin sources, never from the Rust sources. Each rule gets a comment naming the upstream file it comes from. Where upstream is unclear, mark the rule `UNVERIFIED` and exclude the feature from generation until a golden from the JVM (oracle D) settles it.

Rules the model must have, as currently understood from the tests and documents:

1. A resolver sees exactly its required selections on its object and on `Query`, with the variables of the requirement, not of the operation. Excluded selections read as null.
2. A field is resolved once per object and argument set, however many selections and requirements reach it.
3. Requirements can chain. A failed required field fails the resolver that reads it, at that resolver's field.
4. A node reference is resolved by the node resolver of its type; equal references in one request share data; a failed node gives one error at the field that referred to it.
5. A field checker runs with the field; a denied field is null with an error at its path, and its resolver result is hidden. A resolver that requires a denied field fails, unless the checker's error says it is not an error for resolvers (bypass). The selections a checker requires are read without checks. Type checkers apply wherever the type occurs, per list item, and combine with the field check with the type result first. A denied mutation field does not run its resolver.
6. Selective resolvers never change the response. They only change what a resolver is asked for.
7. Batching never changes the response. Items that start in the same tick are one batch; an item can fail alone; a failed batch fails all its items.
8. `@scope`: a client schema shows a subset. An operation that is valid against a client schema gives the same response as against the full schema, except that a fragment on an interface or a union only applies to the objects that the client sees in it; an operation that uses a hidden element fails validation and names it.
9. `@defer`: the initial result merged with all updates equals the response without `@defer`, and every update is delivered once.

### C. Metamorphic relations

Each takes a case, produces a second case, and states how the two responses relate. They need no model, so they also cover features the model does not have yet.

| Rewrite | Relation |
| --- | --- |
| inline every named fragment; or extract selections into named fragments | equal |
| rename aliases consistently | equal after renaming keys and paths |
| wrap selections in `... { }`, `... on T { }` for the static type, `@include(if: true)`, `@skip(if: false)` | equal |
| add `@skip(if: true)` to a selection | equal to the response with that selection removed |
| replace literals by variables with the same value, and the reverse | equal |
| duplicate a selection | equal |
| reorder fields of a query (not of a mutation) | equal up to key order, which follows the new order |
| add an unrelated field | the original response is a projection of the new one, unless null propagation reaches a common ancestor |
| batching on/off; selective on/off | equal |
| every `timing` set to immediate, or to random yields | equal data; equal error set |
| current-thread, multi-thread, and adversarial scheduler | equal data; equal error set |
| first execution versus second execution on the same engine (plan and document caches warm) | equal |
| same operation with other variables on a warm engine | equal to a cold engine with those variables |
| strip `@defer` | equal to the merged incremental result |
| run against full schema versus a client scope where the operation is valid | equal |
| two requests concurrently on one engine | each equal to itself alone |

### D. The Kotlin engine

`tools/jvm-oracle` holds one Kotlin test class that reads cases as JSON from a directory, builds each with upstream's `FeatureTest`/`MockTenantModuleDSL` fixtures by interpreting the same behaviour specs, executes it, and writes `{data, errors (message, path, locations, extensions), journal}` as JSON. A script copies the class into `.port/upstream/core/engine/runtime/src/test/kotlin/`, runs it with Gradle, and copies results to `conformance/suite/golden/`. `tests/jvm_golden.rs` replays every golden and compares everything, including messages and the order of errors, minus the documented differences (parser messages). The test is skipped with a visible notice when `golden/` is empty.

A second, cheaper source of goldens: upstream's own `Arb.viaductExecutionInput` with `arbRuntimeWiring` already generates cases whose data depends only on a seed. Export `(sdl, seed, document, variables, result)` from a Kotlin test and implement the same seeded wiring in the adapter. This needs a bit-exact port of the value generator, so do it only if the interpreter above proves too limited.

Use D for three things: to settle `UNVERIFIED` model rules; to pin error texts, classes, `extensions` and ordering, which A and B do not compare; and as a nightly differential run where freshly generated cases go to both engines. Only cases whose features the Kotlin interpreter supports are exported; the exporter states which were left out and why.

The interpreter on the Kotlin side must be small and obviously right. Its `Digest` must hash the same canonical bytes as the Rust adapter (SHA-256 of canonical JSON with sorted keys; write three fixed vectors into both sides' tests).

### Comparing responses

- `data`: compared as text, so key order counts.
- Errors: compared as a set of `(path, kind)` where kind is one of `resolver`, `checker`, `non-null`, `coercion`, `validation`. Where a null propagates, the engine may stop early; use the rule of the existing test (errors below a nulled ancestor may be missing, but at least one is present). This tolerance is not allowed against D if the Kotlin engine is deterministic there.
- Messages, locations and extensions: compared only against D.
- Journal: compared against B's expectations (section 6.3).

## 6. Properties

Each property is one proptest in `conformance/suite/tests/`, runs on curated and random schemas, and ends by asserting its coverage counters.

### 6.1 Specification conformance (`spec.rs`)
No resolvers with requirements, no checkers; plain data and `World`/`Null`/`Fail` behaviours. Engine response equals oracle A. Sub-properties with focused generators: field merging; fragments and type conditions; `@skip`/`@include`; null propagation through nested lists; variable coercion (every scalar, enums, input objects, `@oneOf`, defaults, null versus absent, list coercion of a single value, out-of-range integers, non-finite floats); result coercion (a resolver returning a value of the wrong kind, an enum value not in the type, an integer outside 32 bits); abstract types whose resolved type is not a possible type; mutations run one after another; introspection.

### 6.2 Validation (`validation.rs`)
Generate valid documents and apply one mutation each (unknown field, wrong argument type, missing required argument, unused or undefined variable or fragment, fragment cycle, conflicting merged fields, a variable in a position it does not fit, a directive in a wrong location, duplicate names, selection on a leaf, missing selection on a composite, type condition that cannot match). `validate_document` and `apollo-compiler` must agree on accept/reject. Every document, valid or not, must return without panic within a time bound. A document the engine accepts must execute without an internal error.

### 6.3 Viaduct semantics (`cortenql.rs`)
Full cases. Engine response equals oracle B then A. And on the journal:

- **Witness:** every resolver call recorded the data it read; it equals what the model says that resolver reads for that object. (This is asserted outside the resolver, after the request, so that a failure cannot be swallowed as a field error.)
- **At most once:** no `(resolver, object, arguments)` is resolved twice, except nodes with a selective resolver that are needed in several places.
- **Necessity:** no resolver runs for a field that is neither selected nor required by something that ran. No resolver runs for a denied mutation field.
- **Batches:** a non-batching resolver always gets one selector. For a batching resolver over the items of one list with immediate timing, there is one batch. Every selector appears in exactly one batch and gets exactly one result.
- **Checkers:** a checker runs at most once per `(coordinate, object, arguments)`; the data it read equals the model's, unchecked.
- **Order:** root fields of a mutation start strictly after the previous one's subtree finished.
- **Instrumentation:** every begun hook has exactly one end; hooks nest; the number of resolver hooks equals the number of resolver calls in the journal.

### 6.4 Metamorphic (`metamorphic.rs`)
The table in 5.C, each row a property.

### 6.5 Incremental delivery (`defer.rs`)
Merge equals non-deferred; each label once; `hasNext` false exactly on the last payload; a failure inside a deferred fragment appears in that fragment's payload and does not null the initial result beyond what the specification says; dropping the stream after any payload leaves nothing running (6.7).

### 6.6 Startup validation (`cortenql.rs`)
Generate invalid modules: a `@resolver` field without resolver, cyclic requirements, requirements that do not validate against the schema, variables with wrong types or paths, selective on a mutation field, a checker requiring an unknown field. Building the engine returns an error, never panics, never succeeds. Building a valid module never fails.

### 6.7 Robustness (`robustness.rs`)
These are the Rust-specific properties. They run on every case from 6.1 and 6.3 and on deliberately hostile ones.

- **No panic.** Install a panic hook that records; any panic on any thread during a request fails the property, even if the engine turned it into a field error. A panicking *resolver* is a separate behaviour (`Fail { class: Panic }`): it must fail its field only.
- **Always answers.** Every request finishes within a bound of virtual time (`tokio::time::pause`) and a bound of polls. A request that neither finishes nor makes progress is a hang; report the journal.
- **No leak.** After the response is dropped: the weak handle to the request state is dead, no task of the request is alive (`tokio::runtime::Handle::metrics().num_alive_tasks()` back to baseline), every `Arc` the adapter handed to the engine for that request has no other owner, and the engine's caches are within their bounds. Check after success, after failure, after cancellation, and after an abandoned `@defer` stream.
- **Cancellation anywhere.** Poll the request future `k` times for random `k`, then drop it. Afterwards: no resolver or checker starts, no batch is dispatched, no leak, and the next request on the same engine gives the right response. For mutations: fields that had finished stay finished, and none starts after the drop.
- **Schedules.** Run the same case on (a) current-thread, (b) multi-thread with 2 and 8 workers, (c) an adversarial executor in `runtime.rs` that picks the next ready task from a seeded generator and injects spurious wake-ups. Responses are equal. Batch composition is equal on (a) and (c) for immediate timing.
- **Depth and size.** Selections nested to the validation limit; lists nested and long (10^5 items); input values nested deeply in literals and in variables; fragments spread widely; thousands of aliases of one field; a required-selection chain hundreds long. Run on a thread with a 2 MiB stack. Expected: a response or a GraphQL error, never a stack overflow or quadratic time. Because a stack overflow aborts the process, run these in a child process and treat an abnormal exit as the failure.
- **Reentrancy and isolation.** 64 requests at once on one engine with different variables and different request contexts; each equals its solo response; no journal entry carries another request's context.
- **Lock discipline.** A clippy configuration for the engine with `await_holding_lock` denied, and a debug-only wrapper used in the conformance build that records if a `std::sync::Mutex` of the engine is held for longer than one poll. Poisoned locks: after a panicking resolver, the next request on the same engine works.
- **Arithmetic.** The suite runs in debug (overflow panics) and in release with `overflow-checks = true`. Generators include `i32::MIN`, `i32::MAX`, `i64` bounds, 2^53 boundaries, huge `BigInteger`/`BigDecimal` text, negative zero, exponents, list indexes at boundaries, `first`/`last`/`offset` of connections at 0 and at the limits.
- **Text.** Names and string values with non-BMP characters, combining marks, escapes, U+0000, very long strings; block strings. Kotlin indexes UTF-16 units and Rust bytes, so compare source locations (line, column) of errors against D for such documents.
- **Order.** Any place that iterates a `HashMap` and affects output is a bug. Run each case twice in different processes (different hash seeds) and compare responses, error order, and SDL printed from the schema.

### 6.8 Pure functions (`fuzz/` and unit properties)
Round trips and differentials for code that has no engine around it: global ID encode/decode; offset cursor codec; scalar parse/serialize; `values_resolver`; scope transformation (the scoped schema is a valid schema, is a subset, and printing then parsing it is stable); SDL print/parse; `key_tree`, `ledger`, `covers`, `plan_filter` of MAT (covers is reflexive and transitive; a plan filtered by what was returned plus what was returned covers the plan). `cargo-fuzz` targets for: document parse + validate, variable coercion from arbitrary JSON, global ID decode, cursor decode, SDL parse + schema build. None may panic.

### 6.9 The public surface (`facade.rs`)
A small number of cases run through `cortenql::compose`, `#[resolver]` and generated types instead of the adapter, using a fixed schema with generated worlds and operations, to cover `cortenql_module` (typed contexts, argument access, connections and pagination helpers, global IDs). Random schemas cannot go here because the macros run at compile time.

## 7. Tools outside the properties

| Tool | Use | When |
| --- | --- | --- |
| Miri (nightly) | unit tests of `dataloader`, `object_data`, `cell`, `work_graph`, and 50 fixed cases on a current-thread runtime | nightly CI |
| loom or shuttle | models of the primitives only: `object_data` first-writer-wins | nightly CI |
| ThreadSanitizer | `robustness.rs` with multi-thread runtime | nightly CI |
| cargo-llvm-cov | line coverage of `cortenql_engine` and `cortenql_graphql` by the conformance suite alone; report uncovered functions | each milestone |
| cargo-mutants | section 9 | each milestone |
| cargo-fuzz | 6.8 targets, 10 minutes each | nightly CI |

## 8. Running it

- `cargo test -p cortenql_conformance` runs every property with 64 cases: under two minutes, part of the normal CI job.
- `CONFORMANCE_CASES=20000` and `CONFORMANCE_SEED=…` scale and reproduce. A nightly job runs the large count, the tools of section 7, and D when `.port/upstream` is present.
- Every failure prints the seed, writes the shrunk case to `corpus/` as JSON, and prints the command that replays it. `corpus/` is replayed first in every run.
- Commit `proptest-regressions`.

## 9. Is the suite good enough?

Three gates, in this order.

1. **Coverage counters.** Each property fails if its cases did not include enough of each feature it claims (for example: at least N cases where a checker denied a field that a resolver requires). A feature counts only if it was generated *and* the journal shows it ran, as upstream requires. The list of counters is the list of features in section 4 plus upstream's `CheckerPropertyCoverage` signatures.
2. **Canaries.** `canaries/` has at least 40 patches, each a single plausible translation mistake in the engine or `cortenql_graphql`: an off-by-one in a list index, `<` for `<=`, a swapped argument, object selections read where query selections are meant, a check skipped for list items, type and field checker results combined in the wrong order, a variable taken from the operation instead of the requirement, a cache key that omits arguments or the client schema, a `HashMap` where order matters, a missing wake, a `Weak` that is an `Arc`, a lock held across an await, `@skip` and `@include` evaluated as or instead of and, null propagation stopping one level early, UTF-8 length for UTF-16 length, wrapping for checked arithmetic. A script applies each patch, runs the suite with the default case count, and requires a failure. A canary that survives means a generator or property is missing. Canaries are written by someone other than the author of the properties where possible, and are added whenever a real bug is found by other means.
3. **Mutation testing.** `cargo mutants -p cortenql_engine -p cortenql_graphql` with the conformance suite and the existing tests. Record the score per module; investigate surviving mutants in `runtime::execution`, `runtime::resolvers`, `runtime::select`, `runtime::query_plan`, `runtime::incremental`, `dataloader`, `validation`, `scalars`, `values_resolver`. A surviving mutant is either an equivalent mutant (say why) or a missing property.

## 10. Rules for the implementer

1. Do not change anything under `crates/*/src` except: adding the two crates, and `pub` visibility or a `cfg`-gated probe that section 6.7 needs, each listed in the pull request. Fixing the engine is separate work.
2. When a property fails, shrink it, save the case in `corpus/`, write `findings/NNN-title.md` (the case, the expected and actual responses, which oracle says so, the upstream file that defines the behaviour, a guess at the cause), and mark that corpus case as a known failure in `findings/known.toml` so that the run reports it and continues. Never loosen an oracle, a comparison or a generator to make a failure disappear. Excluding a feature from generation is allowed only with a `findings` entry that says so.
3. If the engine and an oracle disagree, the oracle may be the one that is wrong. Decide by reading upstream, or by D. Record which it was.
4. The model crate must not import `cortenql_*`, and the reference executor and the model are written without reading the corresponding Rust engine code.
5. No `#[ignore]`, no `if cfg!(…) { return }`, no property without an assertion on its coverage counters, no test whose assertion depends on the engine's own output (snapshots of engine output are not oracles).
6. Every milestone ends with the three gates of section 9 and their numbers in the pull request.

## 11. Milestones

Each is one pull request and is useful alone.

| # | Content | Done when |
| --- | --- | --- |
| 1 | Both crates; `Case`; generators for curated schemas, worlds, operations without Viaduct features; oracle A; `spec.rs`; corpus and replay; panic and timeout checks from 6.7 | the existing random test's findings are reproduced by `spec.rs`; 10 canaries in execution and collection are caught |
| 2 | Random schemas with all scalars, inputs, `@oneOf`; coercion sub-properties; `validation.rs`; 6.8 round trips and fuzz targets | canaries in `validation.rs`, `scalars.rs`, `values_resolver.rs` are caught |
| 3 | Behaviours with required selections, variables, nodes, batching; witnesses and journal; oracle B rules 1–4, 7; `cortenql.rs` | canaries in `resolvers`, `select`, `query_plan`, `dataloader` are caught |
| 4 | Checkers (rule 5), selective resolvers (rule 6), subqueries, root field references, `@parent`; startup validation 6.6 | canaries in `access_check_runner`, `needed_fields`, `module_loading` are caught |
| 5 | `metamorphic.rs`; schedules, cancellation, leaks, depth, isolation, order (rest of 6.7) | canaries for a missing wake, a strong cycle, a held lock and a `HashMap` order are caught |
| 6 | `@defer` (6.5), `@scope` (rule 8), introspection oracle, `facade.rs` | canaries in `incremental` and scope transformation are caught |
| 7 | `tools/jvm-oracle`, goldens, `jvm_golden.rs`; resolve every `UNVERIFIED` rule | goldens for every feature of sections 4 and 6 exist; differences are in `findings/` or in `docs/differences-from-upstream.md` |
| 8 | Section 7 tools in a nightly workflow; mutation score per module recorded | nightly is green or every red item has a finding |

Start with milestone 1 on the curated schemas only. It is the cheapest and, given finding 1.1, the likeliest to find real differences.

## 12. Background

Why the design has this shape, from published work on verifying machine-translated code. The summaries are second-hand; read a source before quoting it.

- Translation pipelines that work use the original as the oracle (differential testing, record and replay at unit boundaries): [VERT](https://arxiv.org/pdf/2404.18852), [Syzygy](https://arxiv.org/pdf/2412.14234), [SACTOR](https://arxiv.org/html/2503.12511v3). Hence oracle D.
- A ported test suite that passes does not show equivalence; reported ports with a fully green suite still had regressions, and agents dropped exact error messages and implicit behaviour ([report](https://thenewstack.io/ai-agents-rust-migration/)). Hence D compares messages.
- Schema-driven random queries find most seeded faults in GraphQL servers but are weak on domain behaviour, the oracle problem ([Karlsson et al.](https://arxiv.org/pdf/2012.07380)). Hence witnesses, oracle B and seeded canaries.
- Tests written by agents tend to be broad and weak, and agents weaken assertions to get green ([SWE Atlas](https://arxiv.org/pdf/2605.08366), [pattern](https://agentpatterns.ai/patterns/anti-patterns/assertion-weakening-as-test-repair/index.md)). Hence section 9 and 10.
- Known classes of translation error to aim generators at: integer overflow rules, boundary checks, UTF-16 versus byte indexing ([Lost in Translation](https://arxiv.org/pdf/2308.03109)). Map order, null versus `Option`, exception versus `Result` paths and identity versus equality are plausible for Kotlin to Rust but not documented; section 6.7 tests for them anyway.
- Miri runs one schedule and supports little of tokio; loom is exhaustive but only for small models; shuttle is randomized. Hence they are limited to the primitives in section 7.

## 13. Open questions for the maintainer

1. Decided: the implementer may run Gradle in `.port/upstream`, including downloading dependencies. It must not change upstream sources other than adding the test class of `tools/jvm-oracle`, and it commits the goldens so that CI does not need Gradle.
2. Is nightly Rust acceptable in a separate CI job (Miri, sanitizers, fuzzing)?
3. Should findings be fixed as they appear, by a different session than the one writing properties, or collected first?
