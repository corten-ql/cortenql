// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/ToGraphQLSchema.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 49
pub fn to_graph_ql_schema(receiver: ViaductSchema, scalars_needed: HashSet<String>, additional_scalars: HashSet<String>) -> GraphQLSchema { GraphQLJavaSchemaBuilder::new(self, scalars_needed, additional_scalars)::build() }

// Kotlin line 60
pub struct GraphQLJavaSchemaBuilder {
    input_schema: ViaductSchema,
    scalars_needed: HashSet<String>,
    additional_scalars: HashSet<String>,
    sbuilder: Inferred,
    registry_builder: Inferred,
    converted_type_defs: Inferred,
    scalars_seen: Inferred,
}

impl GraphQLJavaSchemaBuilder {
    pub fn new(input_schema: ViaductSchema, scalars_needed: HashSet<String>, additional_scalars: HashSet<String>) -> Self {
        Self { input_schema, scalars_needed, additional_scalars, sbuilder: GraphQLSchema::Builder::new(), registry_builder: GraphQLCodeRegistry::new_code_registry(), converted_type_defs: HashMap::new(), scalars_seen: HashSet::new() }
    }

    pub fn build(&self) -> GraphQLSchema {
        self.sbuilder.additional_type(Scalars::graph_ql_string);
        self.sbuilder.additional_type(Scalars::graph_ql_boolean);
        self.input_schema.directives.values.todo!("translate CallExpression at Kotlin line 76");
        if !self.input_schema.directives.contains_key("deprecated".to_owned()) {
            self.sbuilder.additional_directive(Directives::deprecated_directive);
        };
        if !self.input_schema.directives.contains_key("specifiedBy".to_owned()) {
            self.sbuilder.additional_directive(Directives::specified_by_directive);
        };
        self.additional_scalars.todo!("translate CallExpression at Kotlin line 89");
        self.input_schema.types.values.todo!("translate CallExpression at Kotlin line 99");
        todo!("translate SafeQualifiedExpression at Kotlin line 111");
        todo!("translate SafeQualifiedExpression at Kotlin line 112");
        todo!("translate SafeQualifiedExpression at Kotlin line 113");
        self.input_schema.types.values.todo!("translate CallExpression at Kotlin line 116").todo!("translate CallExpression at Kotlin line 116");
        self.sbuilder.code_registry(self.registry_builder.build());
        return self.sbuilder.build();
    }

    pub fn type_ref(&self, type_def: TypeDef) -> GraphQLNamedType { self.converted_type_defs[type_def.name].unwrap_or_else(|| GraphQLTypeReference::new(type_def.name)) }

    pub fn type_expr(&self, source: TypeExpr<KotlinAny>) -> GraphQLType {
        let base = source.base_type_def;
        if todo!("translate IsExpression at Kotlin line 134") { self.scalars_seen.add(base.name) };
        let mut result: GraphQLType = type_ref(base);
        if !source.base_type_nullable { result = GraphQLNonNull::new(result) };
        todo!("translate ForExpression at Kotlin line 137");
        return result;
    }

    pub fn convert_enum_type(&self, type_def: Enum) -> GraphQLEnumType {
        let c = self.converted_type_defs[type_def.name];
        if c != None { return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 146") };
        let source_location = convert_source_location(type_def.source_location);
        let result = GraphQLEnumType::Builder::new()::name(type_def.name)::todo!("translate CallExpression at Kotlin line 151")::build();
        self.converted_type_defs[type_def.name] = result;
        return result;
    }

    pub fn convert_enum_value(&self, source: EnumValue) -> GraphQLEnumValueDefinition {
        let deprecation_info = extract_deprecation(source.applied_directives);
        return GraphQLEnumValueDefinition::Builder::new()::name(source.name)::value(source.name)::todo!("translate CallExpression at Kotlin line 177")::build();
    }

    pub fn convert_scalar_type(&self, type_def: Scalar) -> GraphQLScalarType {
        return todo!("translate WhenExpression at Kotlin line 191");
    }

    pub fn input_type_expr(&self, source: TypeExpr<KotlinAny>) -> GraphQLInputType { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 217") }

    pub fn output_type_expr(&self, source: TypeExpr<KotlinAny>) -> GraphQLOutputType { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 219") }

    pub fn convert_input_object_type(&self, source: Input) -> GraphQLInputObjectType {
        let c = self.converted_type_defs[source.name];
        if c != None { return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 223") };
        let tbuilder = GraphQLInputObjectType::Builder::new();
        let source_location = convert_source_location(source.source_location);
        tbuilder.name(source.name);
        source.fields.todo!("translate CallExpression at Kotlin line 230");
        source.applied_directives.todo!("translate CallExpression at Kotlin line 235");
        if source_location != None {
            tbuilder.definition(InputObjectTypeDefinition::new_input_object_definition()::name(source.name)::source_location(source_location)::build());
        };
        let result = tbuilder.build();
        self.converted_type_defs[source.name] = result;
        return result;
    }

    pub fn convert_input_object_field(&self, source: Field) -> GraphQLInputObjectField {
        let deprecation_info = extract_deprecation(source.applied_directives);
        let fbuilder = GraphQLInputObjectField::Builder::new();
        fbuilder.name(source.name);
        fbuilder.type_(input_type_expr(source.type_));
        if source.has_default {
            fbuilder.default_value_literal(to_graph_ql_value(source.default_value));
        };
        if deprecation_info != None {
            fbuilder.deprecate(deprecation_info);
        };
        source.applied_directives.todo!("translate CallExpression at Kotlin line 266");
        return fbuilder.build();
    }

    pub fn convert_object_type(&self, source: Object) -> GraphQLObjectType {
        let c = self.converted_type_defs[source.name];
        if c != None { return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 274") };
        let tbuilder = GraphQLObjectType::Builder::new();
        let source_location = convert_source_location(source.source_location);
        tbuilder.name(source.name);
        source.supers.todo!("translate CallExpression at Kotlin line 281");
        source.fields.todo!("translate CallExpression at Kotlin line 290");
        source.applied_directives.todo!("translate CallExpression at Kotlin line 295");
        if source_location != None {
            tbuilder.definition(ObjectTypeDefinition::new_object_type_definition()::name(source.name)::source_location(source_location)::build());
        };
        let result = tbuilder.build();
        self.converted_type_defs[source.name] = result;
        return result;
    }

    pub fn convert_interface_type(&self, source: Interface) -> GraphQLInterfaceType {
        let c = self.converted_type_defs[source.name];
        if c != None { return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 316") };
        let tbuilder = GraphQLInterfaceType::Builder::new();
        let source_location = convert_source_location(source.source_location);
        tbuilder.name(source.name);
        source.supers.todo!("translate CallExpression at Kotlin line 323");
        source.fields.todo!("translate CallExpression at Kotlin line 332");
        source.applied_directives.todo!("translate CallExpression at Kotlin line 337");
        if source_location != None {
            tbuilder.definition(InterfaceTypeDefinition::new_interface_type_definition()::name(source.name)::source_location(source_location)::build());
        };
        let result = tbuilder.build();
        self.converted_type_defs[source.name] = result;
        self.registry_builder.todo!("translate CallExpression at Kotlin line 353");
        return result;
    }

    pub fn convert_object_type_field(&self, source: Field) -> GraphQLFieldDefinition {
        let deprecation_info = extract_deprecation(source.applied_directives);
        return GraphQLFieldDefinition::Builder::new()::name(source.name)::type_(output_type_expr(source.type_))::todo!("translate CallExpression at Kotlin line 364")::build();
    }

    pub fn convert_arg(&self, source: Arg) -> GraphQLArgument {
        let deprecation_info = extract_deprecation(source.applied_directives);
        return GraphQLArgument::Builder::new()::name(source.name)::type_(input_type_expr(source.type_))::todo!("translate CallExpression at Kotlin line 382")::build();
    }

    pub fn convert_union_type(&self, type_def: Union) -> GraphQLUnionType {
        let c = self.converted_type_defs[type_def.name];
        if c != None { return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 399") };
        let source_location = convert_source_location(type_def.source_location);
        let result = GraphQLUnionType::Builder::new()::name(type_def.name)::todo!("translate CallExpression at Kotlin line 404")::build();
        self.converted_type_defs[type_def.name] = result;
        self.registry_builder.todo!("translate CallExpression at Kotlin line 422");
        return result;
    }

    fn extract_deprecation(&self, directives: Vec<AppliedDirective<KotlinAny>>) -> Option<String> {
        let deprecated = directives.todo!("translate CallExpression at Kotlin line 433").unwrap_or_else(|| return None);
        let reason = deprecated.arguments["reason".to_owned()];
        return todo!("translate WhenExpression at Kotlin line 435");
    }

    pub fn convert_applied_directive(&self, source: AppliedDirective<KotlinAny>) -> GraphQLAppliedDirective {
        let directive_def = self.input_schema.directives[source.name];
        return GraphQLAppliedDirective::new_directive()::name(source.name)::todo!("translate CallExpression at Kotlin line 454")::build();
    }

    pub fn convert_directive(&self, source: Directive) -> GraphQLDirective {
        return GraphQLDirective::new_directive()::name(source.name)::repeatable(source.is_repeatable)::todo!("translate CallExpression at Kotlin line 480")::build();
    }

    fn convert_directive_arg(&self, source: DirectiveArg) -> GraphQLArgument {
        return GraphQLArgument::Builder::new()::name(source.name)::type_(input_type_expr(source.type_))::todo!("translate CallExpression at Kotlin line 496")::build();
    }

    fn convert_directive_location(&self, location: Location) -> DirectiveLocation {
        return todo!("translate WhenExpression at Kotlin line 508");
    }

    fn convert_source_location(&self, source: Option<SourceLocation>) -> Option<SourceLocation> {
        return todo!("translate SafeQualifiedExpression at Kotlin line 536");
    }
}

pub struct GraphQLJavaSchemaBuilder_Companion {

}

impl GraphQLJavaSchemaBuilder_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn first_pass_type(&self, t: TypeDef) -> Inferred { !(t.name.starts_with("__".to_owned()) || t.name == "Query".to_owned() || t.name == "Mutation".to_owned() || t.name == "Subscription".to_owned()) }
}

// Kotlin line 544
fn to_graph_ql_value(value: Literal) -> Value<KotlinAny> { value.to_graph_ql_java_value() }

// Kotlin line 551
pub struct PassthroughCoercing {

}

impl PassthroughCoercing {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn serialize(&self, data_fetcher_result: KotlinAny) -> KotlinAny { data_fetcher_result }

    pub fn parse_value(&self, input: KotlinAny) -> KotlinAny { input }

    pub fn parse_literal(&self, input: KotlinAny) -> KotlinAny { input }

    pub fn serialize(&self, data_fetcher_result: KotlinAny, graph_ql_context: GraphQLContext, locale: Locale) -> KotlinAny { data_fetcher_result }

    pub fn parse_value(&self, input: KotlinAny, graph_ql_context: GraphQLContext, locale: Locale) -> KotlinAny { input }

    pub fn parse_literal(&self, input: Value<KotlinAny>, variables: CoercedVariables, graph_ql_context: GraphQLContext, locale: Locale) -> Option<KotlinAny> {
        return todo!("translate WhenExpression at Kotlin line 583");
    }
}
