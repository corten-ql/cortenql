// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/DynamicValueBuilderTypeChecker.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_viaductschema::graphql_type_mappings::base_graphql_scalar_type_mapping;

// Kotlin line 19
fn graphql_scalar_type_to_kotlin_class(type_name: String, field_definition: GraphQLFieldDefinition, parent_type: GraphQLObjectType) -> Option<KClass<KotlinAny>> { if type_name == "ID".to_owned() {
    if is_global_id(field_definition, parent_type) {
        todo!("translate ClassLiteralExpression at Kotlin line 26");
    } else {
        todo!("translate ClassLiteralExpression at Kotlin line 28");
    };
} else {
    base_graphql_scalar_type_mapping[type_name];
} }

// Kotlin line 34
pub struct DynamicValueBuilderTypeChecker {
    pub ctx: InternalContext,
}

impl DynamicValueBuilderTypeChecker {
    pub fn new(ctx: InternalContext) -> Self {
        Self { ctx }
    }

    pub fn check_type(&self, type_: GraphQLType, value: Option<KotlinAny>, context: FieldContext) {
        if value == None {
            if GraphQLTypeUtil::is_non_null(type_) {
                todo!("map exception to Result at Kotlin line 49");
            };
            return;
        };
        todo!("translate WhenExpression at Kotlin line 56");
    }

    fn check_scalar(&self, type_: GraphQLScalarType, value: KotlinAny, context: FieldContext) {
        if type_.name == "BackingData".to_owned() {
            let expected_kotlin_class = get_kotlin_type_for_backing_data(context.field_definition);
            if !expected_kotlin_class.is_instance(value) {
                field_error(expected_kotlin_class, todo!("translate ClassLiteralExpression at Kotlin line 72"), context);
            };
        } else {
            let expected_kotlin_class = graphql_scalar_type_to_kotlin_class(type_.name, context.field_definition, context.parent_type).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 79"));
            if !expected_kotlin_class.is_instance(value) {
                field_error(expected_kotlin_class, todo!("translate ClassLiteralExpression at Kotlin line 83"), context);
            };
        };
    }

    fn check_enum(&self, type_: GraphQLEnumType, value: KotlinAny, context: FieldContext) {
        let value_string = value.to_string();
        if type_.get_value(value_string) == None {
            todo!("map exception to Result at Kotlin line 98");
        };
        todo!("translate TryExpression at Kotlin line 107");
    }

    fn check_list(&self, type_: GraphQLList, value: KotlinAny, context: FieldContext) {
        if todo!("translate IsExpression at Kotlin line 122") {
            todo!("map exception to Result at Kotlin line 123");
        };
        value.todo!("translate CallExpression at Kotlin line 125");
    }

    fn check_object(&self, type_: GraphQLCompositeType, value: KotlinAny, context: FieldContext) {
        if !is_viaduct_object_builder_value(type_, value) && !is_object_base(type_, value) {
            todo!("map exception to Result at Kotlin line 136");
        };
    }

    fn is_viaduct_object_builder_value(&self, type_: GraphQLType, value: Option<KotlinAny>) -> bool {
        return todo!("translate IsExpression at Kotlin line 146") && is_valid_object_type(type_, value.graphql_type);
    }

    fn is_object_base(&self, type_: GraphQLType, value: Option<KotlinAny>) -> bool {
        return todo!("translate IsExpression at Kotlin line 153") && is_valid_object_type(type_, value.engine_object.type_);
    }

    pub fn is_valid_object_type(&self, type_: GraphQLType, target_type: GraphQLObjectType) -> bool {
        return todo!("translate WhenExpression at Kotlin line 160");
    }

    fn get_kotlin_type_for_backing_data(&self, field_definition: GraphQLFieldDefinition) -> KClass<KotlinAny> {
        let directive = field_definition.applied_directives.todo!("translate CallExpression at Kotlin line 171");
        if directive == None {
            todo!("map exception to Result at Kotlin line 173");
        };
        let class_path = todo!("translate SafeQualifiedExpression at Kotlin line 177");
        if class_path == None {
            todo!("map exception to Result at Kotlin line 179");
        };
        return Class::for_name(class_path)::kotlin;
    }

    fn field_error(&self, expected: KClass<KotlinAny>, actual: KClass<KotlinAny>, context: FieldContext) {
        todo!("map exception to Result at Kotlin line 191");
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DynamicValueBuilderTypeChecker_FieldContext {
    pub field_definition: GraphQLFieldDefinition,
    pub parent_type: GraphQLObjectType,
}

impl DynamicValueBuilderTypeChecker_FieldContext {
    pub fn new(field_definition: GraphQLFieldDefinition, parent_type: GraphQLObjectType) -> Self {
        Self { field_definition, parent_type }
    }
}
