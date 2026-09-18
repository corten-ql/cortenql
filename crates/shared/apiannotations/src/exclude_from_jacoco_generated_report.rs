// Ported from core/shared/apiannotations/src/main/kotlin/viaduct/apiannotations/ExcludeFromJacocoGeneratedReport.kt

/// Marks code excluded from coverage reports.
///
/// Kotlin annotations have no Rust runtime counterpart. Stability is carried by
/// visibility and documentation, and this marker keeps the name addressable.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct ExcludeFromJacocoGeneratedReport;
