// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/ResolvedEngineObjectDataTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::mocks::create_schema;
use vd_shared_errors::unset_field_exception::UnsetFieldException;

// Kotlin line 12
pub struct ResolvedEngineObjectDataTest {
    schema: Inferred,
    obj: Inferred,
}

impl ResolvedEngineObjectDataTest {
    pub fn new() -> Self {
        Self { schema: create_schema(todo!("translate StringTemplateExpression at Kotlin line 14").trim_indent()), obj: self.schema.schema.get_object_type("Obj".to_owned()) }
    }

    pub fn properties(&self) {
        let eod = ResolvedEngineObjectData::Builder::new(self.obj)::put("x".to_owned(), 1)::put("y".to_owned(), None)::build();
        assert_same(self.obj, eod.type_);
        assert_eq!(1, eod.get("x".to_owned()));
        assert_eq!(None, eod.get("y".to_owned()));
        todo!("translate CallExpression at Kotlin line 31");
        assert_eq!(None, eod.get_or_null("unset".to_owned()));
        assert_eq!(vec!["x".to_owned(), "y".to_owned()], eod.get_selections().to_list());
    }

    pub fn is_present_distinguishes_stored_null_from_an_unset_selection(&self) {
        let eod = ResolvedEngineObjectData::Builder::new(self.obj)::put("x".to_owned(), 1)::put("y".to_owned(), None)::build();
        assert!(eod.is_present("x".to_owned()));
        assert!(eod.is_present("y".to_owned()));
        assert_false(eod.is_present("unset".to_owned()));
    }

    pub fn builder_objects_constructed_by_builder_are_immutable(&self) {
        let builder = ResolvedEngineObjectData::Builder::new(self.obj)::put("x".to_owned(), 1);
        let eod1 = builder.build();
        let eod2 = builder.put("x".to_owned(), 2).build();
        assert_eq!(1, eod1.get("x".to_owned()));
        assert_eq!(2, eod2.get("x".to_owned()));
    }
}
