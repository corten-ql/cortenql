// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/Money.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::object_base::ObjectBase;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 12
pub struct Money {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl Money {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub fn get_amount_or_throw(&self, alias: Option<String>) -> Double { TODO::new() }

    pub fn get_amount_or_throw(&self) -> Double { TODO::new() }

    pub fn get_amount(&self, alias: Option<String>) -> Option<Double> { TODO::new() }

    pub fn get_amount(&self) -> Option<Double> { TODO::new() }

    pub fn get_currency_or_throw(&self, alias: Option<String>) -> String { TODO::new() }

    pub fn get_currency_or_throw(&self) -> String { TODO::new() }

    pub fn get_currency(&self, alias: Option<String>) -> Option<String> { TODO::new() }

    pub fn get_currency(&self) -> Option<String> { TODO::new() }

    pub fn to_builder(&self) -> Builder { Builder::new(context, engine_object.type_, to_builder_eod()) }
}

pub struct Money_of {

}

impl Money_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> Money { Builder::new(context)::apply(block)::build() }
}

pub struct Money_Builder {

}

impl Money_Builder {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn amount(&self, value: Double) -> Builder { TODO::new() }

    pub fn currency(&self, value: String) -> Builder { TODO::new() }

    pub fn put(&self, name: String, value: Option<KotlinAny>) -> Builder { TODO::new() }

    pub fn build(&self) -> Money { TODO::new() }
}

pub struct Money_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl Money_Reflection {
    pub fn new() -> Self {
        Self { name: "Money".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 62") }
    }
}

pub struct Money_Fields {
    pub typename: Field<Money>,
    pub amount: Field<Money>,
    pub currency: Field<Money>,
}

impl Money_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.money.reflection), amount: viaduct.api.internal.FieldImpl::new("amount".to_owned(), viaduct.api.grts.money.reflection), currency: viaduct.api.internal.FieldImpl::new("currency".to_owned(), viaduct.api.grts.money.reflection) }
    }
}
