//! The cursors of connections that use offsets: URL-safe Base64 of `__cortenql:idx:<offset>`, without
//! padding. Clients get them, so the format must not change. Upstream has the same format with another prefix.
use base64::alphabet::URL_SAFE;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use base64::Engine;
use cortenql_errors::exceptions::shortened;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};

const PREFIX: &str = "__cortenql:idx:";
/// Reads like `java.util.Base64`: padding is optional and unused bits are ignored.
const BASE64: GeneralPurpose = GeneralPurpose::new(
    &URL_SAFE,
    GeneralPurposeConfig::new()
        .with_encode_padding(false)
        .with_decode_allow_trailing_bits(true)
        .with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

/// Fails for a negative offset.
pub fn encode(offset: i32) -> Result<String, Throwable> {
    encode_with(PREFIX, offset)
}

/// [`encode`] with another prefix, so that a test can compare the format with upstream's.
#[doc(hidden)]
pub fn encode_with(prefix: &str, offset: i32) -> Result<String, Throwable> {
    if offset < 0 {
        return Err(IllegalArgumentException(format!("Offset must be non-negative: {offset}")).into());
    }
    Ok(BASE64.encode(format!("{prefix}{offset}")))
}

/// The offset of a cursor. Fails with an `IllegalArgumentException` if the text is not Base64, does not have
/// the format, or has a negative offset.
pub fn decode(cursor: &str) -> Result<i32, Throwable> {
    decode_with(PREFIX, cursor)
}

/// [`decode`] with another prefix, so that a test can compare the format with upstream's.
#[doc(hidden)]
pub fn decode_with(prefix: &str, cursor: &str) -> Result<i32, Throwable> {
    let invalid =
        |message: &str| Throwable::from(IllegalArgumentException(format!("{message}: {}", shortened(cursor))));
    // Java rejects padding that is there but incomplete.
    if cursor.ends_with('=') && !cursor.len().is_multiple_of(4) {
        return Err(invalid("Invalid cursor (bad Base64)"));
    }
    let decoded = BASE64.decode(cursor).map_err(|_| invalid("Invalid cursor (bad Base64)"))?;
    let decoded = String::from_utf8_lossy(&decoded);
    let offset = decoded.strip_prefix(prefix).filter(|offset| !offset.contains(':'));
    let offset = offset.ok_or_else(|| invalid("Invalid cursor format"))?;
    let offset: i32 = offset.parse().map_err(|_| invalid("Invalid cursor (non-numeric offset)"))?;
    if offset < 0 {
        return Err(invalid("Invalid cursor (negative offset)"));
    }
    Ok(offset)
}

/// Whether [`decode`] accepts the cursor.
pub fn is_valid(cursor: &str) -> bool {
    decode(cursor).is_ok()
}
