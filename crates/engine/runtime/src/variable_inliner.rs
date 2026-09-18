// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/VariableInliner.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 27
pub struct VariableInliner {
    schema: EngineSchema,
    variables: CoercedVariables,
    ctx: GraphQLContext,
    locale: Locale,
    field_argument_definitions: Vec<GraphQLArgument>,
}

impl VariableInliner {
    pub fn new(schema: EngineSchema, variables: CoercedVariables, ctx: GraphQLContext, locale: Locale, field_argument_definitions: Vec<GraphQLArgument>) -> Self {
        Self { schema, variables, ctx, locale, field_argument_definitions }
    }

    pub fn shallow_inline(&self, field: CollectedField) -> CollectedField {
        let mut changed = false;
        let fields = field.occurrences.todo!("translate CallExpression at Kotlin line 58");
        return if changed { field.with_occurrences(fields) } else { field };
    }

    pub fn shallow_inline(&self, field: GJField) -> GJField {
        let has_variable_references = field.arguments.todo!("translate CallExpression at Kotlin line 71") || field.directives.todo!("translate CallExpression at Kotlin line 72");
        if !has_variable_references { return field };
        return field.todo!("translate CallExpression at Kotlin line 75");
    }

    fn shallow_inline(&self, directive: Directive) -> Directive {
        if directive.collect_variable_references().is_empty() { return directive };
        let definition = todo!("translate CallExpression at Kotlin line 85");
        return directive.todo!("translate CallExpression at Kotlin line 88");
    }

    fn shallow_inline(&self, arguments: Vec<Argument>, definitions: Vec<GraphQLArgument>) -> Vec<Argument> {
        let variable_arguments = arguments.todo!("translate CallExpression at Kotlin line 97");
        if variable_arguments.is_empty() { return arguments };
        let values = ValuesResolver::get_argument_values(self.schema.schema.code_registry, definitions, arguments, self.variables, self.ctx, self.locale);
        let definitions_by_name = definitions.associate_by(todo!("translate CallableReferenceExpression at Kotlin line 108"));
        let variable_argument_names = variable_arguments.map_to(HashSet::new(), todo!("translate CallableReferenceExpression at Kotlin line 109"));
        return arguments.todo!("translate CallExpression at Kotlin line 111");
    }

    fn literal_for(&self, value: Option<KotlinAny>, type_: GraphQLInputType) -> Value<KotlinAny> { todo!("translate WhenExpression at Kotlin line 127") }
}
