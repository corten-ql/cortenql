// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/config/Config.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::schema_analysis::SchemaAnalysis;
use vd_shared_codegen::names::JavaBinaryName;
use vd_shared_codegen::names::JavaName;
use vd_shared_codegen::names::KmName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_viaductschema::graphql_type_mappings::base_graphql_scalar_type_mapping;

// Kotlin line 19
pub struct cfg {
    pub input_base_interface: Inferred,
    pub json_creator_annotation: String,
    pub json_deserialize_annotation: String,
    pub json_ignore_annotation: String,
    pub json_ignore_properties_annotation: String,
    pub json_include_annotation: String,
    pub json_pojo_builder_annotation: String,
    pub json_property_annotation: String,
    pub json_property_order_annnotation: String,
    pub query_selections_field_name: String,
    pub field_accessor_suffixes: Inferred,
    pub edges_query_response: Inferred,
    pub reflection_name: String,
    graphql_scalar_type_to_km_name: HashMap<String, KmName>,
    pub types_that_need_default_resolve_field_method: Inferred,
    pub imported_classes: Inferred,
    pub build_time_module_extractor: Inferred,
    pub test_time_module_extractor: Inferred,
    pub module_extractor: Regex,
    pub excluded_cross_module_field: bool,
    pub cannot_create_value: Inferred,
    meta_cache: Inferred,
    pub arguments_grt: Inferred,
    pub composite_output_grt: Inferred,
    pub enum_grt: Inferred,
    pub input_grt: Inferred,
    pub interface_grt: Inferred,
    pub node_composite_output_grt: Inferred,
    pub node_object_grt: Inferred,
    pub query_object_grt: Inferred,
    pub mutation_object_grt: Inferred,
    pub object_grt: Inferred,
    pub union_grt: Inferred,
    pub grt: Inferred,
    pub object_base: Inferred,
    pub object_base_builder: Inferred,
    pub engine_object: Inferred,
    pub engine_object_data: Inferred,
    pub engine_object_data_sync: Inferred,
    pub graphql_object_type: Inferred,
    pub execution_context: Inferred,
    pub root_field_call: Inferred,
    pub internal_context: Inferred,
    pub input_like_base: Inferred,
    pub input_like_base_builder: Inferred,
    pub input_value_builder: Inferred,
    pub tenant_api_module_path: String,
    pub reflected_type: Inferred,
    pub reflected_field: Inferred,
    pub reflected_field_impl: Inferred,
    pub reflected_composite_field: Inferred,
    pub reflected_composite_field_impl: Inferred,
    pub reflected_root_object_field: Inferred,
    pub reflected_root_object_field_impl: Inferred,
    pub arguments_no_arguments: Inferred,
    pub reflected_type_fields: Inferred,
    pub edge_grt: Inferred,
    pub connection_grt: Inferred,
    pub connection_builder: Inferred,
    pub connection_field_execution_context: Inferred,
    pub forward_connection_arguments: Inferred,
    pub backward_connection_arguments: Inferred,
    pub multidirectional_connection_arguments: Inferred,
    pub connection_arguments: Inferred,
}

impl cfg {
    pub fn new() -> Self {
        Self { input_base_interface: KmName::new("com/airbnb/viaduct/schema/base/ViaductInputType".to_owned()), json_creator_annotation: "com/fasterxml/jackson/annotation/JsonCreator".to_owned(), json_deserialize_annotation: "com/fasterxml/jackson/databind/annotation/JsonDeserialize".to_owned(), json_ignore_annotation: "com/fasterxml/jackson/annotation/JsonIgnore".to_owned(), json_ignore_properties_annotation: "com/fasterxml/jackson/annotation/JsonIgnoreProperties".to_owned(), json_include_annotation: "com/fasterxml/jackson/annotation/JsonInclude".to_owned(), json_pojo_builder_annotation: "com/fasterxml/jackson/databind/annotation/JsonPOJOBuilder".to_owned(), json_property_annotation: "com/fasterxml/jackson/annotation/JsonProperty".to_owned(), json_property_order_annnotation: "com/fasterxml/jackson/annotation/JsonPropertyOrder".to_owned(), query_selections_field_name: "querySelections".to_owned(), field_accessor_suffixes: AccessorForm::entries::todo!("translate CallExpression at Kotlin line 49"), edges_query_response: JavaBinaryName::new("com.airbnb.viaduct.loaders.core.edges.EdgesQueryResponse".to_owned()), reflection_name: "Reflection".to_owned(), graphql_scalar_type_to_km_name: base_graphql_scalar_type_mapping.todo!("translate CallExpression at Kotlin line 61"), types_that_need_default_resolve_field_method: set_of("ExperienceCategory".to_owned(), "ExperienceCancellationPolicy".to_owned(), "ExperienceListingStatus".to_owned(), "ExperienceSupplyListing".to_owned(), "ExperienceSupplyListingStatusInfo".to_owned(), "StayPDPSections".to_owned(), "TrustSDUI".to_owned(), "TrustSDUIComponent".to_owned(), "TrustSDUIComponentAction".to_owned(), "TrustSDUIScreenLogging".to_owned(), "TrustSDUIToolbar".to_owned()), imported_classes: vec![JavaName::new("java.util.Arrays".to_owned())], build_time_module_extractor: Regex::new("modules/(.*?)/schema/".to_owned()), test_time_module_extractor: Regex::new("/graphql/([^/]*)".to_owned()), module_extractor: self.build_time_module_extractor, excluded_cross_module_field: true, cannot_create_value: set_of("CanvasHydrationForm".to_owned(), "CanvasContentBuilderPresentationContainer".to_owned(), "CanvasPresentationForm".to_owned(), "ContentBuilderElement".to_owned(), "ContentBuilderAttributeGroup".to_owned(), "CarsonRecomPortalStrategy".to_owned(), "CarsonRecomPortalConfig".to_owned(), "CarsonRecomPortalBucketStrategy".to_owned(), "CarsonRecomPortalBucket".to_owned(), "NavigateToPanels".to_owned()), meta_cache: MetadataHelper::new(), arguments_grt: JavaBinaryName::new("viaduct.api.types.Arguments".to_owned()), composite_output_grt: JavaBinaryName::new("viaduct.api.types.CompositeOutput".to_owned()), enum_grt: JavaBinaryName::new("viaduct.api.types.Enum".to_owned()), input_grt: JavaBinaryName::new("viaduct.api.types.Input".to_owned()), interface_grt: JavaBinaryName::new("viaduct.api.types.Interface".to_owned()), node_composite_output_grt: JavaBinaryName::new("viaduct.api.types.NodeCompositeOutput".to_owned()), node_object_grt: JavaBinaryName::new("viaduct.api.types.NodeObject".to_owned()), query_object_grt: JavaBinaryName::new("viaduct.api.types.Query".to_owned()), mutation_object_grt: JavaBinaryName::new("viaduct.api.types.Mutation".to_owned()), object_grt: JavaBinaryName::new("viaduct.api.types.Object".to_owned()), union_grt: JavaBinaryName::new("viaduct.api.types.Union".to_owned()), grt: JavaBinaryName::new("viaduct.api.types.GRT".to_owned()), object_base: JavaBinaryName::new("viaduct.api.internal.ObjectBase".to_owned()), object_base_builder: JavaBinaryName::new(format!("viaduct.api.internal.ObjectBase\{}", builder)), engine_object: JavaBinaryName::new("viaduct.engine.api.EngineObject".to_owned()), engine_object_data: JavaBinaryName::new("viaduct.engine.api.EngineObjectData".to_owned()), engine_object_data_sync: JavaBinaryName::new(format!("viaduct.engine.api.EngineObjectData\{}", sync)), graphql_object_type: JavaBinaryName::new("graphql.schema.GraphQLObjectType".to_owned()), execution_context: JavaBinaryName::new("viaduct.api.context.ExecutionContext".to_owned()), root_field_call: JavaBinaryName::new("viaduct.api.context.RootFieldCall".to_owned()), internal_context: JavaBinaryName::new("viaduct.api.internal.InternalContext".to_owned()), input_like_base: JavaBinaryName::new("viaduct.api.internal.InputLikeBase".to_owned()), input_like_base_builder: JavaBinaryName::new(format!("viaduct.api.internal.InputLikeBase\{}", builder)), input_value_builder: JavaBinaryName::new("viaduct.api.internal.InputValueBuilder".to_owned()), tenant_api_module_path: "tenant/api".to_owned(), reflected_type: JavaBinaryName::new("viaduct.api.reflect.Type".to_owned()), reflected_field: JavaBinaryName::new("viaduct.api.reflect.Field".to_owned()), reflected_field_impl: JavaBinaryName::new("viaduct.api.internal.FieldImpl".to_owned()), reflected_composite_field: JavaBinaryName::new("viaduct.api.reflect.CompositeField".to_owned()), reflected_composite_field_impl: JavaBinaryName::new("viaduct.api.internal.CompositeFieldImpl".to_owned()), reflected_root_object_field: JavaBinaryName::new("viaduct.api.reflect.RootObjectField".to_owned()), reflected_root_object_field_impl: JavaBinaryName::new("viaduct.api.internal.RootObjectFieldImpl".to_owned()), arguments_no_arguments: JavaBinaryName::new(format!("viaduct.api.types.Arguments\{}", no_arguments)), reflected_type_fields: JavaBinaryName::new("viaduct.api.reflect.TypeFields".to_owned()), edge_grt: JavaBinaryName::new("viaduct.api.types.Edge".to_owned()), connection_grt: JavaBinaryName::new("viaduct.api.types.Connection".to_owned()), connection_builder: JavaBinaryName::new("viaduct.api.internal.ConnectionBuilder".to_owned()), connection_field_execution_context: JavaBinaryName::new("viaduct.api.context.ConnectionFieldExecutionContext".to_owned()), forward_connection_arguments: JavaBinaryName::new("viaduct.api.types.ForwardConnectionArguments".to_owned()), backward_connection_arguments: JavaBinaryName::new("viaduct.api.types.BackwardConnectionArguments".to_owned()), multidirectional_connection_arguments: JavaBinaryName::new("viaduct.api.types.MultidirectionalConnectionArguments".to_owned()), connection_arguments: JavaBinaryName::new("viaduct.api.types.ConnectionArguments".to_owned()) }
    }

    pub fn argument_type_name(&self, field: Field) -> String { SchemaAnalysis::arguments_type_name(field) }

    pub fn argument_type_name(&self, type_name: String, field_name: String) -> String { SchemaAnalysis::arguments_type_name(type_name, field_name) }

    pub fn needs_query_selections(&self, field: Field) -> Inferred { field.has_applied_directive("component".to_owned()) }

    pub fn is_has_clearable_fields_input_type(&self, def: TypeDef) -> Inferred { def.has_applied_directive("hasClearableFields".to_owned()) }

    pub fn native_graph_ql_type_to_km_name(&self, base_type_mapper: BaseTypeMapper) -> HashMap<String, KmName> { self.graphql_scalar_type_to_km_name + base_type_mapper.get_additional_type_mapping() }

    pub fn get_constructor_arg_order(&self, clazz: Class<KotlinAny>) -> Vec<String> { self.meta_cache.get_constructor_arg_order(clazz) }
}

pub struct cfg_MetadataHelper {
    metadata_map: HashMap<Class<KotlinAny>, KmClass>,
}

impl cfg_MetadataHelper {
    pub fn new() -> Self {
        Self { metadata_map: HashMap::new() }
    }

    pub fn get_constructor_arg_order(&self, clazz: Class<KotlinAny>) -> Vec<String> {
        let km_class = get_metadata(clazz);
        let ctors = km_class.constructors.todo!("translate CallExpression at Kotlin line 121");
        if ctors.len() == 0 { return vec![] };
        let ctor = todo!("translate PostfixExpression at Kotlin line 126");
        return ctor.value_parameters.todo!("translate CallExpression at Kotlin line 127");
    }

    pub fn get_metadata(&self, clazz: Class<KotlinAny>) -> KmClass { self.metadata_map.todo!("translate CallExpression at Kotlin line 131") }
}
