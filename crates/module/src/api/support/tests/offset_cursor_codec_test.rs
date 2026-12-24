// Ported from OffsetCursorCodecTest.kt
use crate::api::support::offset_cursor_codec::{decode, encode, is_valid};

#[test]
fn offsets_round_trip() {
    for offset in [0, 1, 42, 1_000_000, i32::MAX] {
        assert_eq!(offset, decode(&encode(offset).unwrap()).unwrap());
    }
    assert!(encode(-1).is_err());
}

/// Clients can have these.
#[test]
fn the_format_does_not_change() {
    for (offset, cursor) in [
        (0, "X19jb3J0ZW5xbDppZHg6MA"),
        (1, "X19jb3J0ZW5xbDppZHg6MQ"),
        (7, "X19jb3J0ZW5xbDppZHg6Nw"),
        (42, "X19jb3J0ZW5xbDppZHg6NDI"),
    ] {
        assert_eq!(cursor, encode(offset).unwrap());
        assert!(is_valid(cursor));
    }
    assert_eq!(42, decode("X19jb3J0ZW5xbDppZHg6NDI=").unwrap());
}

#[test]
fn invalid_cursors() {
    for (cursor, problem) in [
        ("not valid base64!!", "bad Base64"),
        // garbage
        ("Z2FyYmFnZQ", "format"),
        // __cortenql:idx:-5
        ("X19jb3J0ZW5xbDppZHg6LTU", "negative offset"),
        // __cortenql:idx:x
        ("X19jb3J0ZW5xbDppZHg6eA", "non-numeric offset"),
    ] {
        let error = decode(cursor).unwrap_err().to_string();
        assert!(error.contains(problem) && error.contains(cursor), "{error}");
        assert!(!is_valid(cursor));
    }
}
