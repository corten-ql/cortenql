// Ported from core/shared/utils/src/test/kotlin/viaduct/utils/collections/HMapTest.kt
//
// Not ported: the cases that defeat type checking with an unchecked cast. They do not
// compile in Rust.
use std::sync::Arc;

use crate::h_map::{AnyValue, HMap, HMapBuilder, Key, DEFAULT_KEY};

#[test]
fn values_are_retrieved_by_typed_keys() {
    let (text, number) = (Key::of::<>("string"), Key::of("number"));
    let map = HMapBuilder::new().put(&text, "value".to_owned()).put(&number, 42).build();
    assert_eq!("value", map.get(&text).unwrap());
    assert_eq!(42, *map.get(&number).unwrap());
}

#[test]
fn contains_distinguishes_present_null_from_a_missing_key() {
    let (present, missing) = (Key::<Option<String>>::of("p"), Key::<Option<String>>::of("m"));
    let map = HMapBuilder::new().put(&present, None).build();
    assert_eq!(&None, map.get(&present).unwrap());
    assert!(map.contains(&present));
    assert!(!map.contains(&missing));
    let message = map.get(&missing).unwrap_err().to_string();
    assert_eq!(format!("No value for '{missing}'"), message);
}

#[test]
fn keys_use_identity() {
    let (stored, look_alike) = (Key::<i32>::of("same"), Key::<i32>::of("same"));
    let map = HMapBuilder::new().put(&stored, 1).build();
    assert_eq!(1, *map.get(&stored.clone()).unwrap());
    assert!(map.get(&look_alike).is_err());
    assert_ne!(stored, look_alike);
    assert_eq!("same", stored.name());
}

#[test]
fn build_transfers_the_builders_current_values() {
    let (k1, k2) = (Key::of("k1"), Key::of("k2"));
    let mut builder = HMapBuilder::new();
    let first = builder.put(&k1, "before").build();
    let second = builder.put(&k1, "after").put(&k2, "v2").build();
    assert_eq!("before", *first.get(&k1).unwrap());
    assert!(!first.contains(&k2));
    assert_eq!("after", *second.get(&k1).unwrap());
    assert_eq!("v2", *second.get(&k2).unwrap());
    assert!(!builder.build().contains(&k1));
}

#[test]
fn singleton_stores_its_value_at_the_default_key_only() {
    let value: AnyValue = Arc::new(1);
    let map = HMap::singleton(Some(value.clone()));
    let stored = map.get(&DEFAULT_KEY).unwrap().as_ref().unwrap();
    assert!(Arc::ptr_eq(&value, stored));
    assert!(map.contains(&DEFAULT_KEY));
    assert!(map.get(&Key::<Option<AnyValue>>::of("DEFAULT")).is_err());
    assert!(HMap::singleton(None).get(&DEFAULT_KEY).unwrap().is_none());
}
