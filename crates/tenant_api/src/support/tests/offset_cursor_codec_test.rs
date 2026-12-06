// Ported from OffsetCursorCodecTest.kt
use crate::support::offset_cursor_codec::{decode, encode, is_valid};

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
        (0, "X192aWFkdWN0OmlkeDow"),
        (1, "X192aWFkdWN0OmlkeDox"),
        (7, "X192aWFkdWN0OmlkeDo3"),
        (42, "X192aWFkdWN0OmlkeDo0Mg"),
    ] {
        assert_eq!(cursor, encode(offset).unwrap());
        assert!(is_valid(cursor));
    }
    assert_eq!(42, decode("X192aWFkdWN0OmlkeDo0Mg==").unwrap());
}

#[test]
fn invalid_cursors() {
    for (cursor, problem) in [
        ("not valid base64!!", "bad Base64"),
        // garbage
        ("Z2FyYmFnZQ", "format"),
        // __viaduct:idx:-5
        ("X192aWFkdWN0OmlkeDotNQ", "negative offset"),
        // __viaduct:idx:x
        ("X192aWFkdWN0OmlkeDp4", "non-numeric offset"),
    ] {
        let error = decode(cursor).unwrap_err().to_string();
        assert!(error.contains(problem) && error.contains(cursor), "{error}");
        assert!(!is_valid(cursor));
    }
}
