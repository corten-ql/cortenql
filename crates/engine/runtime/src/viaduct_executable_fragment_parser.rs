// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/fragment/ViaductExecutableFragmentParser.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::fragment::Fragment;
use vd_engine_api::cached_document_parser::CachedDocumentParser;

// Kotlin line 7
pub struct ViaductExecutableFragmentParser {

}

impl ViaductExecutableFragmentParser {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn parse(&self, fragment: Fragment) -> Document { CachedDocumentParser::parse_document(fragment.document) }
}
