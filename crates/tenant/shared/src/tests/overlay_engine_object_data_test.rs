// Draft only. Source core/tenant/shared/src/test/kotlin/viaduct/tenant/runtime/jvm/OverlayEngineObjectDataTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::tests::mocks::MockSchema;
use vd_shared_errors::unset_field_exception::UnsetFieldException;

// Kotlin line 12
pub struct OverlayEngineObjectDataTest {
    schema: Inferred,
    test_type: Inferred,
}

impl OverlayEngineObjectDataTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 15").trim_indent()), test_type: self.schema.schema.get_object_type("TestType".to_owned()) }
    }

    pub fn fetch_returns_overlay_value_when_present(&self) { todo!("translate CallExpression at Kotlin line 39") }

    pub fn fetch_falls_back_to_base_when_not_in_overlay(&self) { todo!("translate CallExpression at Kotlin line 55") }

    pub fn fetch_throws_when_field_not_in_overlay_or_base(&self) { todo!("translate CallExpression at Kotlin line 70") }

    pub fn fetch_overlay_null_overrides_base_non_null_value(&self) { todo!("translate CallExpression at Kotlin line 85") }

    pub fn fetch_or_null_returns_overlay_value_when_present(&self) { todo!("translate CallExpression at Kotlin line 101") }

    pub fn fetch_or_null_falls_back_to_base_when_not_in_overlay(&self) { todo!("translate CallExpression at Kotlin line 117") }

    pub fn fetch_or_null_returns_null_when_not_in_overlay_or_base(&self) { todo!("translate CallExpression at Kotlin line 132") }

    pub fn is_present_combines_overlay_and_base_presence_including_explicit_null(&self) {
        let base = ResolvedEngineObjectData::Builder::new(self.test_type)::put(FIELD_1, BASE_VALUE)::build();
        let overlay = ResolvedEngineObjectData::Builder::new(self.test_type)::put(FIELD_2, None)::build();
        let combined = OverlayEngineObjectData::new(overlay, base);
        Assertions::assert!(combined.is_present(FIELD_1));
        Assertions::assert!(combined.is_present(FIELD_2));
        Assertions::assert_false(combined.is_present(FIELD_3));
    }

    pub fn present_selection_omitted_from_overlay_enumeration_masks_base_value(&self) {
        let base = ResolvedEngineObjectData::Builder::new(self.test_type)::put(FIELD_1, BASE_VALUE)::build();
        let empty_overlay = ResolvedEngineObjectData::Builder::new(self.test_type)::build();
        let overlay = todo!("translate ObjectLiteralExpression at Kotlin line 166");
        let combined = OverlayEngineObjectData::new(overlay, base);
        Assertions::assert_null(combined.get(FIELD_1));
        Assertions::assert_null(combined.get_or_null(FIELD_1));
    }

    pub fn fetch_selections_returns_union_of_overlay_and_base_selections(&self) { todo!("translate CallExpression at Kotlin line 182") }

    pub fn multiple_field_overrides_work_correctly(&self) { todo!("translate CallExpression at Kotlin line 201") }

    pub fn construction_and_overrides_never_read_or_enumerate_the_base(&self) { todo!("translate CallExpression at Kotlin line 222") }
}

pub struct OverlayEngineObjectDataTest_Companion {
    overlay_value: String,
    base_value: String,
    field_1: String,
    field_2: String,
    field_3: String,
}

impl OverlayEngineObjectDataTest_Companion {
    pub fn new() -> Self {
        Self { overlay_value: "overlay_value".to_owned(), base_value: "base_value".to_owned(), field_1: "field1".to_owned(), field_2: "field2".to_owned(), field_3: "field3".to_owned() }
    }
}
