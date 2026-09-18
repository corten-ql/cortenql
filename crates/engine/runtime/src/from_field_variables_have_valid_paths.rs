// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/FromFieldVariablesHaveValidPaths.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::variables_resolver::FromFieldVariablesResolver;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::coordinate::gj;
use crate::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;
use crate::engine_selection_set_extensions_oss::coord;
use crate::engine_selection_set_extensions_oss::relation;
use crate::validator::Validator;
use vd_shared_graphql::graph_ql_type_relations::GraphQLTypeRelation;
use vd_shared_graphql::value_extensions::VariableUsageInfo;
use vd_shared_graphql::value_extensions::collect_all_variable_usages;

// Kotlin line 20
pub struct FromFieldVariablesHaveValidPaths {
    schema: EngineSchema,
    engine_selection_set_factory: Inferred,
}

impl FromFieldVariablesHaveValidPaths {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema, engine_selection_set_factory: EngineSelectionSetFactoryImpl::new(schema) }
    }

    pub fn validate(&self, ctx: RequiredSelectionsValidationCtx) {
        let all_sets = if ctx.field_name != None {
            ctx.required_selection_set_registry.get_required_selection_sets_for_field(ctx.type_name, ctx.field_name);
        } else {
            ctx.required_selection_set_registry.get_required_selection_sets_for_type(ctx.type_name);
        };
        let coord = todo!("translate BinaryExpression at Kotlin line 43");
        let variable_resolvers_by_name = HashMap::new();
        let variable_source_by_name = HashMap::new();
        all_sets.todo!("translate CallExpression at Kotlin line 48");
        let variable_sinks_by_name: HashMap<String, Vec<VariableUsageInfo>> = all_sets.todo!("translate CallExpression at Kotlin line 74").group_by(todo!("translate LambdaExpression at Kotlin line 92"), todo!("translate LambdaExpression at Kotlin line 92"));
        variable_sinks_by_name.todo!("translate CallExpression at Kotlin line 94");
    }

    fn validate_from_field_variable(&self, coord: TypeOrFieldCoordinate, variable_name: String, selections: EngineSelectionSet, selection_path: Vec<String>, usage: VariableUsageInfo) {
        let location_type = Type::new(usage);
        let variable_type = build_variable_type(coord, variable_name, Type::new(GraphQLNonNull::non_null(self.schema.schema.get_type_as(selections.type_))), selections, selection_path);
        if !are_types_compatible(location_type, variable_type) {
            todo!("map exception to Result at Kotlin line 132");
        };
    }

    fn build_variable_type(&self, coord: TypeOrFieldCoordinate, variable_name: String, current_type: Type, selections: EngineSelectionSet, selection_path: Vec<String>, selection_path_index: i32) -> Type {
        let is_terminal = selection_path_index == selection_path.len() - 1;
        let segment = selection_path[selection_path_index];
        let selection = selections.selections().todo!("translate CallExpression at Kotlin line 157").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 158"));
        let selection_type = self.schema.schema.get_field_definition(selection.coord.gj).type_;
        if is_terminal {
            let unwrapped_selection_type = GraphQLTypeUtil::unwrap_all(selection_type);
            if todo!("translate IsExpression at Kotlin line 163") && todo!("translate IsExpression at Kotlin line 163") {
                todo!("map exception to Result at Kotlin line 164");
            };
        } else { if selection_type.is_listish {
            todo!("map exception to Result at Kotlin line 167");
        } };
        todo!("translate WhenExpression at Kotlin line 173");
        let new_effectively_nullable = current_type.effectively_nullable || GraphQLTypeUtil::is_nullable(selection_type);
        let new_resolved_type = Type::new(selection_type)::todo!("translate CallExpression at Kotlin line 185");
        return if is_terminal {
            new_resolved_type;
        } else {
            build_variable_type(coord, variable_name, new_resolved_type, selections.selection_set_for_selection(selection.type_condition, selection.selection_name), selection_path, selection_path_index + 1);
        };
    }
}
