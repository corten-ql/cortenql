// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/DirectiveOrderingRoundTripTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct DirectiveOrderingRoundTripTest {

}

impl DirectiveOrderingRoundTripTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn round_trip_with_reverse_alphabetical_directive_dependencies_and_defaults(&self) {
        assert_round_trip(todo!("translate StringTemplateExpression at Kotlin line 36").trim_indent());
    }

    pub fn round_trip_with_reverse_alphabetical_dependencies_and_explicit_values(&self) {
        assert_round_trip(todo!("translate StringTemplateExpression at Kotlin line 66").trim_indent());
    }

    pub fn round_trip_with_diamond_dependency_and_defaults(&self) {
        assert_round_trip(todo!("translate StringTemplateExpression at Kotlin line 97").trim_indent());
    }

    pub fn round_trip_with_applied_directives_on_types_using_defaults(&self) {
        assert_round_trip(todo!("translate StringTemplateExpression at Kotlin line 132").trim_indent());
    }

    pub fn round_trip_with_nullable_args_and_no_defaults(&self) {
        assert_round_trip(todo!("translate StringTemplateExpression at Kotlin line 158").trim_indent());
    }

    pub fn round_trip_with_complex_nested_directive_dependencies(&self) {
        assert_round_trip(todo!("translate StringTemplateExpression at Kotlin line 180").trim_indent());
    }
}
