use base64::prelude::{Engine, BASE64_STANDARD};
use cortenql_errors::throwable::IllegalArgumentException;

use crate::api::global_id_codec::{DecodedGlobalID, GlobalIDCodec};
use crate::api::global_id_codec_default::GlobalIDCodecDefault;

fn serialize(type_name: &str, local_id: &str) -> String {
    GlobalIDCodecDefault.serialize(type_name, local_id)
}

fn error(global_id: &str) -> String {
    let error = GlobalIDCodecDefault.deserialize(global_id).unwrap_err();
    error.downcast_ref::<IllegalArgumentException>().unwrap().0.clone()
}

#[test]
fn uses_the_canonical_wire_format() {
    assert_eq!("VXNlcjoxMjM=", serialize("User", "123"));
    assert_eq!(DecodedGlobalID::new("User", "123"), GlobalIDCodecDefault.deserialize("VXNlcjoxMjM=").unwrap());
}

#[test]
fn serialize_url_encodes_the_local_id() {
    assert_eq!(BASE64_STANDARD.encode("User:a%3Ab+c"), serialize("User", "a:b c"));
    assert_eq!(BASE64_STANDARD.encode("User:-_.*%7E%C3%A9"), serialize("User", "-_.*~é"));
}

#[test]
fn round_trips_reserved_characters_and_unicode() {
    for local_id in ["a:b/c d&e=f%g", "room:東京 +/%?=42", "", "😀"] {
        let decoded = GlobalIDCodecDefault.deserialize(&serialize("Listing", local_id)).unwrap();
        assert_eq!(DecodedGlobalID::new("Listing", local_id), decoded);
    }
}

#[test]
fn rejects_malformed_base64() {
    for id in ["not base64!", "not-base64!", "VXNlcjoxMg="] {
        let error = error(id);
        assert!(error.starts_with(&format!("Failed to deserialize GlobalID: \"{id}\"")), "{error}");
    }
}

#[test]
fn accepts_missing_padding() {
    let decoded = GlobalIDCodecDefault.deserialize("VXNlcjoxMjM").unwrap();
    assert_eq!(DecodedGlobalID::new("User", "123"), decoded);
}

#[test]
fn rejects_a_decoded_value_without_the_type_delimiter() {
    let error = error("VXNlcg==");
    assert!(error.contains("Expected GlobalID to have format '<typeName>:<localID>'"), "{error}");
}

#[test]
fn rejects_malformed_url_encoding() {
    for local_id in ["%", "%4", "a%zz", "%4%41", "%+0", "%é"] {
        let error = error(&BASE64_STANDARD.encode(format!("User:{local_id}")));
        let expected = format!("A '%' has to be followed by two hexadecimal digits: \"{local_id}\"");
        assert!(error.ends_with(&expected), "{error}");
    }
}
