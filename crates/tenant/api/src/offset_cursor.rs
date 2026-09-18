// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/types/OffsetCursor.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_tenant_shared::offset_cursor_codec::OffsetCursorCodec;

// Kotlin line 6
pub struct OffsetCursor {
    pub value: String,
}

impl OffsetCursor {
    pub fn new(value: String) -> Self {
        Self { value }
    }

    pub fn to_offset(&self) -> i32 { OffsetCursorCodec::decode(self.value) }
}

pub struct OffsetCursor_Companion {

}

impl OffsetCursor_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_offset(&self, offset: i32) -> OffsetCursor { OffsetCursor::new(OffsetCursorCodec::encode(offset)) }

    pub fn is_valid(&self, cursor: String) -> bool { OffsetCursorCodec::is_valid(cursor) }
}
