//! Section 6.8 of `docs/test-system-design.md`: global IDs and cursors. Clients keep both. `golden/codecs.jsonl` has
//! what upstream does, and any text can be encoded and decoded again. Cursors have a prefix of their own here, so the
//! codec is compared with the prefix of upstream, and everything but the prefix must be the same.
use std::fs;

use cortenql_conformance::corpus::{directory, Known};
use cortenql_engine::api::global_id_codec::GlobalIDCodec;
use cortenql_engine::api::global_id_codec_default::GlobalIDCodecDefault;
use cortenql_module::api::support::offset_cursor_codec as cursor;
use proptest::prelude::*;
use serde::Deserialize;

const UPSTREAM_PREFIX: &str = "__viaduct:idx:";

#[derive(Deserialize)]
struct Row {
    operation: String,
    input: Vec<String>,
    output: Option<Vec<String>>,
}

#[test]
fn golden() {
    let text = fs::read_to_string(directory("golden").join("codecs.jsonl")).expect("the file exists");
    let rows: Vec<Row> = text.lines().map(|line| serde_json::from_str(line).expect("it is JSON")).collect();
    let decoded = rows.iter().filter(|row| row.operation.starts_with("decode") && row.output.is_some());
    assert!(rows.len() > 5000 && decoded.count() > 500);
    let mut different = Vec::new();
    for Row { operation, input, output } in rows {
        let actual = match (operation.as_str(), &input[..]) {
            ("encode_id", [type_name, id]) => Some(vec![GlobalIDCodecDefault.serialize(type_name, id)]),
            ("decode_id", [id]) => GlobalIDCodecDefault.deserialize(id).ok().map(|id| vec![id.type_name, id.local_id]),
            ("encode_cursor", [offset]) => {
                cursor::encode_with(UPSTREAM_PREFIX, offset.parse().expect("a number")).ok().map(|c| vec![c])
            }
            ("decode_cursor", [cursor]) => {
                cursor::decode_with(UPSTREAM_PREFIX, cursor).ok().map(|offset| vec![offset.to_string()])
            }
            other => panic!("{other:?}"),
        };
        if actual != output {
            different.push((format!("{operation} {input:?}"), format!("{actual:?}, but upstream gives {output:?}")));
        }
    }
    Known::load().compare("codec: ", &different);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 5000, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn an_id_is_read_again(type_name in "[_A-Za-z][_0-9A-Za-z]{0,9}", id in any::<String>()) {
        let decoded = GlobalIDCodecDefault.deserialize(&GlobalIDCodecDefault.serialize(&type_name, &id)).unwrap();
        prop_assert_eq!((type_name, id), (decoded.type_name, decoded.local_id));
    }
    #[test]
    fn a_cursor_is_read_again(offset in any::<i32>()) {
        match cursor::encode(offset) {
            Ok(text) => prop_assert_eq!(offset, cursor::decode(&text).unwrap()),
            Err(_) => prop_assert!(offset < 0),
        }
    }
    #[test]
    fn any_text_is_decoded_or_refused(text in any::<String>(), base64 in "[-_+/=A-Za-z0-9]{0,24}") {
        for text in [text, base64] {
            let _ = GlobalIDCodecDefault.deserialize(&text);
            prop_assert_eq!(cursor::is_valid(&text), cursor::decode(&text).is_ok());
        }
    }
}
