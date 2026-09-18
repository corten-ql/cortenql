// Ported from core/shared/apiannotations/src/main/kotlin/viaduct/apiannotations/AttributionContext.kt

/// Who a failure raised by the annotated code is attributed to.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttributionContext {
    TENANT,
    FRAMEWORK,
    INHERIT_CALLER,
}
