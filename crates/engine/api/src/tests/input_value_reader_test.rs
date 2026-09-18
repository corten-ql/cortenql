// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/InputValueReaderTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct InputValueReaderTest {

}

impl InputValueReaderTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn mk(&self, path: String) -> Inferred { InputValueReader::new(path.split(".".to_owned())) }

    pub fn empty(&self) {
        todo!("translate CallExpression at Kotlin line 15");
        assert_null(mk("x".to_owned()).read(HashMap::new()));
    }

    pub fn single_element_paths(&self) {
        assert_eq!(1, mk("x".to_owned()).read(map_of(todo!("translate BinaryExpression at Kotlin line 30"))));
        assert_eq!(vec![1], mk("x".to_owned()).read(map_of(todo!("translate BinaryExpression at Kotlin line 36"))));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 41")), mk("x".to_owned()).read(map_of(todo!("translate BinaryExpression at Kotlin line 42"))));
    }

    pub fn multi_element_paths(&self) {
        assert_eq!(1, mk("x.y.z".to_owned()).read(map_of(todo!("translate BinaryExpression at Kotlin line 51"))));
        assert_eq!(vec![1], mk("x.y.z".to_owned()).read(map_of(todo!("translate BinaryExpression at Kotlin line 57"))));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 62")), mk("x.y.z".to_owned()).read(map_of(todo!("translate BinaryExpression at Kotlin line 63"))));
    }

    pub fn traverse_through_a_non_map(&self) {
        todo!("translate CallExpression at Kotlin line 70");
        todo!("translate CallExpression at Kotlin line 75");
        assert_null(mk("x.y".to_owned()).read(map_of(todo!("translate BinaryExpression at Kotlin line 81"))));
    }
}
