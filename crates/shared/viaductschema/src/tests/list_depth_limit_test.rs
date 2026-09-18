// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/ListDepthLimitTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct ListDepthLimitTest {

}

impl ListDepthLimitTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn list_depth_27_maximum_supported_depth(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 14").trim_indent();
        assert_round_trip(sdl);
    }

    pub fn list_depth_27_with_nullable_base_but_non_nullable_innermost_list(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 26").trim_indent();
        assert_round_trip(sdl);
    }
}
