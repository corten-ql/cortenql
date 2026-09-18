// Ported from core/shared/apiannotations/src/main/kotlin/viaduct/apiannotations/Attribution.kt
use crate::attribution_context::AttributionContext;

/// Declares the attribution of a piece of code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Attribution {
    pub value: AttributionContext,
}

impl Attribution {
    pub const fn new(value: AttributionContext) -> Self {
        Self { value }
    }
}
