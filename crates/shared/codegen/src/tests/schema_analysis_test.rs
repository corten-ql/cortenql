// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/SchemaAnalysisTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 13
pub struct SchemaAnalysisTest {
    schema: ViaductSchema,
    legacy_resolver_schema: ViaductSchema,
}

impl SchemaAnalysisTest {
    pub fn new() -> Self {
        Self { schema: parse(todo!("translate StringTemplateExpression at Kotlin line 32")), legacy_resolver_schema: parse(todo!("translate StringTemplateExpression at Kotlin line 112")) }
    }

    fn parse(&self, sdl: String) -> ViaductSchema { ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(sdl.trim_indent())) }

    fn type_(&self, name: String) -> TypeDef { types[name].unwrap_or_else(|| error(format!("Type {} not found in test schema", name))) }

    fn obj(&self, name: String) -> Object { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 122") }

    fn field(&self, type_name: String, field_name: String) -> Field { (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 128")).field(field_name).unwrap_or_else(|| error(format!("Field {}.{} not found in test schema", type_name, field_name))) }

    pub fn is_node_is_true_for_the_node_interface_itself(&self) {
        assert!(SchemaAnalysis::is_node(self.schema.type_("Node".to_owned())));
    }

    pub fn is_node_is_true_for_a_direct_node_implementor(&self) {
        assert!(SchemaAnalysis::is_node(self.schema.type_("Entity".to_owned())));
    }

    pub fn is_node_is_true_transitively_for_an_interface_that_extends_node_and_an_object_implementing_it(&self) {
        assert!(SchemaAnalysis::is_node(self.schema.type_("Identifiable".to_owned())));
        assert!(SchemaAnalysis::is_node(self.schema.type_("Widget".to_owned())));
    }

    pub fn is_node_is_false_for_a_plain_object_and_a_non_node_interface(&self) {
        assert_false(SchemaAnalysis::is_node(self.schema.type_("Plain".to_owned())));
        assert_false(SchemaAnalysis::is_node(self.schema.type_("Named".to_owned())));
    }

    pub fn is_id_scalar_distinguishes_the_id_scalar(&self) {
        assert!(SchemaAnalysis::is_id_scalar(self.schema.type_("ID".to_owned())));
        assert_false(SchemaAnalysis::is_id_scalar(self.schema.type_("BackingData".to_owned())));
        assert_false(SchemaAnalysis::is_id_scalar(self.schema.type_("Entity".to_owned())));
    }

    pub fn is_backing_data_type_distinguishes_the_backing_data_scalar(&self) {
        assert!(SchemaAnalysis::is_backing_data_type(self.schema.type_("BackingData".to_owned())));
        assert_false(SchemaAnalysis::is_backing_data_type(self.schema.type_("ID".to_owned())));
    }

    pub fn is_backing_data_field_is_true_only_for_a_backing_data_typed_field(&self) {
        assert!(SchemaAnalysis::is_backing_data_field(self.schema.field("Entity".to_owned(), "backing".to_owned())));
        assert_false(SchemaAnalysis::is_backing_data_field(self.schema.field("Entity".to_owned(), "name".to_owned())));
    }

    pub fn resolver_directive_config_or_null_is_null_when_no_resolver_directive_is_applied(&self) {
        assert_null(SchemaAnalysis::resolver_directive_config_or_null(self.schema.field("Plainfield".to_owned(), "x".to_owned())));
    }

    pub fn resolver_directive_config_or_null_defaults_both_flags_to_false_when_args_are_absent(&self) {
        let config = SchemaAnalysis::resolver_directive_config_or_null(self.schema.field("Defaulted".to_owned(), "x".to_owned()));
        assert_eq!(SchemaAnalysis::ResolverDirectiveConfig::new(false, false), config);
    }

    pub fn is_selective_resolver_decodes_the_is_selective_flag(&self) {
        assert!(SchemaAnalysis::is_selective_resolver(self.schema.field("Selective".to_owned(), "x".to_owned())));
        assert_false(SchemaAnalysis::is_selective_resolver(self.schema.field("Batching".to_owned(), "x".to_owned())));
        assert_false(SchemaAnalysis::is_selective_resolver(self.schema.field("Plainfield".to_owned(), "x".to_owned())));
    }

    pub fn is_selective_resolver_honors_the_legacy_selective_alias(&self) {
        assert!(SchemaAnalysis::is_selective_resolver(self.legacy_resolver_schema.field("Query".to_owned(), "x".to_owned())));
    }

    pub fn is_batching_resolver_decodes_the_is_batching_flag(&self) {
        assert!(SchemaAnalysis::is_batching_resolver(self.schema.field("Batching".to_owned(), "x".to_owned())));
        assert_false(SchemaAnalysis::is_batching_resolver(self.schema.field("Selective".to_owned(), "x".to_owned())));
        assert_false(SchemaAnalysis::is_batching_resolver(self.schema.field("Plainfield".to_owned(), "x".to_owned())));
    }

    pub fn id_of_type_name_returns_the_id_of_type_argument_when_present(&self) {
        assert_eq!("Entity".to_owned(), SchemaAnalysis::id_of_type_name(self.schema.field("Entity".to_owned(), "owner".to_owned())));
    }

    pub fn id_of_type_name_is_null_when_no_id_of_directive_is_applied(&self) {
        assert_null(SchemaAnalysis::id_of_type_name(self.schema.field("Entity".to_owned(), "name".to_owned())));
    }

    pub fn global_id_target_type_name_resolves_a_node_id_field_to_its_containing_type(&self) {
        assert_eq!("Entity".to_owned(), SchemaAnalysis::global_id_target_type_name(self.schema.field("Entity".to_owned(), "id".to_owned())));
    }

    pub fn global_id_target_type_name_resolves_an_id_of_field_to_the_id_of_type(&self) {
        assert_eq!("Entity".to_owned(), SchemaAnalysis::global_id_target_type_name(self.schema.field("Entity".to_owned(), "owner".to_owned())));
    }

    pub fn global_id_target_type_name_is_null_for_an_ordinary_field(&self) {
        assert_null(SchemaAnalysis::global_id_target_type_name(self.schema.field("Entity".to_owned(), "name".to_owned())));
    }

    pub fn global_id_target_type_name_rejects_id_of_on_a_node_id_field(&self) {
        let conflicting = parse(todo!("translate StringTemplateExpression at Kotlin line 253"));
        todo!("translate CallExpression at Kotlin line 262");
    }

    pub fn has_connection_directive_is_true_only_for_an_object_carrying_connection(&self) {
        assert!(SchemaAnalysis::has_connection_directive(self.schema.type_("WidgetConnection".to_owned())));
        assert_false(SchemaAnalysis::has_connection_directive(self.schema.type_("WidgetEdge".to_owned())));
        assert_false(SchemaAnalysis::has_connection_directive(self.schema.type_("Plain".to_owned())));
    }

    pub fn has_edge_directive_is_true_only_for_an_object_carrying_edge(&self) {
        assert!(SchemaAnalysis::has_edge_directive(self.schema.type_("WidgetEdge".to_owned())));
        assert_false(SchemaAnalysis::has_edge_directive(self.schema.type_("WidgetConnection".to_owned())));
        assert_false(SchemaAnalysis::has_edge_directive(self.schema.type_("Plain".to_owned())));
    }

    pub fn has_one_of_directive_is_true_only_for_an_input_carrying_one_of(&self) {
        assert!(SchemaAnalysis::has_one_of_directive(self.schema.type_("OneOfFilter".to_owned())));
        assert_false(SchemaAnalysis::has_one_of_directive(self.schema.type_("Filter".to_owned())));
        assert_false(SchemaAnalysis::has_one_of_directive(self.schema.type_("Plain".to_owned())));
    }

    pub fn edge_node_type_name_returns_the_node_field_s_base_type(&self) {
        assert_eq!("Widget".to_owned(), SchemaAnalysis::edge_node_type_name(self.schema.obj("WidgetEdge".to_owned())));
    }

    pub fn edge_node_type_name_throws_when_there_is_no_node_field(&self) {
        todo!("translate CallExpression at Kotlin line 303");
    }

    pub fn connection_edge_type_name_returns_the_edges_field_base_type_for_a_connection(&self) {
        assert_eq!("WidgetEdge".to_owned(), SchemaAnalysis::connection_edge_type_name(self.schema.obj("WidgetConnection".to_owned())));
    }

    pub fn connection_edge_type_name_is_null_for_a_non_connection_object(&self) {
        assert_null(SchemaAnalysis::connection_edge_type_name(self.schema.obj("Plain".to_owned())));
    }

    pub fn build_time_tenant_module_extracts_the_module_from_a_build_time_source_name(&self) {
        assert_eq!("presentation/reviews".to_owned(), SchemaAnalysis::build_time_tenant_module("modules/presentation/reviews/schema/reviews.graphqls".to_owned()));
    }

    pub fn build_time_tenant_module_normalizes_dotted_artifact_ownership_for_java_codegen(&self) {
        assert_eq!("catalog/pricing".to_owned(), SchemaAnalysis::build_time_tenant_module("viaduct/schema/module/catalog.pricing/source/schema.graphqls".to_owned()));
        assert_eq!("catalog/pricing".to_owned(), SchemaAnalysis::build_time_tenant_module("viaduct/schema/module/catalog.pricing/generated/dev.example.plugin/schema.graphqls".to_owned()));
        assert_null(SchemaAnalysis::build_time_tenant_module("viaduct/schema/plugin/dev.example.plugin/source/modules/catalog/pricing/schema/schema.graphqls".to_owned()));
    }

    pub fn build_time_tenant_module_strips_a_trailing_src_segment(&self) {
        assert_eq!("data/trip".to_owned(), SchemaAnalysis::build_time_tenant_module("modules/data/trip/src/main/schema/trip.graphqls".to_owned()));
    }

    pub fn build_time_tenant_module_is_null_for_a_non_matching_source_name(&self) {
        assert_null(SchemaAnalysis::build_time_tenant_module("some/other/path/schema.graphqls".to_owned()));
    }

    pub fn resolver_class_name_upper_cases_the_first_character_of_a_lowercase_field_name(&self) {
        assert_eq!("Profile".to_owned(), SchemaAnalysis::resolver_class_name("profile".to_owned()));
        assert_eq!("Orders".to_owned(), SchemaAnalysis::resolver_class_name("orders".to_owned()));
    }

    pub fn resolver_class_name_leaves_an_already_capitalized_field_name_unchanged(&self) {
        assert_eq!("Profile".to_owned(), SchemaAnalysis::resolver_class_name("Profile".to_owned()));
    }

    pub fn resolver_class_name_capitalizes_a_single_character_field_name(&self) {
        assert_eq!("X".to_owned(), SchemaAnalysis::resolver_class_name("x".to_owned()));
    }

    pub fn arguments_type_name_joins_the_containing_type_and_capitalized_field_name(&self) {
        assert_eq!("User_Profile_Arguments".to_owned(), SchemaAnalysis::arguments_type_name("User".to_owned(), "profile".to_owned()));
    }

    pub fn arguments_type_name_derives_the_containing_type_and_field_name_from_a_field(&self) {
        assert_eq!("Selective_X_Arguments".to_owned(), SchemaAnalysis::arguments_type_name(self.schema.field("Selective".to_owned(), "x".to_owned())));
    }

    pub fn connection_arguments_direction_is_none_when_the_field_does_not_return_a_connection(&self) {
        assert_eq!(ConnectionArgumentsDirection::none, SchemaAnalysis::connection_arguments_direction(self.schema.field("Query".to_owned(), "plainField".to_owned())));
    }

    pub fn connection_arguments_direction_is_none_for_a_connection_field_with_no_pagination_args(&self) {
        assert_eq!(ConnectionArgumentsDirection::none, SchemaAnalysis::connection_arguments_direction(self.schema.field("Query".to_owned(), "unpagedConn".to_owned())));
    }

    pub fn connection_arguments_direction_is_forward_when_only_first_is_present(&self) {
        assert_eq!(ConnectionArgumentsDirection::forward, SchemaAnalysis::connection_arguments_direction(self.schema.field("Query".to_owned(), "firstOnlyConn".to_owned())));
    }

    pub fn connection_arguments_direction_is_backward_when_only_last_is_present(&self) {
        assert_eq!(ConnectionArgumentsDirection::backward, SchemaAnalysis::connection_arguments_direction(self.schema.field("Query".to_owned(), "lastOnlyConn".to_owned())));
    }

    pub fn connection_arguments_direction_is_forward_for_first_plus_after(&self) {
        assert_eq!(ConnectionArgumentsDirection::forward, SchemaAnalysis::connection_arguments_direction(self.schema.field("Query".to_owned(), "forwardConn".to_owned())));
    }

    pub fn connection_arguments_direction_is_backward_for_last_plus_before(&self) {
        assert_eq!(ConnectionArgumentsDirection::backward, SchemaAnalysis::connection_arguments_direction(self.schema.field("Query".to_owned(), "backwardConn".to_owned())));
    }

    pub fn connection_arguments_direction_is_multidirectional_for_both_forward_and_backward_args(&self) {
        assert_eq!(ConnectionArgumentsDirection::multidirectional, SchemaAnalysis::connection_arguments_direction(self.schema.field("Query".to_owned(), "multiConn".to_owned())));
    }

    pub fn connection_argument_required_names_covers_the_whole_pair_for_each_direction(&self) {
        assert_eq!(HashSet::new(), SchemaAnalysis::connection_argument_required_names(ConnectionArgumentsDirection::none));
        assert_eq!(set_of("first".to_owned(), "after".to_owned()), SchemaAnalysis::connection_argument_required_names(ConnectionArgumentsDirection::forward));
        assert_eq!(set_of("last".to_owned(), "before".to_owned()), SchemaAnalysis::connection_argument_required_names(ConnectionArgumentsDirection::backward));
        assert_eq!(set_of("first".to_owned(), "after".to_owned(), "last".to_owned(), "before".to_owned()), SchemaAnalysis::connection_argument_required_names(ConnectionArgumentsDirection::multidirectional));
    }

    pub fn synthesized_connection_argument_names_returns_only_interface_fields_absent_from_the_schema(&self) {
        assert_eq!(set_of("after".to_owned()), SchemaAnalysis::synthesized_connection_argument_names(self.schema.field("Query".to_owned(), "firstOnlyConn".to_owned())));
        assert_eq!(set_of("first".to_owned()), SchemaAnalysis::synthesized_connection_argument_names(self.schema.field("Query".to_owned(), "afterOnlyConn".to_owned())));
        assert_eq!(set_of("before".to_owned()), SchemaAnalysis::synthesized_connection_argument_names(self.schema.field("Query".to_owned(), "lastOnlyConn".to_owned())));
        assert_eq!(set_of("last".to_owned()), SchemaAnalysis::synthesized_connection_argument_names(self.schema.field("Query".to_owned(), "beforeOnlyConn".to_owned())));
        assert_eq!(set_of("after".to_owned(), "before".to_owned()), SchemaAnalysis::synthesized_connection_argument_names(self.schema.field("Query".to_owned(), "partialMultiConn".to_owned())));
        assert_eq!(HashSet::new(), SchemaAnalysis::synthesized_connection_argument_names(self.schema.field("Query".to_owned(), "multiConn".to_owned())));
    }

    pub fn connection_argument_scalar_kind_maps_names_to_boxed_scalar_kinds(&self) {
        assert_eq!(ConnectionArgScalarKind::int, SchemaAnalysis::connection_argument_scalar_kind("first".to_owned()));
        assert_eq!(ConnectionArgScalarKind::int, SchemaAnalysis::connection_argument_scalar_kind("last".to_owned()));
        assert_eq!(ConnectionArgScalarKind::string, SchemaAnalysis::connection_argument_scalar_kind("after".to_owned()));
        assert_eq!(ConnectionArgScalarKind::string, SchemaAnalysis::connection_argument_scalar_kind("before".to_owned()));
        assert_null(SchemaAnalysis::connection_argument_scalar_kind("notAPaginationArg".to_owned()));
    }
}
