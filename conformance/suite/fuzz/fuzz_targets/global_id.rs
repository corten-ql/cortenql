//! Any text is refused, or it is an ID whose parts make an ID with the same parts.
#![no_main]
use libfuzzer_sys::fuzz_target;
use cortenql_engine::api::global_id_codec::GlobalIDCodec;
use cortenql_engine::api::global_id_codec_default::GlobalIDCodecDefault;

fuzz_target!(|text: &str| {
    if let Ok(id) = GlobalIDCodecDefault.deserialize(text) {
        let again = GlobalIDCodecDefault.serialize(&id.type_name, &id.local_id);
        assert_eq!(id, GlobalIDCodecDefault.deserialize(&again).expect("it was just written"));
    }
});
