// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/RootTypeFactoryContract.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 11
pub fn schema_def_plus_alternatives() -> String { todo!("translate StringTemplateExpression at Kotlin line 11").trim_indent() }

// Kotlin line 28
pub trait RootTypeFactoryContractForBoth {
    fn make_schema(&self, schema: String) -> ViaductSchema;
    fn schema_def_works(&self) {
        make_schema(schema_def_plus_alternatives).todo!("translate CallExpression at Kotlin line 38");
    }
}

// Kotlin line 46
pub fn defaults_plus_alternatives() -> String { todo!("translate StringTemplateExpression at Kotlin line 46").trim_indent() }

// Kotlin line 55
pub fn schema_plus_defaults_plus_alternatives() -> String { todo!("translate StringTemplateExpression at Kotlin line 55").trim_indent() }

// Kotlin line 65
pub fn schema_def_with_missing_names() -> String { todo!("translate StringTemplateExpression at Kotlin line 65").trim_indent() }

// Kotlin line 76
pub fn schema_def_with_non_object_types() -> String { todo!("translate StringTemplateExpression at Kotlin line 76").trim_indent() }

// Kotlin line 90
pub trait RootTypeFactoryContractForRaw {
    fn defaults_work(&self) {
        make_schema(defaults_plus_alternatives).todo!("translate CallExpression at Kotlin line 95");
    }
    fn schema_def_takes_precedence_over_defaults(&self) {
        make_schema(schema_plus_defaults_plus_alternatives).todo!("translate CallExpression at Kotlin line 105");
    }
    fn missing_names_from_schema_def_fail(&self) {
        let check = FailureCollector::new();
        check.todo!("translate CallExpression at Kotlin line 117");
        check.assert_empty("\n".to_owned());
    }
    fn non_object_type_from_schema_def_fail(&self) {
        let check = FailureCollector::new();
        check.todo!("translate CallExpression at Kotlin line 126");
        check.assert_empty("\n".to_owned());
    }
    fn no_schema_def_and_no_defaults_yields_null_root_types(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 134").trim_indent();
        make_schema(schema).todo!("translate CallExpression at Kotlin line 138");
    }
}
