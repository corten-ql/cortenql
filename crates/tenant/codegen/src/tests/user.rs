// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/User.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::object_base::ObjectBase;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 12
pub struct User {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl User {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub fn get_id_or_throw(&self, alias: Option<String>) -> GlobalID<User> { TODO::new() }

    pub fn get_id_or_throw(&self) -> GlobalID<User> { TODO::new() }

    pub fn get_id(&self, alias: Option<String>) -> Option<GlobalID<User>> { TODO::new() }

    pub fn get_id(&self) -> Option<GlobalID<User>> { TODO::new() }

    pub fn get_name_or_throw(&self, alias: Option<String>) -> String { TODO::new() }

    pub fn get_name_or_throw(&self) -> String { TODO::new() }

    pub fn get_name(&self, alias: Option<String>) -> Option<String> { TODO::new() }

    pub fn get_name(&self) -> Option<String> { TODO::new() }

    pub fn get_nickname_or_throw(&self, alias: Option<String>) -> Option<String> { TODO::new() }

    pub fn get_nickname_or_throw(&self) -> Option<String> { TODO::new() }

    pub fn get_nickname(&self, alias: Option<String>) -> Option<String> { TODO::new() }

    pub fn get_nickname(&self) -> Option<String> { TODO::new() }

    pub fn get_age_or_throw(&self, alias: Option<String>) -> Option<Int> { TODO::new() }

    pub fn get_age_or_throw(&self) -> Option<Int> { TODO::new() }

    pub fn get_age(&self, alias: Option<String>) -> Option<Int> { TODO::new() }

    pub fn get_age(&self) -> Option<Int> { TODO::new() }

    pub fn get_active_or_throw(&self, alias: Option<String>) -> Boolean { TODO::new() }

    pub fn get_active_or_throw(&self) -> Boolean { TODO::new() }

    pub fn get_active(&self, alias: Option<String>) -> Option<Boolean> { TODO::new() }

    pub fn get_active(&self) -> Option<Boolean> { TODO::new() }

    pub fn get_favorite_color_or_throw(&self, alias: Option<String>) -> Option<Color> { TODO::new() }

    pub fn get_favorite_color_or_throw(&self) -> Option<Color> { TODO::new() }

    pub fn get_favorite_color(&self, alias: Option<String>) -> Option<Color> { TODO::new() }

    pub fn get_favorite_color(&self) -> Option<Color> { TODO::new() }

    pub fn get_scores_or_throw(&self, alias: Option<String>) -> List<Int> { TODO::new() }

    pub fn get_scores_or_throw(&self) -> List<Int> { TODO::new() }

    pub fn get_scores(&self, alias: Option<String>) -> Option<List<Int>> { TODO::new() }

    pub fn get_scores(&self) -> Option<List<Int>> { TODO::new() }

    pub fn get_last_order_or_throw(&self, alias: Option<String>) -> Option<GlobalID<Order>> { TODO::new() }

    pub fn get_last_order_or_throw(&self) -> Option<GlobalID<Order>> { TODO::new() }

    pub fn get_last_order(&self, alias: Option<String>) -> Option<GlobalID<Order>> { TODO::new() }

    pub fn get_last_order(&self) -> Option<GlobalID<Order>> { TODO::new() }

    pub fn get_internal_state_or_throw(&self, alias: Option<String>) -> Option<Any> { TODO::new() }

    pub fn get_internal_state_or_throw(&self) -> Option<Any> { TODO::new() }

    pub fn get_internal_state(&self, alias: Option<String>) -> Option<Any> { TODO::new() }

    pub fn get_internal_state(&self) -> Option<Any> { TODO::new() }

    pub fn to_builder(&self) -> Builder { Builder::new(context, engine_object.type_, to_builder_eod()) }
}

pub struct User_of {

}

impl User_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> User { Builder::new(context)::apply(block)::build() }
}

pub struct User_Builder {

}

impl User_Builder {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn id(&self, value: GlobalID<User>) -> Builder { TODO::new() }

    pub fn name(&self, value: String) -> Builder { TODO::new() }

    pub fn nickname(&self, value: Option<String>) -> Builder { TODO::new() }

    pub fn age(&self, value: Option<Int>) -> Builder { TODO::new() }

    pub fn active(&self, value: Boolean) -> Builder { TODO::new() }

    pub fn favorite_color(&self, value: Option<Color>) -> Builder { TODO::new() }

    pub fn scores(&self, value: List<Int>) -> Builder { TODO::new() }

    pub fn last_order(&self, value: Option<GlobalID<Order>>) -> Builder { TODO::new() }

    pub fn internal_state(&self, value: Option<Any>) -> Builder { TODO::new() }

    pub fn put(&self, name: String, value: Option<KotlinAny>) -> Builder { TODO::new() }

    pub fn build(&self) -> User { TODO::new() }
}

pub struct User_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl User_Reflection {
    pub fn new() -> Self {
        Self { name: "User".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 111") }
    }
}

pub struct User_Fields {
    pub typename: Field<User>,
    pub id: Field<User>,
    pub name: Field<User>,
    pub nickname: Field<User>,
    pub age: Field<User>,
    pub active: Field<User>,
    pub favorite_color: CompositeField<User, Color>,
    pub scores: Field<User>,
    pub last_order: Field<User>,
    pub internal_state: Field<User>,
}

impl User_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.user.reflection), id: viaduct.api.internal.FieldImpl::new("id".to_owned(), viaduct.api.grts.user.reflection), name: viaduct.api.internal.FieldImpl::new("name".to_owned(), viaduct.api.grts.user.reflection), nickname: viaduct.api.internal.FieldImpl::new("nickname".to_owned(), viaduct.api.grts.user.reflection), age: viaduct.api.internal.FieldImpl::new("age".to_owned(), viaduct.api.grts.user.reflection), active: viaduct.api.internal.FieldImpl::new("active".to_owned(), viaduct.api.grts.user.reflection), favorite_color: viaduct.api.internal.CompositeFieldImpl::new("favoriteColor".to_owned(), viaduct.api.grts.user.reflection, viaduct.api.grts.color.reflection), scores: viaduct.api.internal.FieldImpl::new("scores".to_owned(), viaduct.api.grts.user.reflection), last_order: viaduct.api.internal.FieldImpl::new("lastOrder".to_owned(), viaduct.api.grts.user.reflection), internal_state: viaduct.api.internal.FieldImpl::new("internalState".to_owned(), viaduct.api.grts.user.reflection) }
    }
}
