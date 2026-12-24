# 008: Some malformed global IDs and cursors are read differently

Oracle: `golden/codecs.jsonl`, written by the JDK, Guava and the standard library of Kotlin. Found by `tests/codecs.rs`.

## Cases

| | Upstream | Here |
| --- | --- | --- |
| A cursor with one `=` where two are needed, `X192aWFkdWN0OmlkeDo0Mg=` | refused | 42 |
| A cursor with decimal digits of another script, `__viaduct:idx:٣` | 3 | refused |
| A global ID with such digits in an escape, `:%１１` | the character 0x11 | refused |
| A global ID whose escapes are the UTF-8 form of a surrogate, `%ED%BC%91` | one U+FFFD | three U+FFFD |

The cursors here have upstream's prefix, with which the test runs the codec.

Everything that either codec writes is read correctly by the other, and every other text of the 6,200 in the file too.

## Upstream

- `core/tenant/shared/src/main/kotlin/viaduct/tenant/runtime/jvm/OffsetCursorCodec.kt`: `Base64.getUrlDecoder()` and `toIntOrNull`, which uses `Character.digit`.
- `GlobalIDCodecDefault.kt` in `viaduct.service.api.spi.globalid`: `URLDecoder` uses `Integer.parseInt(…, 16)`, and `String` decodes UTF-8 with other replacements than Rust.

So the port differs from upstream. Only the first row seems worth a change.

## Probable cause

`crates/module/src/api/support/offset_cursor_codec.rs` does not have the check for incomplete padding that `decode` in `crates/engine/src/api/global_id_codec_default.rs` has. The others are differences between the standard libraries.

## Effect on generation

Nothing is left out.

## Partly fixed

A cursor whose padding is there but incomplete is refused, as for global IDs. The other rows are accepted: they are differences between the standard libraries, for text that no codec writes.
