// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/spi/FieldSelectivityProviderTest.kt
use std::collections::{HashMap, HashSet};
use crate::coordinate::Coordinate;

// Kotlin line 8
pub struct FieldSelectivityProviderTest {
    coordinate: Inferred,
}

impl FieldSelectivityProviderTest {
    pub fn new() -> Self {
        Self { coordinate: Coordinate::new("TestType".to_owned(), "testField".to_owned()) }
    }

    pub fn never_returns_false(&self) {
        assert_false(FieldSelectivityProvider::never::is_selective(self.coordinate));
    }

    pub fn always_returns_true(&self) {
        assert!(FieldSelectivityProvider::always::is_selective(self.coordinate));
    }

    pub fn or_always_or_never_returns_true(&self) {
        assert!((todo!("translate BinaryExpression at Kotlin line 23")).is_selective(self.coordinate));
    }

    pub fn or_never_or_always_returns_true(&self) {
        assert!((todo!("translate BinaryExpression at Kotlin line 28")).is_selective(self.coordinate));
    }

    pub fn or_never_or_never_returns_false(&self) {
        assert_false((todo!("translate BinaryExpression at Kotlin line 33")).is_selective(self.coordinate));
    }

    pub fn or_always_or_always_returns_true(&self) {
        assert!((todo!("translate BinaryExpression at Kotlin line 38")).is_selective(self.coordinate));
    }
}
