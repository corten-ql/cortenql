// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/ConvUtilsTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_selection_set;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::conv_memo::ConvMemo;

// Kotlin line 23
pub struct ConvUtilsTest {

}

impl ConvUtilsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn conv_memo_memoize_if_false(&self) {
        let memo = ConvMemo::new();
        let conv1 = memo.todo!("translate CallExpression at Kotlin line 28");
        let conv2 = memo.todo!("translate CallExpression at Kotlin line 31");
        memo.resolve_refs();
        assert_false(todo!("translate BinaryExpression at Kotlin line 36"));
    }

    pub fn conv_memo_memoize_if_true(&self) {
        let memo = ConvMemo::new();
        let conv1 = memo.todo!("translate CallExpression at Kotlin line 43");
        let conv2 = memo.todo!("translate CallExpression at Kotlin line 46");
        memo.resolve_refs();
        assert_same(conv1, conv2);
    }

    pub fn graph_ql_type_supports_selections(&self) { todo!("translate CallExpression at Kotlin line 56") }

    pub fn graph_ql_composite_type_mappable_fields(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 96").trim_indent());
        assert_eq!(set_of("__typename".to_owned()), schema.schema.get_type_as("Union".to_owned()).mappable_fields.todo!("translate CallExpression at Kotlin line 108").to_set());
        assert_eq!(set_of("__typename".to_owned(), "x".to_owned(), "y".to_owned()), schema.schema.get_object_type("Obj".to_owned()).mappable_fields.todo!("translate CallExpression at Kotlin line 115").to_set());
        assert_eq!(set_of("__typename".to_owned(), "x".to_owned()), schema.schema.get_type_as("Interface".to_owned()).mappable_fields.todo!("translate CallExpression at Kotlin line 122").to_set());
    }

    pub fn mk_selection_convs_map_is_keyed_by_field_name_when_selection_set_is_null(&self) {
        let schema = MockSchema::mk("type Obj { x:Int }".to_owned());
        let map = todo!("translate CallExpression at Kotlin line 129");
        assert_eq!(set_of("x".to_owned(), "__typename".to_owned()), map.keys);
    }

    pub fn mk_selection_convs_map_is_keyed_by_selection_name_when_selection_set_is_non_null(&self) {
        let schema = MockSchema::mk("type Obj { x:Int }".to_owned());
        let map = todo!("translate CallExpression at Kotlin line 142");
        assert_eq!(set_of("x1".to_owned(), "x2".to_owned(), "type1".to_owned(), "type2".to_owned()), map.keys);
    }
}
