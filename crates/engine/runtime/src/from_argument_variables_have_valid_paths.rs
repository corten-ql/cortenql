// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/FromArgumentVariablesHaveValidPaths.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::variables_resolver::FromArgument;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::variables_resolver::Validated;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::coordinate::gj;
use crate::validator::Validator;
use vd_shared_graphql::value_extensions::collect_variable_usages;

// Kotlin line 16
pub struct FromArgumentVariablesHaveValidPaths {
    schema: EngineSchema,
}

impl FromArgumentVariablesHaveValidPaths {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }

    pub fn validate(&self, ctx: RequiredSelectionsValidationCtx) {
        if ctx.field_name == None {
            return;
        };
        ctx.required_selection_set_registry.get_required_selection_sets_for_field(ctx.type_name, ctx.field_name).todo!("translate CallExpression at Kotlin line 32");
    }

    fn validate_from_argument_variables(&self, coordinate: Coordinate, rss: RequiredSelectionSet) {
        let field_def = self.schema.schema.get_field_definition(coordinate.gj).unwrap_or_else(|| return);
        extract_from_argument_variables(rss.variables_resolvers).todo!("translate CallExpression at Kotlin line 44");
    }

    fn extract_from_argument_variables(&self, resolvers: Vec<VariablesResolver>) -> Vec<FromArgument> {
        return resolvers.todo!("translate CallExpression at Kotlin line 53");
    }

    fn validate_from_argument_variable(&self, coordinate: Coordinate, variable: FromArgument, field_def: GraphQLFieldDefinition, rss: RequiredSelectionSet) {
        if variable.path.is_empty() {
            todo!("map exception to Result at Kotlin line 70");
        };
        let first_path_segment = variable.path.first();
        let argument = field_def.arguments.todo!("translate CallExpression at Kotlin line 79");
        if argument == None {
            todo!("map exception to Result at Kotlin line 81");
        };
        let mut source_type = Type::new(argument.type_)::todo!("translate CallExpression at Kotlin line 89");
        let variable_usages = todo!("translate TryExpression at Kotlin line 99");
        variable_usages.todo!("translate CallExpression at Kotlin line 107");
    }

    fn build_type(&self, remaining_path: Vec<String>, current_path: Vec<String>, current_type: Type, coordinate: Coordinate, variable: FromArgument, field_def: GraphQLFieldDefinition) -> Type {
        if remaining_path.is_empty() {
            return current_type;
        };
        if current_type.type_.is_listish {
            todo!("map exception to Result at Kotlin line 140");
        };
        let field_name = remaining_path.first();
        let unwrapped_type = GraphQLTypeUtil::unwrap_all(current_type.type_);
        if todo!("translate IsExpression at Kotlin line 152") {
            todo!("map exception to Result at Kotlin line 153");
        };
        let field = unwrapped_type.get_field_definition(field_name);
        if field == None {
            todo!("map exception to Result at Kotlin line 163");
        };
        let next_type = current_type.copy(field.type_).todo!("translate CallExpression at Kotlin line 171");
        return build_type(remaining_path.drop(1), current_path + field_name, next_type, coordinate, variable, field_def);
    }
}
