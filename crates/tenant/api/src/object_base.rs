// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/ObjectBase.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use crate::type_::Type;
use crate::node_object::NodeObject;
use crate::object::Object;
use vd_shared_apiannotations::attribution::Attribution;
use vd_shared_apiannotations::attribution_context::AttributionContext;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::node_reference::NodeReference;
use vd_engine_api::root_field_reference::RootFieldReference;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_errors::unset_field_exception::UnsetFieldException;
use vd_shared_errors::exceptions::handle_accessor_errors;
use vd_shared_errors::exceptions::handle_framework_errors;
use vd_shared_errors::exceptions::null_on_data_failure;
use vd_tenant_shared::overlay_engine_object_data::OverlayEngineObjectData;

// Kotlin line 37
pub struct ObjectBase {
    pub context: InternalContext,
    pub engine_object: EngineObject,
    field_cache: Inferred,
}

impl ObjectBase {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object, field_cache: ConcurrentHashMap::new() }
    }

    pub fn get_strict_internal<T>(&self, field_name: String, base_field_type_class: KClass<KotlinAny>, alias: Option<String>) -> T { todo!("translate CallExpression at Kotlin line 63") }

    pub fn get_soft_internal<T>(&self, field_name: String, base_field_type_class: KClass<KotlinAny>, alias: Option<String>) -> Option<T> { todo!("translate CallExpression at Kotlin line 75") }

    pub fn get_or_null<T>(&self, field_name: String, base_field_type_class: KClass<KotlinAny>, alias: Option<String>) -> Option<T> { todo!("translate CallExpression at Kotlin line 85") }

    pub fn get<T>(&self, field_name: String, base_field_type_class: KClass<KotlinAny>, alias: Option<String>) -> T {
        let selection = alias.unwrap_or_else(|| field_name);
        let result = self.field_cache.todo!("translate CallExpression at Kotlin line 98");
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 133");
    }

    fn wrap(&self, type_: GraphQLType, value: Option<KotlinAny>, base_field_type_class: KClass<KotlinAny>) -> Option<KotlinAny> {
        if value == None {
            if GraphQLTypeUtil::is_non_null(type_) {
                todo!("map exception to Result at Kotlin line 144");
            };
            return None;
        };
        return todo!("translate WhenExpression at Kotlin line 149");
    }

    fn wrap_scalar(&self, type_: GraphQLScalarType, value: KotlinAny, base_field_type_class: KClass<KotlinAny>) -> KotlinAny {
        if type_.name == "DateTime".to_owned() {
            return todo!("translate WhenExpression at Kotlin line 166");
        } else { if type_.name == "JSON".to_owned() {
            return value;
        } else { if type_.name == "BackingData".to_owned() {
            if todo!("translate ClassLiteralExpression at Kotlin line 174") != base_field_type_class {
                todo!("map exception to Result at Kotlin line 175");
            };
            return value;
        } else { if base_field_type_class == todo!("translate ClassLiteralExpression at Kotlin line 180") {
            return self.context.deserialize_global_id(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 181"));
        } } } };
        return type_.coercing.parse_value(value, GraphQLContext::get_default(), Locale::get_default()).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 183"));
    }

    fn wrap_list(&self, type_: GraphQLList, value: KotlinAny, base_field_type_class: KClass<KotlinAny>) -> Vec<KotlinAny> {
        if todo!("translate IsExpression at Kotlin line 194") {
            todo!("map exception to Result at Kotlin line 195");
        };
        return value.todo!("translate CallExpression at Kotlin line 197");
    }

    fn wrap_object(&self, type_: GraphQLCompositeType, value: KotlinAny) -> ObjectBase {
        if todo!("translate IsExpression at Kotlin line 207") {
            todo!("map exception to Result at Kotlin line 208");
        };
        let value_type = self.context.reflection_loader.reflection_for(value.type_.name);
        if todo!("translate IsExpression at Kotlin line 213") {
            todo!("translate CallExpression at Kotlin line 214");
        } else {
            let type_type = self.context.reflection_loader.reflection_for(type_.name);
            todo!("translate CallExpression at Kotlin line 220");
        };
        todo!("translate CallExpression at Kotlin line 224");
        todo!("translate AnnotatedExpression at Kotlin line 228");
    }

    pub fn to_builder_eod(&self) -> Sync {
        if todo!("translate IsExpression at Kotlin line 241") {
            todo!("map exception to Result at Kotlin line 242");
        };
        if todo!("translate IsExpression at Kotlin line 246") {
            todo!("map exception to Result at Kotlin line 247");
        };
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 252");
    }
}

pub struct ObjectBase_Builder<T> {
    pub context: InternalContext,
    type_: GraphQLObjectType,
    base_engine_object_data: Option<Sync>,
    wrapper: Inferred,
}

impl<T> ObjectBase_Builder<T> {
    pub fn new(context: InternalContext, type_: GraphQLObjectType, base_engine_object_data: Option<Sync>) -> Self {
        Self { context, type_, base_engine_object_data, wrapper: EODBuilderWrapper::new(type_, context.global_id_codec) }
    }

    pub fn build_engine_object_data(&self) -> Sync { todo!("translate CallExpression at Kotlin line 269") }

    pub fn get_builder_context(&self) -> InternalContext { self.context }

    pub fn put_internal(&self, field_name: String, value: Option<KotlinAny>) -> Inferred { todo!("translate CallExpression at Kotlin line 291") }

    pub fn put(&self, name: String, value: Option<KotlinAny>) -> Builder<T> {
        type_check(name, value);
        todo!("translate CallExpression at Kotlin line 303");
        return self;
    }

    pub fn put(&self, name: String, value: Option<KotlinAny>, alias: Option<String>) -> Builder<T> {
        type_check(name, value);
        todo!("translate CallExpression at Kotlin line 320");
        return self;
    }

    fn type_check(&self, field_name: String, value: Option<KotlinAny>) {
        let field_definition = self.type_.get_field(field_name).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 331"));
        let field_context = DynamicValueBuilderTypeChecker::FieldContext::new(field_definition, self.type_);
        DynamicValueBuilderTypeChecker::new(self.context)::check_type(field_definition.type_, value, field_context);
    }
}

pub struct ObjectBase_Companion {
    null_value: String,
}

impl ObjectBase_Companion {
    pub fn new() -> Self {
        Self { null_value: "OBJECTBASE_GRT_NULL".to_owned() }
    }
}
