// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/ViaductSchemaBuilderFilteredCopy.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub struct ViaductSchemaBuilderFilteredCopy {
    source: ViaductSchema,
    filter: ViaductSchemaBuilderFilter,
    builder: Inferred,
}

impl ViaductSchemaBuilderFilteredCopy {
    pub fn new(source: ViaductSchema, filter: ViaductSchemaBuilderFilter) -> Self {
        Self { source, filter, builder: ViaductSchemaBuilder::new(todo!("translate SafeQualifiedExpression at Kotlin line 11"), todo!("translate SafeQualifiedExpression at Kotlin line 12"), todo!("translate SafeQualifiedExpression at Kotlin line 13"), true) }
    }

    pub fn copy(&self) -> ViaductSchemaBuilder {
        self.source.directives.values.for_each(todo!("translate CallableReferenceExpression at Kotlin line 18"));
        self.source.types.values.todo!("translate CallExpression at Kotlin line 19");
        return self.builder;
    }

    fn clear_root_if_needed(&self, source: TopLevelDef) {
        if source.name == self.builder.query_type_name { self.builder.query_type_name = None };
        if source.name == self.builder.mutation_type_name { self.builder.mutation_type_name = None };
        if source.name == self.builder.subscription_type_name { self.builder.subscription_type_name = None };
    }

    fn copy_directive(&self, source: Directive) {
        if !self.filter.filter_top_level_def(source) {
            return;
        };
        let result = DirectiveBuilder::new(source.name)::repeatable(source.is_repeatable)::description(source.description)::source_location(source.source_location)::copy_holder(source);
        source.allowed_locations.todo!("translate CallExpression at Kotlin line 49").for_each(todo!("translate CallableReferenceExpression at Kotlin line 50"));
        source.args.filter(todo!("translate CallableReferenceExpression at Kotlin line 52")).map(todo!("translate CallableReferenceExpression at Kotlin line 53")).for_each(todo!("translate CallableReferenceExpression at Kotlin line 54"));
        self.builder.add_definition(result);
    }

    fn copy_directive_arg(&self, source: DirectiveArg) -> ArgumentBuilder { ArgumentBuilder::new(source.name, copy_type(source.type_))::description(source.description)::copy_default(source)::copy_holder(source)::copy_applied_directives(source, source.applied_directives) }

    fn copy_scalar(&self, source: Scalar) {
        if !self.filter.filter_top_level_def(source) {
            clear_root_if_needed(source);
            return;
        };
        source.extensions.todo!("translate CallExpression at Kotlin line 70");
    }

    fn copy_enum(&self, source: Enum) {
        if !self.filter.filter_top_level_def(source) {
            clear_root_if_needed(source);
            return;
        };
        source.extensions.todo!("translate CallExpression at Kotlin line 93");
    }

    fn copy_enum_value(&self, source: EnumValue) -> EnumValueBuilder { EnumValueBuilder::new(source.name)::description(source.description)::copy_holder(source)::copy_applied_directives(source, source.applied_directives) }

    fn copy_union(&self, source: Union) {
        if !self.filter.filter_top_level_def(source) {
            clear_root_if_needed(source);
            return;
        };
        source.extensions.todo!("translate CallExpression at Kotlin line 126");
    }

    fn copy_input(&self, source: Input) {
        if !self.filter.filter_top_level_def(source) {
            clear_root_if_needed(source);
            return;
        };
        source.extensions.todo!("translate CallExpression at Kotlin line 152");
    }

    fn copy_input_field(&self, source: Field) -> InputFieldBuilder { InputFieldBuilder::new(source.name, copy_type(source.type_))::description(source.description)::copy_default(source)::copy_holder(source)::copy_applied_directives(source, source.applied_directives) }

    fn copy_interface(&self, source: Interface) {
        if !self.filter.filter_top_level_def(source) {
            clear_root_if_needed(source);
            return;
        };
        source.extensions.todo!("translate CallExpression at Kotlin line 186");
    }

    fn copy_object(&self, source: Object) {
        if !self.filter.filter_top_level_def(source) {
            clear_root_if_needed(source);
            return;
        };
        source.extensions.todo!("translate CallExpression at Kotlin line 216");
    }

    fn copy_output_field(&self, source: Field) -> OutputFieldBuilder {
        let result = OutputFieldBuilder::new(source.name, copy_type(source.type_))::description(source.description)::copy_holder(source)::copy_applied_directives(source, source.applied_directives);
        source.args.filter(todo!("translate CallableReferenceExpression at Kotlin line 248")).map(todo!("translate CallableReferenceExpression at Kotlin line 249")).for_each(todo!("translate CallableReferenceExpression at Kotlin line 250"));
        return result;
    }

    fn copy_field_arg(&self, source: FieldArg) -> ArgumentBuilder { ArgumentBuilder::new(source.name, copy_type(source.type_))::description(source.description)::copy_default(source)::copy_holder(source)::copy_applied_directives(source, source.applied_directives) }

    fn copy_type(&self, source: TypeExpr<KotlinAny>) -> TypeExprBuilder {
        let mut result = TypeExprBuilder::new(source.base_type_def.name, source.base_type_nullable);
        todo!("translate ForExpression at Kotlin line 263");
        return result;
    }

    fn copy_applied_directive(&self, source: AppliedDirective<KotlinAny>) -> AppliedDirectiveBuilder {
        let result = AppliedDirectiveBuilder::new(source.name);
        source.arguments.todo!("translate CallExpression at Kotlin line 271");
        return result;
    }

    fn copy_holder<T>(&self, source: Def) -> T { todo!("translate CallExpression at Kotlin line 278") }

    fn copy_default(&self, source: HasDefaultValue) -> ArgumentBuilder { todo!("translate CallExpression at Kotlin line 283") }

    fn copy_default(&self, source: HasDefaultValue) -> InputFieldBuilder { todo!("translate CallExpression at Kotlin line 290") }

    fn copy_holder(&self, source: Def) -> ArgumentBuilder { todo!("translate CallExpression at Kotlin line 297") }

    fn copy_holder(&self, source: Def) -> EnumValueBuilder { todo!("translate CallExpression at Kotlin line 302") }

    fn copy_holder(&self, source: Def) -> OutputFieldBuilder { todo!("translate CallExpression at Kotlin line 307") }

    fn copy_holder(&self, source: Def) -> InputFieldBuilder { todo!("translate CallExpression at Kotlin line 312") }

    fn copy_applied_directives(&self, owner: Def, directives: Vec<AppliedDirective<KotlinAny>>) -> ArgumentBuilder { todo!("translate CallExpression at Kotlin line 320") }

    fn copy_applied_directives(&self, owner: Def, directives: Vec<AppliedDirective<KotlinAny>>) -> EnumValueBuilder { todo!("translate CallExpression at Kotlin line 331") }

    fn copy_applied_directives(&self, owner: Def, directives: Vec<AppliedDirective<KotlinAny>>) -> OutputFieldBuilder { todo!("translate CallExpression at Kotlin line 342") }

    fn copy_applied_directives(&self, owner: Def, directives: Vec<AppliedDirective<KotlinAny>>) -> InputFieldBuilder { todo!("translate CallExpression at Kotlin line 353") }

    fn copy_applied_directives(&self, source: Extension<KotlinAny, KotlinAny>) {
        source.applied_directives.todo!("translate CallExpression at Kotlin line 362").map(todo!("translate CallableReferenceExpression at Kotlin line 363")).for_each(todo!("translate CallableReferenceExpression at Kotlin line 364"));
    }

    fn add_enum_value(&self, value: EnumValueBuilder) {
        todo!("translate WhenExpression at Kotlin line 368");
    }

    fn add_union_member(&self, name: String) {
        todo!("translate WhenExpression at Kotlin line 376");
    }

    fn add_input_field(&self, field: InputFieldBuilder) {
        todo!("translate WhenExpression at Kotlin line 384");
    }

    fn add_interface_name(&self, name: String) {
        todo!("translate WhenExpression at Kotlin line 392");
    }

    fn add_output_field(&self, field: OutputFieldBuilder) {
        todo!("translate WhenExpression at Kotlin line 402");
    }
}
