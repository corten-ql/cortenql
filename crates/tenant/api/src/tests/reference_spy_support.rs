// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/mocks/ReferenceSpySupport.kt
use std::collections::{HashMap, HashSet};
use crate::input_like_base::InputLikeBase;
use crate::internal_context::InternalContext;
use crate::root_object_field::RootObjectField;
use crate::tests::reference_spy::ReferenceInvocation;
use crate::tests::reference_spy::ReferenceSpy;
use crate::arguments::Arguments;
use crate::object::Object;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::root_field_reference::RootFieldReference;
use vd_tenant_runtime::grt_constructor_extensions::to_object_grt;

// Kotlin line 18
pub fn attach_to(receiver: ReferenceSpy, internal_context: InternalContext) {
    attach(internal_context.execution_context);
}

// Kotlin line 25
pub fn answer_reference<T>(receiver: ReferenceSpy, field: RootObjectField<KotlinAny, T, Arguments>, arguments: Arguments, internal_context: InternalContext) -> T {
    record(ReferenceInvocation::new(field.path_from_query_root, arguments));
    return opaque_reference_for(field, arguments, internal_context);
}

// Kotlin line 34
fn opaque_reference_for<T>(field: RootObjectField<KotlinAny, T, Arguments>, arguments: Arguments, internal_context: InternalContext) -> T {
    let args = todo!("translate WhenExpression at Kotlin line 39");
    let reference = OpaqueRootFieldReference::new(field.path_from_query_root, internal_context.schema.schema.get_object_type(field.type_.name), args);
    return reference.to_object_grt(internal_context, field.type_.kcls);
}

// Kotlin line 54
pub struct OpaqueRootFieldReference {
    pub root_field_path: Vec<String>,
    pub type_: GraphQLObjectType,
    pub args: HashMap<String, Option<KotlinAny>>,
}

impl OpaqueRootFieldReference {
    pub fn new(root_field_path: Vec<String>, type_: GraphQLObjectType, args: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { root_field_path, type_, args }
    }

    pub async fn fetch(&self, selection: String) -> Option<KotlinAny> { unreadable() }

    pub async fn fetch_or_null(&self, selection: String) -> Option<KotlinAny> { unreadable() }

    pub async fn fetch_selections(&self) -> Vec<String> { unreadable() }

    fn unreadable(&self) -> ! { todo!("map exception to Result at Kotlin line 68") }
}
