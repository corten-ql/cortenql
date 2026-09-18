// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/FieldSelectivityProvider.kt
use std::collections::{HashMap, HashSet};
use crate::coordinate::Coordinate;

// Kotlin line 5
pub trait FieldSelectivityProvider {
    fn is_selective(&self, coordinate: Coordinate) -> bool;
    fn or(&self, other: FieldSelectivityProvider) -> FieldSelectivityProvider { todo!("translate CallExpression at Kotlin line 14") }
}

pub struct FieldSelectivityProvider_Companion {
    pub never: FieldSelectivityProvider,
    pub always: FieldSelectivityProvider,
}

impl FieldSelectivityProvider_Companion {
    pub fn new() -> Self {
        Self { never: Const::new(false), always: Const::new(true) }
    }
}

pub struct FieldSelectivityProvider_Const {
    value: bool,
}

impl FieldSelectivityProvider_Const {
    pub fn new(value: bool) -> Self {
        Self { value }
    }

    pub fn is_selective(&self, coordinate: Coordinate) -> bool { self.value }
}
