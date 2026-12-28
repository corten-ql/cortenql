// Ported from EngineValueConvTest.kt
use apollo_compiler::ast::Type;
use apollo_compiler::Name;
use chrono::{DateTime, Utc};

use super::*;
use crate::api::input_value::InputValue;
use crate::api::output_value::OutputValue;
use crate::api::scalars::{BigDecimal, BigInteger, NaiveDate, OffsetTime};

fn ty(name: &str) -> Type {
    Type::Named(Name::new(name).unwrap())
}
/// Reads a value both as input and as output.
#[track_caller]
fn read<T: InputValue + OutputValue + PartialEq + std::fmt::Debug>(name: &str, value: JsonValue) -> Option<T> {
    let input = <T as InputValue>::read(&context(), &ty(name), &value).ok();
    let output = <T as OutputValue>::read(&context(), &ty(name), &value.into()).ok();
    assert_eq!(input, output);
    input
}
#[track_caller]
fn assert_same<T: InputValue + OutputValue + PartialEq + std::fmt::Debug>(name: &str, value: JsonValue) {
    let read = read::<T>(name, value.clone()).unwrap();
    assert_eq!(value, read.to_json(&context()).unwrap());
}

#[test]
fn numbers() {
    assert_same::<i32>("Int", json!(i32::MIN));
    assert_same::<i16>("Short", json!(i16::MAX));
    assert_same::<i8>("Byte", json!(i8::MIN));
    assert_same::<i64>("Long", json!(i64::MAX));
    assert_same::<f64>("Float", json!(0.1));
    assert_eq!(None, read::<i32>("Int", json!(i64::from(i32::MAX) + 1)));
    assert_eq!(None, read::<i8>("Byte", json!(128)));
    assert_error("cannot be converted", f64::NAN.to_json(&context()));
    for text in ["123456789012345678901234567890", "-1"] {
        assert_same::<BigInteger>("BigInteger", serde_json::from_str(text).unwrap());
        assert_eq!(text, text.parse::<BigInteger>().unwrap().to_string());
    }
    assert_same::<BigDecimal>("BigDecimal", serde_json::from_str("0.12345678901234567890").unwrap());
    assert!("1.5".parse::<BigInteger>().is_err());
    assert!("a".parse::<BigDecimal>().is_err());
    assert_eq!("5", BigDecimal::from(5).to_string());
}

#[test]
fn dates_and_times() {
    assert_same::<NaiveDate>("Date", json!("2024-02-29"));
    assert_same::<DateTime<Utc>>("DateTime", json!("2024-02-29T12:00:00Z"));
    assert_same::<DateTime<Utc>>("DateTime", json!("2024-02-29T12:00:00.123456789Z"));
    let with_offset = read::<DateTime<Utc>>("DateTime", json!("2024-02-29T01:30:00+02:00")).unwrap();
    assert_eq!(json!("2024-02-28T23:30:00Z"), with_offset.to_json(&context()).unwrap());
    for time in ["12:30:00Z", "12:30:00.500-08:00"] {
        assert_same::<OffsetTime>("Time", json!(time));
    }
    assert_eq!("23:15:00+01:00", "23:15+01".parse::<OffsetTime>().unwrap().to_string());
    let without_digits = read::<DateTime<Utc>>("DateTime", json!("2024-02-29T01:30:00.+02:00")).unwrap();
    assert_eq!(with_offset, without_digits);
    assert_eq!("23:15:10Z", "23:15:10.Z".parse::<OffsetTime>().unwrap().to_string());
    for wrong in [
        "",
        "12:30.Z",
        "12:30",
        "25:00Z",
        "12:30:00+x",
        "10:15+999999:00",
        "10:15+01:99",
        "10:15+19",
        "10:15+01:00:00:00",
        "10:15Z01",
        "10:15z01:30",
    ] {
        assert!(wrong.parse::<OffsetTime>().is_err(), "{wrong}");
    }
    assert_eq!(None, read::<NaiveDate>("Date", json!("tomorrow")));
}

#[test]
fn nulls_and_lists() {
    let non_null = |name: &str| ty(name).non_null();
    let list = |item: Type| Type::List(Box::new(item));
    let read = |ty: &Type, value: JsonValue| <Option<Vec<Option<i32>>> as InputValue>::read(&context(), ty, &value);
    let nullable = list(ty("Int"));
    assert_eq!(Some(vec![Some(1), None]), read(&nullable, json!([1, null])).unwrap());
    assert_eq!(None, read(&nullable, json!(null)).unwrap());
    let strict = list(non_null("Int")).non_null();
    assert_usage_error("Got null value for non-null type Int!", read(&strict, json!([1, null])));
    assert_usage_error("Got null value for non-null type [Int!]!", read(&strict, json!(null)));
    assert_usage_error("Got non-list value 5 for list type", read(&nullable, json!(5)));
}
