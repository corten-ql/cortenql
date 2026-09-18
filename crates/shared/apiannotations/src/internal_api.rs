// Ported from core/shared/apiannotations/src/main/kotlin/viaduct/apiannotations/InternalApi.kt

/// Marks API that is internal to Viaduct.
///
/// Kotlin annotations have no Rust runtime counterpart. Stability is carried by
/// visibility and documentation, and this marker keeps the name addressable.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct InternalApi;
