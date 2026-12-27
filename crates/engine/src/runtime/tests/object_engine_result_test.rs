// Ported from ObjectEngineResultImplTest.kt. The tests of `newFromMap` come with that function, which
// needs the query plan. What only concerns cells is in cell_test.rs.
use std::collections::HashSet;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;

use cortenql_errors::throwable::{IllegalStateException, Throwable};
use serde_json::json;

use super::{failure, key, key_with, object_type, plain_schema, TestException};
use crate::api::checker_result::{CheckerError, CheckerResult, CheckerResultContext};
use crate::api::engine_selection_set::FieldDirectives;
use crate::api::engine_value::EngineValue;
use crate::api::graphql_error::GraphQLError;
use crate::api::JsonMap;
use crate::runtime::cell::CellComputeException;
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldErrorsException, FieldResolutionResult};
use crate::runtime::execution::object_engine_result::{
    AlreadyResolvedException, Key, ObjectEngineResult, SlotValue, ACCESS_CHECK_SLOT, RAW_VALUE_SLOT,
};
use crate::runtime::value::Value;

fn object(is_pending: bool) -> ObjectEngineResult {
    let object_type = object_type(&plain_schema("type Query { test: String }"), "Query");
    if is_pending {
        ObjectEngineResult::new_pending(object_type)
    } else {
        ObjectEngineResult::new(object_type)
    }
}
fn raw(value: serde_json::Value) -> Arc<FieldResolutionResult> {
    let engine_result = EngineResult::Leaf(EngineValue::from(value));
    Arc::new(FieldResolutionResult { engine_result, ..Default::default() })
}
fn write(object: &ObjectEngineResult, key: &Key, result: &Arc<FieldResolutionResult>, check: SlotValue) {
    let value =
        object.compute_if_absent(key, || Ok([Value::Ready(SlotValue::Raw(result.clone())), Value::Ready(check)]));
    value.unwrap();
}
#[track_caller]
fn assert_raw(expected: &Arc<FieldResolutionResult>, actual: &SlotValue) {
    assert!(matches!(actual, SlotValue::Raw(result) if Arc::ptr_eq(expected, result)), "{actual:?}");
}

#[tokio::test]
async fn write_and_read() {
    let (object, test, value) = (object(false), key("test"), raw(json!("value")));
    let early = object.get_value(&test, RAW_VALUE_SLOT);
    assert!(matches!(early, Value::Pending(_)));
    write(&object, &test, &value, SlotValue::Checker(CheckerResult::Success));
    assert_raw(&value, &early.wait().await.unwrap());
    assert_raw(&value, &object.fetch(&test, RAW_VALUE_SLOT).await.unwrap());
    let check = object.fetch(&test, ACCESS_CHECK_SLOT).await.unwrap();
    assert!(matches!(check, SlotValue::Checker(CheckerResult::Success)));
    // The first value stays.
    write(&object, &test, &raw(json!("other")), SlotValue::Null);
    assert_raw(&value, &object.clone().fetch(&test, RAW_VALUE_SLOT).await.unwrap());
}

#[tokio::test]
async fn keys() {
    let object = object(false);
    let keys = [
        key("test"),
        key_with("test", Some("alias"), json!({})),
        key_with("test", None, json!({ "a": 1, "b": 2 })),
        key_with("test", None, json!({ "a": 2, "b": 2 })),
    ];
    let values: Vec<_> = keys.iter().map(|key| (key, raw(json!("value")))).collect();
    values.iter().for_each(|(key, value)| write(&object, key, value, SlotValue::Null));
    for (key, value) in values {
        assert_raw(&value, &object.fetch(key, RAW_VALUE_SLOT).await.unwrap());
    }
    assert_eq!(key("test"), key_with("test", Some("test"), json!({})));
    assert_eq!(keys[2], key_with("test", None, json!({ "b": 2, "a": 1 })));
    assert_eq!(1, HashSet::from([keys[2].clone(), key_with("test", None, json!({ "b": 2, "a": 1 }))]).len());
    assert_eq!(("test", "alias"), (key("test").response_key().as_str(), keys[1].response_key().as_str()));
}

#[tokio::test]
async fn failures() {
    let (object, test) = (object(false), key("test"));
    let failed = object.compute_if_absent(&test, || Err(TestException.into()));
    failure::<TestException>(failed);
    failure::<CellComputeException>(object.fetch(&test, RAW_VALUE_SLOT).await);
    // The field stays claimed.
    object.compute_if_absent(&test, || unreachable!()).unwrap();
}

#[test]
fn only_one_thread_computes() {
    const THREADS: usize = 8;
    for _ in 0..50 {
        let (object, start, count) = (object(false), Barrier::new(THREADS), AtomicUsize::new(0));
        thread::scope(|scope| {
            for _ in 0..THREADS {
                scope.spawn(|| {
                    start.wait();
                    let value = object.compute_if_absent(&key("test"), || {
                        count.fetch_add(1, Ordering::Relaxed);
                        Ok([Value::Ready(SlotValue::Raw(raw(json!("value")))), Value::Ready(SlotValue::Null)])
                    });
                    let value = futures_util::FutureExt::now_or_never(value.unwrap().wait());
                    assert!(value.is_none_or(|value| matches!(value, Ok(SlotValue::Raw(_)))));
                });
            }
        });
        assert_eq!(1, count.into_inner());
    }
}

#[tokio::test]
async fn pending_objects() {
    let (failed, test, value) = (object(true), key("test"), raw(json!("value")));
    failure::<IllegalStateException>(failed.is_resolved_to_null());
    write(&failed, &test, &value, SlotValue::Checker(CheckerResult::Success));
    assert_raw(&value, &failed.fetch(&test, RAW_VALUE_SLOT).await.unwrap());

    let cause = Throwable::new(TestException);
    failed.resolve_exceptionally(cause.clone()).unwrap();
    failed.resolve_exceptionally(cause.clone()).unwrap();
    for slot in [RAW_VALUE_SLOT, ACCESS_CHECK_SLOT] {
        assert_eq!(cause, failed.fetch(&test, slot).await.unwrap_err());
    }
    assert_raw(&value, &failed.cell_optimistically(&test).fetch(RAW_VALUE_SLOT).await.unwrap());
    assert_eq!(Some(cause), failed.resolved_exception().await);

    let null = object(true);
    write(&null, &test, &value, SlotValue::Null);
    null.resolve_to_null().unwrap();
    assert!(null.is_resolved_to_null().unwrap() && null.resolved_exception().await.is_none());
    assert!(matches!(null.fetch(&test, RAW_VALUE_SLOT).await.unwrap(), SlotValue::Null));

    let resolved = object(true);
    let (exception, ()) = tokio::join!(resolved.resolved_exception(), async { resolved.resolve_to_value().unwrap() });
    assert!(exception.is_none() && !resolved.is_resolved_to_null().unwrap());
    assert!(!object(false).is_resolved_to_null().unwrap());
}

#[test]
fn objects_are_resolved_once() {
    let resolve = [
        |object: &ObjectEngineResult| object.resolve_to_value(),
        |object: &ObjectEngineResult| object.resolve_to_null(),
        |object: &ObjectEngineResult| object.resolve_exceptionally(TestException.into()),
    ];
    let expected = [
        [None, Some("Invariant: already resolved with VALUE"), Some("Invariant: already resolved")],
        [Some("Invariant: already resolved to null"), None, Some("Invariant: already resolved")],
        [
            Some("Invariant: already resolved exceptionally"),
            Some("Invariant: already resolved exceptionally"),
            Some("Invariant: already resolved"),
        ],
    ];
    for (first, expected) in resolve.iter().zip(expected) {
        for (second, expected) in resolve.iter().zip(expected) {
            let object = object(true);
            first(&object).unwrap();
            match expected {
                None => second(&object).unwrap(),
                Some(expected) => {
                    assert_eq!(expected, (*failure::<AlreadyResolvedException>(second(&object))).to_string());
                }
            }
        }
    }
}

pub(super) struct Denied;
impl CheckerError for Denied {
    fn error(&self) -> Throwable {
        TestException.into()
    }
    fn is_error_for_resolver(&self, context: &CheckerResultContext) -> bool {
        let directives = context.field_directives.as_ref();
        !directives.is_some_and(|directives| directives.has_directive("bypassPolicyCheck", None).unwrap())
    }
    fn combine(self: Arc<Self>, _: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        self
    }
}
struct Bypass;
impl FieldDirectives for Bypass {
    fn has_directive(&self, name: &str, _: Option<&dyn Fn(&JsonMap) -> bool>) -> Result<bool, Throwable> {
        Ok(name == "bypassPolicyCheck")
    }
}

#[tokio::test]
async fn fetch_for_resolver() {
    let test = key("test");
    let with = |result: &Arc<FieldResolutionResult>, check| {
        let object = object(false);
        write(&object, &test, result, check);
        object
    };
    let denied = || SlotValue::Checker(CheckerResult::Error(Arc::new(Denied)));
    let value = raw(json!("value"));
    for check in [SlotValue::Null, SlotValue::Checker(CheckerResult::Success)] {
        let result = with(&value, check).fetch_for_resolver(&test, None).await.unwrap();
        assert!(Arc::ptr_eq(&value, &result));
    }
    failure::<TestException>(with(&value, denied()).fetch_for_resolver(&test, None).await);
    let bypassed = with(&value, denied()).fetch_for_resolver(&test, Some(Arc::new(Bypass))).await;
    assert!(Arc::ptr_eq(&value, &bypassed.unwrap()));

    // Without access, nobody sees the errors of the field.
    let errors = vec![GraphQLError::new("field error")];
    let result = Arc::new(FieldResolutionResult::from_errors(errors.clone()));
    failure::<TestException>(with(&result, denied()).fetch_for_resolver(&test, None).await);
    let allowed = SlotValue::Checker(CheckerResult::Success);
    let error = failure::<FieldErrorsException>(with(&result, allowed).fetch_for_resolver(&test, None).await);
    assert_eq!(errors, error.downcast_ref::<FieldErrorsException>().unwrap().errors);

    let swapped = with(&value, SlotValue::Raw(value.clone())).fetch_for_resolver(&test, None).await;
    failure::<IllegalStateException>(swapped);
}

/// Only the start of large arguments is hashed.
#[test]
fn keys_with_large_arguments() {
    let hash = |key: &Key| BuildHasherDefault::<DefaultHasher>::default().hash_one(key);
    let key = |arguments: serde_json::Value| {
        let serde_json::Value::Object(arguments) = arguments else { panic!() };
        Key::new(apollo_compiler::name!("a"), None, arguments)
    };
    let long = "x".repeat(5_000);
    let (one, other) = (key(json!({"text": long, "n": [1, 2]})), key(json!({"n": [1, 2], "text": long})));
    assert_eq!(one, other);
    assert_eq!(hash(&one), hash(&other));
    for (one, other) in [
        (json!({"text": long.clone() + "a"}), json!({"text": long.clone() + "b"})),
        (json!({"list": vec![1; 5_000]}), json!({"list": ([vec![1; 4_999], vec![2]].concat())})),
    ] {
        let (one, other) = (key(one), key(other));
        assert_ne!(one, other);
        assert_eq!(hash(&one), hash(&other), "the end is not looked at");
    }
    assert_ne!(hash(&key(json!({"a": {"b": "1"}}))), hash(&key(json!({"a": {"b": "2"}}))));
}
