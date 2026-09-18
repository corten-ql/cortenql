// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/FakeGRT.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::object_base::ObjectBase;
use vd_tenant_api::type_::Type;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::backward_connection_arguments::BackwardConnectionArguments;
use vd_tenant_api::forward_connection_arguments::ForwardConnectionArguments;
use vd_tenant_api::multidirectional_connection_arguments::MultidirectionalConnectionArguments;
use vd_tenant_api::mutation::Mutation;
use vd_tenant_api::object::Object;
use vd_tenant_api::query::Query;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 18
pub struct FakeGRT {

}

impl FakeGRT {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 22
pub struct FakeObject {
    pub ctx: InternalContext,
    pub data: EngineObjectData,
}

impl FakeObject {
    pub fn new(ctx: InternalContext, data: EngineObjectData) -> Self {
        Self { ctx, data }
    }

    pub async fn get<T>(&self, field_name: String, alias: Option<String>) -> T {
        todo!("translate CallExpression at Kotlin line 33");
        return get(field_name, todo!("translate ClassLiteralExpression at Kotlin line 36"), alias);
    }
}

// Kotlin line 40
pub struct FakeQuery {
    pub ctx: InternalContext,
    pub data: EngineObjectData,
}

impl FakeQuery {
    pub fn new(ctx: InternalContext, data: EngineObjectData) -> Self {
        Self { ctx, data }
    }
}

pub struct FakeQuery_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl FakeQuery_Reflection {
    pub fn new() -> Self {
        Self { name: "Query".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 48") }
    }
}

// Kotlin line 52
pub struct FakeMutation {
    pub ctx: InternalContext,
    pub data: EngineObjectData,
}

impl FakeMutation {
    pub fn new(ctx: InternalContext, data: EngineObjectData) -> Self {
        Self { ctx, data }
    }
}

pub struct FakeMutation_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl FakeMutation_Reflection {
    pub fn new() -> Self {
        Self { name: "Mutation".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 60") }
    }
}

// Kotlin line 64
pub struct FakeArguments {
    pub context: Option<InternalContext>,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub input_type: Option<GraphQLInputObjectType>,
}

impl FakeArguments {
    pub fn new(context: Option<InternalContext>, input_data: HashMap<String, Option<KotlinAny>>, input_type: Option<GraphQLInputObjectType>) -> Self {
        Self { context, input_data, input_type }
    }

    pub fn try_get<T>(&self, arg_name: String) -> Option<T> { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 77") }

    pub fn get<T>(&self, arg_name: String) -> T { todo!("translate CallExpression at Kotlin line 80") }
}

// Kotlin line 83
pub struct FakeConnectionArguments {
    pub context: Option<InternalContext>,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub input_type: Option<GraphQLInputObjectType>,
    pub first: Option<i32>,
    pub after: Option<String>,
}

impl FakeConnectionArguments {
    pub fn new(context: Option<InternalContext>, input_data: HashMap<String, Option<KotlinAny>>, input_type: Option<GraphQLInputObjectType>) -> Self {
        Self { context, input_data, input_type, first: todo!("derive property at Kotlin line 94"), after: todo!("derive property at Kotlin line 95") }
    }
}

// Kotlin line 98
pub struct FakeBackwardConnectionArguments {
    pub context: Option<InternalContext>,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub input_type: Option<GraphQLInputObjectType>,
    pub last: Option<i32>,
    pub before: Option<String>,
}

impl FakeBackwardConnectionArguments {
    pub fn new(context: Option<InternalContext>, input_data: HashMap<String, Option<KotlinAny>>, input_type: Option<GraphQLInputObjectType>) -> Self {
        Self { context, input_data, input_type, last: todo!("derive property at Kotlin line 109"), before: todo!("derive property at Kotlin line 110") }
    }
}

// Kotlin line 113
pub struct FakeMultidirectionalConnectionArguments {
    pub context: Option<InternalContext>,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub input_type: Option<GraphQLInputObjectType>,
    pub first: Option<i32>,
    pub after: Option<String>,
    pub last: Option<i32>,
    pub before: Option<String>,
}

impl FakeMultidirectionalConnectionArguments {
    pub fn new(context: Option<InternalContext>, input_data: HashMap<String, Option<KotlinAny>>, input_type: Option<GraphQLInputObjectType>) -> Self {
        Self { context, input_data, input_type, first: todo!("derive property at Kotlin line 124"), after: todo!("derive property at Kotlin line 125"), last: todo!("derive property at Kotlin line 126"), before: todo!("derive property at Kotlin line 127") }
    }
}
