// Draft only. Source core/shared/mapping/src/test/kotlin/viaduct/mapping/graphql/IRTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;
use vd_shared_arbitrary::configs::GenInterfaceStubsIfNeeded;
use vd_shared_arbitrary::graph_ql_strings::graph_ql_name;
use crate::tests::domain_validator::DomainValidator;

// Kotlin line 37
pub struct IRTest {

}

impl IRTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn ir_object_to_ir(&self) {
        assert_eq!(Conv::identity(), IR::conv);
    }

    pub fn boolean(&self) { todo!("translate CallExpression at Kotlin line 45") }

    pub fn number_int(&self) { todo!("translate CallExpression at Kotlin line 53") }

    pub fn number_big_integer(&self) { todo!("translate CallExpression at Kotlin line 62") }

    pub fn number_float(&self) { todo!("translate CallExpression at Kotlin line 71") }

    pub fn number_double(&self) { todo!("translate CallExpression at Kotlin line 82") }

    pub fn number_bigdecimal(&self) { todo!("translate CallExpression at Kotlin line 93") }

    pub fn number_long(&self) { todo!("translate CallExpression at Kotlin line 102") }

    pub fn number_short(&self) { todo!("translate CallExpression at Kotlin line 111") }

    pub fn number_byte(&self) { todo!("translate CallExpression at Kotlin line 120") }

    pub fn string(&self) { todo!("translate CallExpression at Kotlin line 129") }

    pub fn list(&self) { todo!("translate CallExpression at Kotlin line 135") }

    pub fn list_vararg_ctor(&self) {
        assert_eq!(IR::value::List::new(vec![]), IR::value::List::new());
        assert_eq!(IR::value::List::new(vec![IR::value::Number::new(1), IR::value::null]), IR::value::List::new(IR::value::Number::new(1), IR::value::null));
    }

    pub fn time_instant(&self) { todo!("translate CallExpression at Kotlin line 161") }

    pub fn time_local_date(&self) { todo!("translate CallExpression at Kotlin line 170") }

    pub fn time_offset_time(&self) { todo!("translate CallExpression at Kotlin line 179") }

    pub fn null(&self) {
        assert_same(IR::value::null, IR::value::null);
        assert_eq!("NULL".to_owned(), IR::value::null::to_string());
    }

    pub fn object(&self) { todo!("translate CallExpression at Kotlin line 197") }

    pub fn object_vararg_ctor(&self) {
        assert_eq!(IR::value::Object::new("Obj".to_owned(), HashMap::new()), IR::value::Object::new("Obj".to_owned()));
        assert_eq!(IR::value::Object::new("Obj".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 219"), todo!("translate BinaryExpression at Kotlin line 219"))), IR::value::Object::new("Obj".to_owned(), todo!("translate BinaryExpression at Kotlin line 223"), todo!("translate BinaryExpression at Kotlin line 224")));
    }

    pub fn valid_for_all_objects(&self) { todo!("translate CallExpression at Kotlin line 231") }
}
