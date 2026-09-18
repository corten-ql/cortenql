// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/utils.kt
use std::collections::{HashMap, HashSet};
use crate::config::CompoundingWeight;
use crate::config::Config;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::node_reference::NodeReference;
use vd_engine_api::root_field_reference::RootFieldReference;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_engine_runtime::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 25
pub fn minimal_sdl() -> String { todo!("translate StringTemplateExpression at Kotlin line 25").trim_indent() }

// Kotlin line 34
pub fn mk_gj_schema(sdl: String, include_minimal: bool) -> GraphQLSchema { sdl.todo!("translate CallExpression at Kotlin line 39").as_schema }

// Kotlin line 50
pub fn mk_config(enull: f64, inull: f64, max_value_depth: i32, schema_size: i32, gen_interface_stubs: bool, list_value_size: i32) -> Config { Config::default + (todo!("translate BinaryExpression at Kotlin line 59")) + (todo!("translate BinaryExpression at Kotlin line 60")) + (todo!("translate BinaryExpression at Kotlin line 61")) + (todo!("translate BinaryExpression at Kotlin line 62")) + (todo!("translate BinaryExpression at Kotlin line 63")) + (todo!("translate BinaryExpression at Kotlin line 64")) }

// Kotlin line 66
pub fn mk_engine_selection_set(receiver: EngineSchema, type_name: String, selections: String, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet { EngineSelectionSetFactoryImpl::new(self)::engine_selection_set(SelectionsParser::parse(type_name, selections), variables) }

// Kotlin line 77
pub async fn assert_no_errors(receiver: Arb<KotlinAny>) -> Inferred { todo!("translate CallExpression at Kotlin line 78") }

// Kotlin line 82
pub fn coverage_config() -> Config { Config::default + (todo!("translate BinaryExpression at Kotlin line 91")) + (todo!("translate BinaryExpression at Kotlin line 94")) + (todo!("translate BinaryExpression at Kotlin line 100")) + (todo!("translate BinaryExpression at Kotlin line 101")) + (todo!("translate BinaryExpression at Kotlin line 102")) + (todo!("translate BinaryExpression at Kotlin line 103")) + (todo!("translate BinaryExpression at Kotlin line 104")) + (todo!("translate BinaryExpression at Kotlin line 105")) + (todo!("translate BinaryExpression at Kotlin line 106")) + (todo!("translate BinaryExpression at Kotlin line 107")) + (todo!("translate BinaryExpression at Kotlin line 108")) + (todo!("translate BinaryExpression at Kotlin line 109")) + (todo!("translate BinaryExpression at Kotlin line 110")) + (todo!("translate BinaryExpression at Kotlin line 111")) + (todo!("translate BinaryExpression at Kotlin line 112")) + (todo!("translate BinaryExpression at Kotlin line 113")) + (todo!("translate BinaryExpression at Kotlin line 114")) }

// Kotlin line 116
pub struct TypeKindCoverage {
    pub types: Vec<GraphQLNamedType>,
    pub objects: Inferred,
    pub interfaces: Inferred,
    pub unions: Inferred,
    pub inputs: Inferred,
    pub enums: Inferred,
    pub scalars: Inferred,
    pub custom_scalars: Inferred,
    pub every_interface_implemented: bool,
}

impl TypeKindCoverage {
    pub fn new(types: Vec<GraphQLNamedType>) -> Self {
        Self { types, objects: types.filter_is_instance(), interfaces: types.filter_is_instance(), unions: types.filter_is_instance(), inputs: types.filter_is_instance(), enums: types.filter_is_instance(), scalars: types.filter_is_instance(), custom_scalars: self.scalars.todo!("translate CallExpression at Kotlin line 124"), every_interface_implemented: self.interfaces.todo!("translate CallExpression at Kotlin line 127") }
    }

    pub fn summary(&self, label: String) -> String { todo!("translate StringTemplateExpression at Kotlin line 130") + todo!("translate StringTemplateExpression at Kotlin line 131") }
}

// Kotlin line 134
pub struct MockEngineCtx {
    pub global_id_codec: GlobalIDCodec,
    pub field_refs: FieldRefs,
}

impl MockEngineCtx {
    pub fn new(global_id_codec: GlobalIDCodec, field_refs: FieldRefs) -> Self {
        Self { global_id_codec, field_refs }
    }

    pub fn create_node_reference(&self, id: String, object_type: GraphQLObjectType) -> NodeReference { MockNodeReference::new(id, object_type) }

    pub fn create_root_field_reference(&self, root_field_path: Vec<String>, type_: GraphQLObjectType, args: HashMap<String, Option<KotlinAny>>) -> RootFieldReference { MockRootFieldReference::new(root_field_path, type_, args) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MockEngineCtx_MockNodeReference {
    pub id: String,
    pub type_: GraphQLObjectType,
}

impl MockEngineCtx_MockNodeReference {
    pub fn new(id: String, type_: GraphQLObjectType) -> Self {
        Self { id, type_ }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MockEngineCtx_MockRootFieldReference {
    pub root_field_path: Vec<String>,
    pub type_: GraphQLObjectType,
    pub args: HashMap<String, Option<KotlinAny>>,
}

impl MockEngineCtx_MockRootFieldReference {
    pub fn new(root_field_path: Vec<String>, type_: GraphQLObjectType, args: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { root_field_path, type_, args }
    }
}

pub struct MockEngineCtx_Companion {

}

impl MockEngineCtx_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, schema: EngineSchema, global_id_codec: GlobalIDCodec) -> MockEngineCtx { MockEngineCtx::new(global_id_codec, FieldRefs::new(schema)) }
}

// Kotlin line 165
pub fn print_as_sdl_fragment(receiver: GraphQLSchema) -> String {
    let printer = SchemaPrinter::new();
    let types = all_types_as_list.todo!("translate CallExpression at Kotlin line 168");
    return todo!("translate CallExpression at Kotlin line 170");
}
