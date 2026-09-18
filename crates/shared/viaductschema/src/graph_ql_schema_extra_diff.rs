// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/GraphQLSchemaExtraDiff.kt
use std::collections::{HashMap, HashSet};
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 16
pub struct GraphQLSchemaExtraDiff {
    expected: GraphQLSchema,
    actual: GraphQLSchema,
    checker: FailureCollector,
    done: bool,
}

impl GraphQLSchemaExtraDiff {
    pub fn new(expected: GraphQLSchema, actual: GraphQLSchema, checker: FailureCollector) -> Self {
        Self { expected, actual, checker, done: false }
    }

    pub fn diff(&self) -> FailureCollector {
        if !self.done {
            compare_types();
            self.done = true;
        };
        return self.checker;
    }

    fn compare_types(&self) {
        let expected_types = self.expected.all_types_as_list.todo!("translate CallExpression at Kotlin line 43");
        let actual_types = self.actual.all_types_as_list.todo!("translate CallExpression at Kotlin line 44");
        let expected_type_map = expected_types.todo!("translate CallExpression at Kotlin line 46");
        let actual_type_map = actual_types.todo!("translate CallExpression at Kotlin line 47");
        let common_type_names = expected_type_map.keys.intersect(actual_type_map.keys);
        todo!("translate ForExpression at Kotlin line 52");
    }

    fn compare_object_type(&self, expected: GraphQLObjectType, actual: GraphQLObjectType) {
        let expected_fields = expected.field_definitions.todo!("translate CallExpression at Kotlin line 90");
        let actual_fields = actual.field_definitions.todo!("translate CallExpression at Kotlin line 91");
        todo!("translate ForExpression at Kotlin line 93");
    }

    fn compare_interface_type(&self, expected: GraphQLInterfaceType, actual: GraphQLInterfaceType) {
        let expected_fields = expected.field_definitions.todo!("translate CallExpression at Kotlin line 107");
        let actual_fields = actual.field_definitions.todo!("translate CallExpression at Kotlin line 108");
        todo!("translate ForExpression at Kotlin line 110");
    }

    fn compare_input_object_type(&self, expected: GraphQLInputObjectType, actual: GraphQLInputObjectType) {
        let expected_fields = expected.field_definitions.todo!("translate CallExpression at Kotlin line 124");
        let actual_fields = actual.field_definitions.todo!("translate CallExpression at Kotlin line 125");
        todo!("translate ForExpression at Kotlin line 127");
    }

    fn compare_enum_type(&self, expected: GraphQLEnumType, actual: GraphQLEnumType) {
        let expected_values = expected.values.todo!("translate CallExpression at Kotlin line 141");
        let actual_values = actual.values.todo!("translate CallExpression at Kotlin line 142");
        todo!("translate ForExpression at Kotlin line 144");
    }

    fn compare_field_definition(&self, expected: GraphQLFieldDefinition, actual: GraphQLFieldDefinition) {
        self.checker.is_equal_to(expected.is_deprecated, actual.is_deprecated, "FIELD_IS_DEPRECATED".to_owned());
        self.checker.is_equal_to(expected.deprecation_reason, actual.deprecation_reason, "FIELD_DEPRECATION_REASON".to_owned());
        let expected_args = expected.arguments.todo!("translate CallExpression at Kotlin line 171");
        let actual_args = actual.arguments.todo!("translate CallExpression at Kotlin line 172");
        todo!("translate ForExpression at Kotlin line 174");
    }

    fn compare_argument(&self, expected: GraphQLArgument, actual: GraphQLArgument) {
        self.checker.is_equal_to(expected.is_deprecated, actual.is_deprecated, "ARG_IS_DEPRECATED".to_owned());
        self.checker.is_equal_to(expected.deprecation_reason, actual.deprecation_reason, "ARG_DEPRECATION_REASON".to_owned());
        self.checker.is_equal_to(expected.has_set_default_value(), actual.has_set_default_value(), "ARG_HAS_DEFAULT_VALUE".to_owned());
        if expected.has_set_default_value() && actual.has_set_default_value() {
            let expected_default = expected.argument_default_value;
            let actual_default = actual.argument_default_value;
            compare_default_values(expected_default.value, actual_default.value, "ARG_DEFAULT_VALUE".to_owned());
        };
    }

    fn compare_input_object_field(&self, expected: GraphQLInputObjectField, actual: GraphQLInputObjectField) {
        self.checker.is_equal_to(expected.is_deprecated, actual.is_deprecated, "INPUT_FIELD_IS_DEPRECATED".to_owned());
        self.checker.is_equal_to(expected.deprecation_reason, actual.deprecation_reason, "INPUT_FIELD_DEPRECATION_REASON".to_owned());
        self.checker.is_equal_to(expected.has_set_default_value(), actual.has_set_default_value(), "INPUT_FIELD_HAS_DEFAULT_VALUE".to_owned());
        if expected.has_set_default_value() && actual.has_set_default_value() {
            let expected_default = expected.input_field_default_value;
            let actual_default = actual.input_field_default_value;
            compare_default_values(expected_default.value, actual_default.value, "INPUT_FIELD_DEFAULT_VALUE".to_owned());
        };
    }

    fn compare_enum_value(&self, expected: GraphQLEnumValueDefinition, actual: GraphQLEnumValueDefinition) {
        self.checker.is_equal_to(expected.is_deprecated, actual.is_deprecated, "ENUM_VALUE_IS_DEPRECATED".to_owned());
        self.checker.is_equal_to(expected.deprecation_reason, actual.deprecation_reason, "ENUM_VALUE_DEPRECATION_REASON".to_owned());
    }

    fn compare_default_values(&self, expected: Option<KotlinAny>, actual: Option<KotlinAny>, tag: String) {
        let expected_str = todo!("translate WhenExpression at Kotlin line 272");
        let actual_str = todo!("translate WhenExpression at Kotlin line 276");
        self.checker.is_equal_to(expected_str, actual_str, tag);
    }
}
