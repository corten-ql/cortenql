// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/collections/Option.kt

/// Upstream adds its own `Option` because a Kotlin `T?` cannot hold "present but null".
/// Rust's `Option` nests, so the three states are `None`, `Some(None)` and
/// `Some(Some(value))`.
///
/// | Kotlin | Rust |
/// |---|---|
/// | `Option(value)` | the value's own `Option<T>` |
/// | `getOrNull()` | `as_ref()` |
/// | `map`, `flatMap` | `map`, `and_then` |
/// | `toList()`, `forEach` | `into_iter()` |
/// | `value in option` | `is_some_and(\|v\| v == value)` |
pub use std::option::Option;

#[cfg(test)]
mod tests {
    #[test]
    fn missing_null_and_value_are_distinct() {
        let (missing, null, value): (Option<Option<i32>>, _, _) = (None, Some(None), Some(Some(1)));
        assert!(missing != null && null != value && missing != value);
        assert_eq!(Some(true), null.map(|v: Option<i32>| v.is_none()));
        assert_eq!(None, missing.map(|v| v.is_none()));
    }
}
