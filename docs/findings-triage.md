# Triage of the open conformance findings

The 21 findings in `conformance/suite/findings/known.toml` on 20 December 2026, sorted into what to fix, what to decide and what to accept. This is the work list of phase 1 of the roadmap. Each finding's own file in `conformance/suite/findings/` has the case, the upstream code and the probable cause.

The sorting follows one question: does the port differ from upstream, or does it copy a mistake of upstream?

## Fix: the port differs from upstream

Upstream gives another answer, so parity alone says to change the port. All are small and local.

| Finding | What changes | Where |
| --- | --- | --- |
| 004 negative zero ID | `-0` as an `ID` becomes `"0"` | `crates/graphql/src/scalars.rs`, `parse_literal` |
| 005 DateTime offset | `+0200` without a colon is refused | `crates/graphql/src/temporal.rs`, `parse_date_time` |
| 008 codec details, first row only | A cursor with incomplete padding is refused, as global IDs already are | `crates/module/src/api/support/offset_cursor_codec.rs` |
| 009 default values, first part | Defaults that do not fit their type are refused when the schema is read, as graphql-java's `DefaultValuesAreValid` does | `GraphQLSchema::make_unexecutable_schema` |
| 010 panic in schema error | A schema mistake with non-ASCII text is reported, not a panic. Use `Diagnostic::to_json` as `document_provider.rs` does | `GraphQLSchema::make_unexecutable_schema` |
| 024 messages of scalars, three rows | The messages for `BigInteger`, `BigDecimal` and `Float` match graphql-java | `crates/graphql/src/scalars.rs` |
| 030 detail of date message | The message says where a date is wrong, `at index 0` | `crates/graphql/src/scalars.rs`, `invalid`, and the parsers |
| 031 class of null variable | The error class is `NonNullableValueCoercedAsNullException` | `crates/graphql/src/values_resolver.rs`, `coerce_variable_values` |

030 is the largest, since the parsers have to report a position. The rest are hours, not days.

Fixed since: 004, 005, 010, 030 and 031.

## Upstream has the same mistake

The port copies upstream faithfully, and upstream is wrong by the specification or by its own design. Fixing these makes CortenQL differ from Viaduct on purpose, so each fix also needs a line in `differences-from-upstream.md`, and the recorded answers of the Kotlin engine stop matching for these cases.

| Finding | What a client sees | Severity |
| --- | --- | --- |
| 022 subquery with empty object | The request never ends. The Kotlin engine hangs too | Hang |
| 001 null condition | A null variable in `@skip`/`@include` gives no response at all | No response from a valid request |
| 002 null argument | A null variable for a non-null argument gives no response at all | No response from a valid request |
| 021 reference without selections | A reference to a root field fails when everything below it is skipped | Request fails |
| 018 selective field in itself | A selective resolver loses data | Wrong data |
| 016 failing field in selective result | One failing field nulls the whole object | Data lost beyond the error |
| 006 wrong item | One bad item nulls the whole list | Data lost beyond the error |
| 014 same key | The real error of a required field is replaced by an internal one | Wrong error |
| 011 scopes in a circle | Whether a scoped view exists depends on type names. Upstream not run, only read | Wrong schema view |
| 017 selective list of several types | Resolvers run that nothing needs. The port answers; the Kotlin engine did not within 15 s | Wasted work |

Fixed since: 001, 002, 006, 014, 016, 018, 021 and 022, as differences on purpose. They stay in `known.toml` only because the recorded answers of the Kotlin engine are others.

Rule, decided on 20 December: fix where a valid request hangs, gets no response or loses data that the specification says it keeps (022, 001, 002, 021, 018, 016, 006), and record each as a difference on purpose. Keep the rest as upstream does until upstream changes, and check upstream's issue tracker first, since a fix there keeps parity. 014 was fixed later, because `ctx.query` can run into it as well.

## Accept: no change in the port

| Finding | Why |
| --- | --- |
| 007 `@oneOf` field may be null | graphql-java and the Kotlin engine accept it too. Follow upstream |
| 026 cycle overflows upstream | The port reports the cycle correctly; upstream overflows its stack. Listed only so the comparison knows |
| 029 shape of `__typename` | The Kotlin engine accepts it too. Follow upstream |
| 008, the other three rows | Differences between the standard libraries of Java and Rust, for input that no codec writes |
| 009, the second part | Two schemas that are valid by the specification and that graphql-java refuses. graphql-java's mistake |
| 024, the `Time` row | The port's message is the better one; the other is an accident of the JDK |

An accepted finding stays in `known.toml`, so that the suite still knows about it, and its file says that it is accepted.
