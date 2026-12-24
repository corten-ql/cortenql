//! Any text is refused, or it is the cursor of an offset that can be encoded.
#![no_main]
use libfuzzer_sys::fuzz_target;
use cortenql_module::api::support::offset_cursor_codec::{decode, encode};

fuzz_target!(|text: &str| {
    if let Ok(offset) = decode(text) {
        assert_eq!(offset, decode(&encode(offset).expect("it is not negative")).expect("it was just written"));
    }
});
