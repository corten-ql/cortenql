//! Any text is refused, or it is an ID whose parts make an ID with the same parts.
#![no_main]
use libfuzzer_sys::fuzz_target;
use cortenql_engine::api::global_id_codec::GlobalIdCodec;
use cortenql_engine::api::default_global_id_codec::DefaultGlobalIdCodec;

fuzz_target!(|text: &str| {
    if let Ok(id) = DefaultGlobalIdCodec.deserialize(text) {
        let again = DefaultGlobalIdCodec.serialize(&id.type_name, &id.local_id);
        assert_eq!(id, DefaultGlobalIdCodec.deserialize(&again).expect("it was just written"));
    }
});
