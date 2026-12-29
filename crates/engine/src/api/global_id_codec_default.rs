//! The standard format of global IDs, which is compatible with the IDs of upstream Viaduct.
use base64::alphabet::STANDARD;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use base64::Engine;
use cortenql_errors::exceptions::shortened;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};

use crate::api::global_id_codec::{DecodedGlobalID, GlobalIDCodec};

/// Writes padding. Reading is as lenient as `java.util.Base64`: padding may be left out and
/// unused bits are ignored.
const BASE64: GeneralPurpose = GeneralPurpose::new(
    &STANDARD,
    GeneralPurposeConfig::new()
        .with_decode_allow_trailing_bits(true)
        .with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

/// The standard format: Base64 of `<type name>:<URL-encoded local ID>`.
#[derive(Debug, Clone, Copy, Default)]
pub struct GlobalIDCodecDefault;

impl GlobalIDCodec for GlobalIDCodecDefault {
    fn serialize(&self, type_name: &str, local_id: &str) -> String {
        BASE64.encode(format!("{type_name}:{}", form_encode(local_id)))
    }

    fn deserialize(&self, global_id: &str) -> Result<DecodedGlobalID, Throwable> {
        decode(global_id).map_err(|reason| {
            let message = format!("Failed to deserialize GlobalID: \"{}\". {reason}", shortened(global_id));
            IllegalArgumentException(message).into()
        })
    }
}

/// Decodes a global ID, or says why it is malformed.
fn decode(global_id: &str) -> Result<DecodedGlobalID, String> {
    // Java rejects padding that is there but incomplete.
    if global_id.ends_with('=') && !global_id.len().is_multiple_of(4) {
        return Err("Input byte array has wrong 4-byte ending unit".to_owned());
    }
    let bytes = BASE64.decode(global_id).map_err(|e| e.to_string())?;
    let decoded = String::from_utf8_lossy(&bytes);
    let Some((type_name, local_id)) = decoded.split_once(':') else {
        return Err(format!(
            "Expected GlobalID to have format '<typeName>:<localID>' after Base64 decoding, \
             but got: \"{}\" (from input: \"{}\")",
            shortened(&decoded),
            shortened(global_id),
        ));
    };
    Ok(DecodedGlobalID::new(type_name, form_decode(local_id)?))
}

/// The characters that an HTML form escapes. Clients keep the IDs, so this must not change.
const ESCAPED: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.').remove(b'*').remove(b' ');

/// Escapes a text as an HTML form does, where a space is a `+`.
fn form_encode(text: &str) -> String {
    utf8_percent_encode(text, ESCAPED).to_string().replace(' ', "+")
}

/// The opposite of [`form_encode`]. Fails if a `%` does not start an escape, which the crate would keep as it is.
fn form_decode(text: &str) -> Result<String, String> {
    let is_escape =
        |rest: &str| matches!(rest.as_bytes(), [a, b, ..] if a.is_ascii_hexdigit() && b.is_ascii_hexdigit());
    if !text.split('%').skip(1).all(is_escape) {
        return Err(format!("A '%' has to be followed by two hexadecimal digits: \"{}\"", shortened(text)));
    }
    Ok(percent_decode_str(&text.replace('+', " ")).decode_utf8_lossy().into_owned())
}
