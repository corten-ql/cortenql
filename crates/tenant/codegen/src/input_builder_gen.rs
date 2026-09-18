// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/InputBuilderGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::custom_class_builder::CustomClassBuilder;
use vd_shared_codegen::km_property_builder::KmPropertyBuilder;
use vd_shared_codegen::km_utils::boxing_expression;
use vd_shared_codegen::km_utils::cast_object_expression;
use vd_shared_codegen::km_utils::check_not_null_parameter_expression;
use vd_shared_codegen::names::JavaIdName;
use vd_shared_codegen::names::JavaName;
use vd_shared_codegen::common_utils::Km;
use vd_shared_codegen::names::KmName;
use vd_shared_codegen::common_utils::name;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::input_type_factory_config::InputTypeFactoryConfig;
use crate::config::cfg;

// Kotlin line 32
pub fn input_builder_gen(receiver: GRTClassFilesBuilder, fields: Vec<HasDefaultValue>, container: CustomClassBuilder, input_tagging_interface: KmName, containing_field: Option<Field>) -> CustomClassBuilder {
    let result = container.nested_class_builder(JavaIdName::new("Builder".to_owned()));
    InputBuilderGenV2::new(self, fields, container, result, container.km_type, input_tagging_interface, containing_field);
    return result;
}

// Kotlin line 51
pub struct InputBuilderGenV2 {
    grt_class_files_builder: GRTClassFilesBuilderBase,
    fields: Vec<HasDefaultValue>,
    builder_builder: CustomClassBuilder,
    builder_class: CustomClassBuilder,
    builder_for: KmType,
    input_tagging_interface: KmName,
    containing_field: Option<Field>,
    pkg: Inferred,
    base_type_mapper: Inferred,
    internal_context_type: Inferred,
    execution_context_type: Inferred,
    graph_ql_input_object_type: Inferred,
}

impl InputBuilderGenV2 {
    pub fn new(grt_class_files_builder: GRTClassFilesBuilderBase, fields: Vec<HasDefaultValue>, builder_builder: CustomClassBuilder, builder_class: CustomClassBuilder, builder_for: KmType, input_tagging_interface: KmName, containing_field: Option<Field>) -> Self {
        Self { grt_class_files_builder, fields, builder_builder, builder_class, builder_for, input_tagging_interface, containing_field, pkg: grt_class_files_builder.pkg, base_type_mapper: grt_class_files_builder.base_type_mapper, internal_context_type: cfg.internal_context.as_km_name.as_type(), execution_context_type: cfg.execution_context.as_km_name.as_type(), graph_ql_input_object_type: KmName::new("graphql/schema/GraphQLInputObjectType".to_owned())::as_type() }
    }

    fn add_input_value_builder_supertype(&self) -> CustomClassBuilder {
        let input_value_builder_type = cfg.input_value_builder.as_km_name.as_type().todo!("translate CallExpression at Kotlin line 84");
        return add_supertype(input_value_builder_type);
    }

    fn add_context_property(&self) -> CustomClassBuilder { add_property(KmPropertyBuilder::new(JavaIdName::new("context".to_owned()), self.internal_context_type, self.internal_context_type, false, true)::todo!("translate CallExpression at Kotlin line 98")) }

    fn add_input_data_property(&self) -> CustomClassBuilder {
        let input_data_type = Km::mutable_map::as_type()::todo!("translate CallExpression at Kotlin line 105");
        self.add_property(KmPropertyBuilder::new(JavaIdName::new("inputData".to_owned()), input_data_type, input_data_type, false, true)::todo!("translate CallExpression at Kotlin line 123"));
        return self;
    }

    fn add_graph_ql_input_object_type_property(&self) -> CustomClassBuilder { add_property(KmPropertyBuilder::new(JavaIdName::new("graphQLInputObjectType".to_owned()), self.graph_ql_input_object_type, self.graph_ql_input_object_type, false, true)::todo!("translate CallExpression at Kotlin line 140")) }

    fn add_internal_constructor_with_context_and_graphql_type(&self) -> CustomClassBuilder {
        let input_data_type = Km::mutable_map::as_type()::todo!("translate CallExpression at Kotlin line 147");
        let km_constructor = KmConstructor::new()::todo!("translate CallExpression at Kotlin line 158");
        self.add_constructor(km_constructor, todo!("translate CallExpression at Kotlin line 180"), map_of(todo!("translate BinaryExpression at Kotlin line 193")));
        return self;
    }

    fn add_public_constructor_with_context(&self) -> CustomClassBuilder {
        let km_constructor = KmConstructor::new()::todo!("translate CallExpression at Kotlin line 200");
        let class_name = self.builder_builder.km_type.name.to_string().split("/".to_owned()).last();
        let input_type_factory_method = InputTypeFactoryConfig::get_factory_method_name(self.input_tagging_interface);
        let input_type_factory_call = if self.containing_field != None {
            todo!("translate StringTemplateExpression at Kotlin line 213");
        } else {
            todo!("translate StringTemplateExpression at Kotlin line 220");
        };
        self.add_constructor(km_constructor, todo!("translate StringTemplateExpression at Kotlin line 228").trim_indent(), todo!("translate CallExpression at Kotlin line 235"));
        return self;
    }

    fn add_field_setters(&self) -> CustomClassBuilder {
        todo!("translate ForExpression at Kotlin line 246");
        return self;
    }

    fn add_field_setter(&self, field: HasDefaultValue) {
        self.grt_class_files_builder.add_schema_grt_reference(field.type_.base_type_def);
        let field_km_type = field.km_type(self.pkg, self.base_type_mapper, true);
        let km_fun = KmFunction::new(field.name)::todo!("translate CallExpression at Kotlin line 257");
        km_fun.value_parameters.add(KmValueParameter::new("value".to_owned())::todo!("translate CallExpression at Kotlin line 264"));
        self.add_function(km_fun, todo!("translate CallExpression at Kotlin line 271"));
    }

    fn add_build_fun(&self) -> CustomClassBuilder {
        let km_fun = KmFunction::new("build".to_owned())::todo!("translate CallExpression at Kotlin line 285");
        self.add_function(km_fun, todo!("translate CallExpression at Kotlin line 293"), set_of(-1));
        return self;
    }
}
