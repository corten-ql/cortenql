// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/GJSchemaCheck.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use crate::invariants::check_viaduct_schema_invariants;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 14
pub struct GJSchemaCheck {
    pub viaduct_schema: ViaductSchema,
    gj_schema: GraphQLSchema,
    check: FailureCollector,
    schema: SchemaWithData,
}

impl GJSchemaCheck {
    pub fn new(viaduct_schema: ViaductSchema, gj_schema: GraphQLSchema, check: FailureCollector) -> Self {
        Self { viaduct_schema, gj_schema, check, schema: todo!("derive property at Kotlin line 19") }
    }

    pub fn assert_empty(&self, separator: String) -> Inferred { self.check.assert_empty(separator) }

    fn check_agreement(&self) { todo!("translate CallExpression at Kotlin line 56") }

    fn check_agreement(&self) {
        self.check.is_equal_to(gj_def.name, name, "NAME_AGREEMENT".to_owned());
        if todo!("translate IsExpression at Kotlin line 60") {
            self.check.contains_exactly_elements_in((todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 62")).applied_directives.todo!("translate CallExpression at Kotlin line 62"), applied_directives.todo!("translate CallExpression at Kotlin line 76"), "APPLIED_DIRECTIVES_AGREE".to_owned());
        };
        self.check.push_context(self.name);
        todo!("translate WhenExpression at Kotlin line 82");
        self.check.pop_context();
    }

    fn convert_applied_directive_arg(&self, applied_directive: GraphQLAppliedDirective, arg_def: GraphQLArgument) -> Literal {
        let applied_arg = applied_directive.get_argument(arg_def.name);
        let type_ = self.schema.to_type_expr(arg_def.type_);
        let converted_value = todo!("translate WhenExpression at Kotlin line 176");
        return converted_value.unwrap_or_else(|| ViaductSchema::null::todo!("translate CallExpression at Kotlin line 181"));
    }

    fn check_default_value(&self, actual: HasDefaultValue, check: FailureCollector) {
        if !actual.has_default {
            check.todo!("translate CallExpression at Kotlin line 193");
        } else {
            check.todo!("translate CallExpression at Kotlin line 198").todo!("translate CallExpression at Kotlin line 200");
        };
    }

    fn check_field_invariants(&self) {
        todo!("translate ForExpression at Kotlin line 213");
    }

    fn check_directive_invariants(&self) {
        todo!("translate ForExpression at Kotlin line 229");
    }

    fn check_source_location_invariants(&self) {
        todo!("translate ForExpression at Kotlin line 239");
    }
}
