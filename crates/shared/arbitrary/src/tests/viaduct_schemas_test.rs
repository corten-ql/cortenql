// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/ViaductSchemasTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_viaductschema::invariants::check_viaduct_schema_invariants;

// Kotlin line 17
pub struct ViaductSchemasTest {

}

impl ViaductSchemasTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn arb_viaduct_schema(&self) { todo!("translate CallExpression at Kotlin line 20") }

    pub fn arb_viaduct_schema_covers_every_type_type(&self) { todo!("translate CallExpression at Kotlin line 28") }

    pub fn arb_viaduct_schema_generates_valid_v_schema(&self) { todo!("translate CallExpression at Kotlin line 49") }

    pub fn undeclared_namespace_type_weight(&self) { todo!("translate CallExpression at Kotlin line 58") }

    pub fn add_namespace_types_rejects_operation_roots(&self) { todo!("translate CallExpression at Kotlin line 90") }

    pub fn add_namespace_types_ignores_unreachable_types(&self) { todo!("translate CallExpression at Kotlin line 109") }

    pub fn add_namespace_types_ignores_interface_implementations(&self) { todo!("translate CallExpression at Kotlin line 129") }

    pub fn add_namespace_types_extends_declared_namespaces(&self) { todo!("translate CallExpression at Kotlin line 147") }
}
