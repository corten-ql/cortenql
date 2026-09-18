// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ArbitraryConformanceTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::checked_arb::CheckedArb;
use vd_shared_arbitrary::config::CompoundingWeight;
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::tests::deep_arb_suite::DeepArbSuite;
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;
use vd_shared_arbitrary::arb_ext::flatten;
use vd_shared_arbitrary::checked_arb::with_check;
use vd_shared_arbitrary::configs::EnumTypeSize;
use vd_shared_arbitrary::configs::FragmentSpreadWeight;
use vd_shared_arbitrary::configs::GenInterfaceStubsIfNeeded;
use vd_shared_arbitrary::configs::InputObjectTypeSize;
use vd_shared_arbitrary::configs::ListValueSize;
use vd_shared_arbitrary::configs::ObjectTypeSize;
use vd_shared_arbitrary::configs::OperationCount;
use vd_shared_arbitrary::configs::ResolverExceptionWeight;
use vd_shared_arbitrary::configs::SchemaSize;

// Kotlin line 37
pub struct ArbitraryConformanceTest {
    pub cfg: Inferred,
}

impl ArbitraryConformanceTest {
    pub fn new() -> Self {
        Self { cfg: Config::default }
    }

    pub fn trivial_schema_conformance(&self) {
        todo!("translate CallExpression at Kotlin line 81");
    }

    pub fn simple_schema_conformance(&self) {
        todo!("translate CallExpression at Kotlin line 88");
    }

    pub fn mutation_schema(&self) {
        todo!("translate CallExpression at Kotlin line 102");
    }

    pub fn trivial_schema_re_execute_document_with_different_variables(&self) {
        todo!("translate CallExpression at Kotlin line 116");
    }

    pub fn field_merging_objects(&self) {
        todo!("translate CallExpression at Kotlin line 131");
    }

    pub fn field_merging_fragments(&self) {
        let cfg = cfg + (todo!("translate BinaryExpression at Kotlin line 138")) + (todo!("translate BinaryExpression at Kotlin line 138"));
        todo!("translate CallExpression at Kotlin line 139");
    }

    pub fn field_errors(&self) {
        let cfg = cfg + (todo!("translate BinaryExpression at Kotlin line 146"));
        todo!("translate CallExpression at Kotlin line 147");
    }

    pub fn field_merging_unions(&self) {
        todo!("translate CallExpression at Kotlin line 154");
    }

    pub fn field_merging_interfaces(&self) {
        todo!("translate CallExpression at Kotlin line 169");
    }

    pub fn field_merging_overlapping_unrelated_interfaces(&self) {
        todo!("translate CallExpression at Kotlin line 191");
    }

    pub fn input_conformance(&self) {
        todo!("translate CallExpression at Kotlin line 205");
    }

    pub fn complex_schema_conforms(&self) {
        todo!("translate CallExpression at Kotlin line 217");
    }

    pub fn oneof(&self) {
        todo!("translate CallExpression at Kotlin line 239");
    }
}

pub struct ArbitraryConformanceTest_ArbArbArb {
    deep_config: Inferred,
    pub comparator: Inferred,
    pub checked_arb: CheckedArb<(GraphQLSchema, i64)>,
}

impl ArbitraryConformanceTest_ArbArbArb {
    pub fn new() -> Self {
        Self { deep_config: cfg + (todo!("translate BinaryExpression at Kotlin line 254")) + (todo!("translate BinaryExpression at Kotlin line 255")) + (todo!("translate BinaryExpression at Kotlin line 256")) + (todo!("translate BinaryExpression at Kotlin line 257")) + (todo!("translate BinaryExpression at Kotlin line 258")) + (todo!("translate BinaryExpression at Kotlin line 259")), comparator: todo!("translate CallExpression at Kotlin line 261"), checked_arb: todo!("translate CallExpression at Kotlin line 266").todo!("translate CallExpression at Kotlin line 268") }
    }
}
