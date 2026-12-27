//! The standard format of global IDs, which is compatible with the IDs of upstream Viaduct.
use base64::alphabet::STANDARD;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use base64::Engine;
use cortenql_errors::exceptions::shortened;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};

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

/// Guava's `urlFormParameterEscaper`.
fn form_encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => encoded.push(byte as char),
            b' ' => encoded.push('+'),
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

/// `java.net.URLDecoder`.
fn form_decode(text: &str) -> Result<String, String> {
    let mut decoded = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        rest = tail;
        match byte {
            b'+' => decoded.push(b' '),
            b'%' => {
                let Some((digits, tail)) = rest.split_at_checked(2) else {
                    return Err("URLDecoder: Incomplete trailing escape (%) pattern".to_owned());
                };
                let value = std::str::from_utf8(digits).ok().and_then(|d| u8::from_str_radix(d, 16).ok());
                let Some(value) = value else {
                    return Err(format!(
                        "URLDecoder: Illegal hex characters in escape (%) pattern - \"{}\"",
                        String::from_utf8_lossy(digits)
                    ));
                };
                decoded.push(value);
                rest = tail;
            }
            _ => decoded.push(byte),
        }
    }
    Ok(String::from_utf8_lossy(&decoded).into_owned())
}
