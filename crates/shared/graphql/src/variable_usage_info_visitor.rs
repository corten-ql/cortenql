// Draft only. Source core/shared/graphql/src/main/kotlin/viaduct/graphql/utils/VariableUsageInfoVisitor.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 23
pub struct VariableUsageInfoVisitor {
    schema: GraphQLSchema,
    usages: Inferred,
}

impl VariableUsageInfoVisitor {
    pub fn new(schema: GraphQLSchema) -> Self {
        Self { schema, usages: HashMap::new() }
    }

    pub fn get_usages(&self) -> HashMap<String, HashSet<VariableUsageInfo>> { self.usages }

    pub fn visit_field(&self, env: QueryVisitorFieldEnvironment) {
        process_directives(env.field.directives);
    }

    pub fn visit_fragment_spread(&self, env: QueryVisitorFragmentSpreadEnvironment) {
        process_directives(env.fragment_spread.directives);
    }

    pub fn visit_inline_fragment(&self, env: QueryVisitorInlineFragmentEnvironment) {
        process_directives(env.inline_fragment.directives);
    }

    pub fn visit_argument_value(&self, env: QueryVisitorFieldArgumentValueEnvironment) -> TraversalControl {
        let value = env.argument_input_value.value;
        if todo!("translate IsExpression at Kotlin line 51") {
            let input_value_definition = env.argument_input_value.input_value_definition;
            let is_inside_array = todo!("translate IsExpression at Kotlin line 53");
            let usage_info = todo!("translate WhenExpression at Kotlin line 54");
            self.usages.todo!("translate CallExpression at Kotlin line 75").add(usage_info);
        };
        return TraversalControl::continue_;
    }

    fn unwrap_lists(&self, type_: GraphQLInputType, traverser_context: TraverserContext<KotlinAny>) -> GraphQLInputType {
        let without_non_null = GraphQLTypeUtil::unwrap_non_null(type_);
        if todo!("translate IsExpression at Kotlin line 92") { return type_ };
        if todo!("translate IsExpression at Kotlin line 93") { return type_ };
        return unwrap_lists(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 95"), traverser_context.parent_context);
    }

    fn process_directives(&self, directives: Vec<Directive>) {
        directives.todo!("translate CallExpression at Kotlin line 105");
    }

    fn process_directive(&self, directive: Directive) {
        let directive_def = todo!("translate CallExpression at Kotlin line 109");
        directive.arguments.todo!("translate CallExpression at Kotlin line 110");
    }

    fn process_directive_argument_value(&self, value: Value<KotlinAny>, type_: GraphQLInputType, has_default_value: bool, context_string: String) {
        todo!("translate WhenExpression at Kotlin line 130");
    }
}
