// Ported from core/shared/apiannotations/src/main/kotlin/viaduct/apiannotations/VisibleForTest.kt

/// Marks API whose visibility was widened for tests.
///
/// Kotlin annotations have no Rust runtime counterpart. Stability is carried by
/// visibility and documentation, and this marker keeps the name addressable.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct VisibleForTest;
