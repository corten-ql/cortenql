// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/context/CallerTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct CallerTest {

}

impl CallerTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn coordinate_string_formats_the_graph_ql_field_coordinate(&self) {
        let caller = Caller::new("example-tenant".to_owned(), "Query".to_owned(), "listing".to_owned());
        assert_eq!("Query.listing".to_owned(), caller.coordinate_string);
    }

    pub fn coordinate_string_formats_a_type_level_caller(&self) {
        let caller = Caller::new("example-tenant".to_owned(), "Listing".to_owned(), None);
        assert_eq!("Listing".to_owned(), caller.coordinate_string);
    }
}
