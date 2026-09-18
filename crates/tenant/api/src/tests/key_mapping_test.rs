// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/KeyMappingTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_selection_set;
use vd_engine_api::selections_parser::SelectionsParser;

// Kotlin line 11
pub struct KeyMappingTest {

}

impl KeyMappingTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn key_mapping_map_identity(&self) {
        let m = KeyMapping::map::identity;
        assert_eq!(vec!["key".to_owned()], m.forward("key".to_owned()));
        assert_eq!(vec!["key".to_owned()], m.invert("key".to_owned()));
    }

    pub fn key_mapping_map_throws_illegal_argument_selection_when_selection_set_required_by_key_mapping_but_not_supplied(&self) {
        todo!("translate CallExpression at Kotlin line 21");
        todo!("translate CallExpression at Kotlin line 26");
        todo!("translate CallExpression at Kotlin line 33");
    }

    pub fn key_mapping_map_generates_maps_for_selections(&self) {
        let ss = create_engine_selection_set(SelectionsParser::parse("Obj".to_owned(), "a, b1:b, b2:b".to_owned()), MockSchema::mk("type Obj { a:Int, b: Int, c: Obj }".to_owned()), HashMap::new());
        let map = KeyMapping::map(KeyMapping::field_name_to_selection, ss);
        assert_eq!(vec!["a".to_owned()], map.forward("a".to_owned()));
        assert_eq!(vec!["b1".to_owned(), "b2".to_owned()], map.forward("b".to_owned()));
        assert_eq!(vec!["b".to_owned()], map.invert("b1".to_owned()));
        assert_eq!(vec!["b".to_owned()], map.invert("b2".to_owned()));
    }
}
