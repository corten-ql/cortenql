# Staying equal to upstream: design

Status: parts 1 and 5 are done (2026-12-20). Parts 2, 3 and 4 are designed and not implemented. This document follows `docs/test-system-design.md` and builds on what that produced.

The changes, in the order of the last section. Each is one pull request.

## 1. The test system moves out of `crates/`

Done on 2026-12-20.

`crates/` holds the framework and nothing else.

| Now | Then |
| --- | --- |
| `crates/conformance_model` | `conformance/model` |
| `crates/conformance` | `conformance/suite` |

The package names stay (`viaduct_conformance_model`, `viaduct_conformance`), so no test command changes. Both remain members of the root workspace, because the suite builds against the engine and shares `Cargo.lock`; add `conformance/*` to `members`. `conformance/suite/fuzz` stays a workspace of its own.

To update: `Cargo.toml` (members), the path dependencies of the suite, `.github/workflows/conformance.yml`, `.github/scripts/check_boundaries.py` and `check_release.py`, `canaries/run.py` and every `canaries/*.patch` whose paths mention the old location, `golden/engine.sh` (it finds the root by `../../..`), `docs/architecture.md` (move the two rows into a table of their own, "Not part of the framework"), `CONTRIBUTING.md`, the READMEs, and `docs/test-system-design.md`.

Use `git mv` so that history follows. Done when format, clippy, the workspace tests, the boundary check and the canary script pass from the new place.

## 2. Side by side with the real Viaduct, in CI

`conformance/suite/golden/engine.sh` already runs the cases of `tests/jvm_golden.rs` on a Kotlin checkout named by `UPSTREAM` and writes its answers. The new workflow `.github/workflows/upstream.yml` uses it with two targets.

| Job | Upstream checkout | Cases | A difference means | Runs |
| --- | --- | --- | --- | --- |
| `pinned` | the commit in `NOTICE` | the stored cases plus newly generated ones (`CONFORMANCE_SEED` = run number) | a bug of the port or a stale golden; the job fails | weekly, and by hand |
| `latest` | the newest release tag of `airbnb/viaduct`, and `main` | the same | upstream changed; the job writes a report and does not fail | weekly |

Steps of both: check out this repository; check out `airbnb/viaduct` at the target into a directory outside it; set up JDK 21 and the Gradle cache; write the requests; run `engine.sh` with `UPSTREAM` set, writing answers to a temporary file and not to the committed golden; run `jvm_golden.rs` against that file; upload the differences as an artifact.

Needed changes:
- `jvm_golden.rs` reads the answers from `CONFORMANCE_ANSWERS` if set, and can write a machine-readable list of differences (case, path, expected, actual) to `CONFORMANCE_DIFF`.
- The commit of upstream is read from one place. Add `UPSTREAM_COMMIT` at the root, one line, and let `NOTICE` and the workflow agree with it (a check in `check_release.py`).
- `EngineGolden.kt` uses upstream's test fixtures, which are not a stable API. If it does not compile against `latest`, the job reports "runner needs repair" as its result, which is itself a change to port.
- Differences that are known and accepted (`findings/known.toml`, `docs/differences-from-upstream.md`) are filtered the same way as in the committed test.

The `latest` report is the input of part 3.

## 3. Following upstream

A tool and a routine, so that a new upstream release becomes a reviewed pull request here.

### `tools/upstream-sync` (Python, no dependencies)

`python3 tools/upstream-sync/plan.py --from $(cat UPSTREAM_COMMIT) --to <tag or commit> --upstream <checkout>` writes `docs/upstream/<from>..<to>.md`:

1. The commits between the two, oldest first, each with its subject, pull request number and files.
2. Each changed file classified by `tools/upstream-sync/map.toml`:
   - **ported**: an upstream path prefix mapped to a crate here (`core/engine/runtime/src/main` to `crates/engine/src/runtime`, and so on; `.port/draft/manifest.json` has the original file mapping and is the starting point),
   - **tests**: upstream tests whose counterparts were ported,
   - **not ported**: what `docs/differences-from-upstream.md` lists (Engine 2, the Java API, Gradle plugins, KSP, bytecode generators),
   - **dependency**: version changes in `gradle/libs.versions.toml`. A new graphql-java version is flagged at the top, because behaviour that this port re-implements by hand can change without any change in Viaduct's code.
3. For every ported file: the diff, and the Rust file that has `// Ported from <path>` for it.
4. A task list: one item per upstream pull request that touches ported code, with the files, the tests upstream added, and the Rust files to change.
5. The differences of the `latest` job of part 2, if its artifact is given with `--diff`.
6. What needs a decision by the maintainer instead of an implementation: anything in **not ported** that grew a dependency from ported code, removed public API, new directives or scalars.

The tool only reads. It never edits Rust.

### The routine

Every one or two weeks, by hand or scheduled:

1. Run `plan.py` to the newest release. If the document has no ported changes and the `latest` job shows no differences, stop.
2. An agent implements the task list on a branch `upstream/<to>`: the change in the crate that owns it, the upstream tests ported with it.
3. It sets `UPSTREAM_COMMIT` and `NOTICE` to the new commit, records the goldens again with `engine.sh`, and runs the workspace tests, the conformance suite and the canaries.
4. It opens a pull request with the plan document, what was implemented, what was left for a decision, and the results. It does not merge and does not push to `main`.

Rules for the agent, in addition to section 10 of `docs/test-system-design.md`: a golden is only recorded again after the commit was changed, never to make a difference disappear; a task that it cannot finish stays in the document as open and the commit is not moved past it.

### Limits to state in the README

- Engine 2 (`runtime2`) is not ported. If upstream makes it the default, following it is a port of its own.
- JVM-only parts have no counterpart; `cortenql_codegen` and the macros replace them and are maintained here.
- "Equal to upstream" is what the side-by-side run can show: the features that the generators produce. `docs/test-system-design.md` section 9 says how that is measured.

## 4. The replacement of graphql-java, fully tested

Upstream gets parsing, the schema, validation, coercion, scalars and introspection from graphql-java, a library with many years of use. Here `apollo-compiler` parses, and the rest is written by hand in `crates/graphql` and `crates/engine/src/runtime/execution/introspection.rs`. Nothing of Viaduct's Kotlin describes this behaviour, so it has to be pinned by graphql-java itself.

State on 2026-12-20, from the conformance tests alone: `validation.rs` 93% of lines, `scalars.rs` 91%, `values_resolver.rs` 98%, but `cortenql_graphql` as a whole 47%. The gap is the schema side.

The oracle for all of this is graphql-java at the version in upstream's `gradle/libs.versions.toml`, called by small Java programs like `golden/ScalarGolden.java` that use nothing of Viaduct. Their output is committed as JSON lines and is recorded again when part 3 moves the version.

| Area | Rust | What is generated | Compared with graphql-java |
| --- | --- | --- | --- |
| Building a schema from SDL | `type_definition_registry.rs`, `graphql_schema.rs`, `default_schema_factory.rs`, `schema/schema_definition_reconciler.rs`, `schema/validation/` | valid schemas, and schemas with one mistake each: duplicate or missing types, interfaces not implemented, wrong default values, directives in wrong places, extensions that conflict, empty types, reserved names | accepted or refused; for refused ones the kind and message of every error |
| Printing a schema | `schema/to_document.rs` | every valid schema | the text of `SchemaPrinter`, minus the differences listed in `docs/differences-from-upstream.md` |
| Traversal and type relations | `query_traverser.rs`, `transformations_visitor.rs`, `type_relations.rs`, `variable_usage_info_visitor.rs` | schemas with documents | the visit order of `QueryTraverser`; possible types, subtype and overlap verdicts |
| Validation of documents | `validation.rs` | as today, plus every rule of graphql-java's `Validator` by name, each with a case that violates only that rule | error type, message and location of every error (today only 147 invalid requests have messages compared) |
| Literal and variable coercion | `values_resolver.rs`, `scalars.rs`, `value_extensions.rs` | as today, plus literals in schema defaults and directive arguments | value or error message |
| Introspection | engine `introspection.rs` | the full introspection query and random parts of it, on every generated schema, also with `@scope` clients and `includeDeprecated` | the whole response |
| Source locations | `source_location.rs` | documents with multi-byte text, block strings, several files | line and column of every error |

Work:
1. Extend the generators of `conformance/model` with schema mistakes, as `gen/mutation.rs` has document mistakes.
2. Add `SchemaGolden.java`, `ValidationGolden.java` and `IntrospectionGolden.java` beside the existing two, and tests that replay their output.
3. Take the cases of graphql-java's own tests for the validator, `ValuesResolver` and `SchemaGenerator` at that version as fixed inputs. Only inputs are taken; expected values come from running the library.
4. Canaries for each row of the table.

Done when, with the conformance tests and the tests of `cortenql_graphql` together: every file of `crates/graphql/src` that is not Viaduct-specific is at 90% of lines or the uncovered lines are listed with a reason; mutation testing runs over all of `crates/graphql` and each surviving mutant is explained; every difference from graphql-java is a finding or an entry in `docs/differences-from-upstream.md`.

## 5. The project is renamed to CortenQL

Done on 2026-12-20, except for what only the maintainer can do: renaming the repository on GitHub and reserving the crate name on crates.io.

Decided by the maintainer on 2026-12-20: the project gets a name of its own, `cortenql` (after Corten, the steel that is made to rust). The Apache 2.0 licence of upstream allows the port but gives no right to the name Viaduct. The spelling `cortenql` is confirmed. Check that the crate name, the GitHub name and the domain are registered before starting.

What changes:

| Thing | Now | Then |
| --- | --- | --- |
| Repository and `repository` in `Cargo.toml` | `kristileka/viaduct-rs` | `…/cortenql` |
| Facade package and library | `viaduct-rs`, `viaduct` | `cortenql`, `cortenql` |
| Framework packages | `viaduct_engine`, `viaduct_graphql`, … | `cortenql_engine`, `cortenql_graphql`, … |
| Test packages | `viaduct_conformance`, `viaduct_conformance_model` | `cortenql_conformance`, `cortenql_conformance_model` |
| Paths in generated code and macros | `::viaduct::…` | `::cortenql::…` (`crates/codegen`, `crates/macros`, `crates/codegen/testdata`) |
| Consumer imports | `use viaduct::prelude::*` | `use cortenql::prelude::*` (examples, `fixtures/starwars`, docs) |
| The service and its builder | `StandardViaduct`, `Builder` | `CortenQL`, `CortenQLBuilder` |
| The trait with `execute` | `Viaduct` | `CortenQLService`, since `CortenQL` is the service |
| Every other name in the code | `ViaductSchema`, `viaduct_schema.rs`, `VIADUCT_IGNORE`, … | `CortenQLSchema`, `cortenql_schema.rs`, `CORTENQL_IGNORE`, … |
| The directory of the facade | `crates/viaduct` | `crates/cortenql` |
| Metrics and canonical schema paths | `viaduct.execution`, `viaduct/schema/…` | `cortenql.execution`, `cortenql/schema/…` |
| Error codes and the prefix of cursors | `VIADUCT_…`, `__viaduct:idx:` | `CORTENQL_…`, `__cortenql:idx:` |
| README, docs, CHANGELOG, CI, `check_boundaries.py`, `check_release.py`, canary patches | names above | names above |

What does not change:

- `NOTICE`, `LICENSE` and the sentence that this is a port of Airbnb Viaduct at a named commit. The licence requires them. "A Rust port of Airbnb Viaduct" stays in the README as a description, and "not affiliated with or endorsed by Airbnb" stays.
- What describes upstream as the source of truth: the `// Ported from` and `Kotlin:` comments, comments and documents about what upstream does, and the golden recorders with the goldens and their case names. Type names no longer match, so part 3 finds the Rust counterpart of a Kotlin file by the `Ported from` comments alone.
- The directives of the schema language (`@resolver`, `@scope`, …).
- Error class names, which the goldens compare.

Decided by the maintainer later on 2026-12-20: the name Viaduct goes from the code as well, and stays only where upstream is the source of truth. This replaces two earlier decisions, the alias `Cortenql` for `StandardViaduct` and the rule that upstream's names stay inside the code. Error codes and the cursor prefix follow, although clients see them: they are deliberate differences, listed in `docs/differences-from-upstream.md`. The goldens stay as recorded, and `tests/codecs.rs` runs the cursor codec with upstream's prefix to compare everything else.

The packages were renamed in one mechanical commit right after part 1, and the names in the code in a second one. Done when format, clippy, all tests, the consumer fixture outside the workspace, the release check and the canaries pass, and `grep -ri viaduct` only finds the kept names above.

## Order and dependencies

Part 5 follows part 1 directly, before parts 2 to 4 add files with the old names. Part 4 does not depend on parts 2 and 3 and can run beside them once part 1 has moved the directories. Part 1 first, since 2 and 3 name the new paths. Part 2 before 3, since the plan document uses its report. All three wait until the open fixes on `port-bug-fixes` are merged, because they touch `findings/known.toml` and the canary patches.
