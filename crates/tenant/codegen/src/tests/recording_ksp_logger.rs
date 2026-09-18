// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/ksp/RecordingKspLogger.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct RecordingKspLogger {
    pub loggings: Inferred,
    pub infos: Inferred,
    pub warns: Inferred,
    pub errors: Inferred,
}

impl RecordingKspLogger {
    pub fn new() -> Self {
        Self { loggings: vec![], infos: vec![], warns: vec![], errors: vec![] }
    }

    pub fn logging(&self, message: String, symbol: Option<KSNode>) {
        self.loggings += message;
    }

    pub fn info(&self, message: String, symbol: Option<KSNode>) {
        self.infos += message;
    }

    pub fn warn(&self, message: String, symbol: Option<KSNode>) {
        self.warns += message;
    }

    pub fn error(&self, message: String, symbol: Option<KSNode>) {
        self.errors += message;
    }

    pub fn exception(&self, e: KotlinError) {
        self.errors += e.to_string();
    }
}
