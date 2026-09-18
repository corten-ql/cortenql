// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/InputGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::schema_analysis::SchemaAnalysis;
use vd_shared_codegen::custom_class_builder::CustomClassBuilder;
use vd_shared_codegen::km_property_builder::KmPropertyBuilder;
use vd_shared_codegen::km_utils::cast_object_expression;
use vd_shared_codegen::names::JavaIdName;
use vd_shared_codegen::common_utils::Km;
use vd_shared_codegen::names::KmName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;
use crate::connection_arguments_info::ConnectionArgumentsInfo;

// Kotlin line 28
pub fn input_gen(receiver: GRTClassFilesBuilder, def: Input) {
    make_input_class(def.name.km_fqn(self.pkg), def.fields, cfg.input_grt.as_km_name).todo!("translate CallExpression at Kotlin line 33");
}

// Kotlin line 39
pub fn field_arguments_input_gen(receiver: GRTClassFilesBuilder, field: Field) {
    if field.args.none() { return };
    let connection_args_info = ConnectionArgumentsInfo::from(field);
    let arguments_simple_name = cfg.argument_type_name(field);
    let synthesized_connection_args = SchemaAnalysis::synthesized_connection_argument_names(field);
    let builder = make_input_class(arguments_simple_name.km_fqn(pkg), field.args, cfg.arguments_grt.as_km_name, connection_args_info.override_field_names, field, synthesized_connection_args);
    todo!("translate SafeQualifiedExpression at Kotlin line 61");
    reflected_type_gen(arguments_simple_name, builder);
    fields_object_gen(arguments_simple_name, field.args, builder);
}

// Kotlin line 70
fn make_input_class(receiver: GRTClassFilesBuilder, class_name: KmName, fields: Vec<HasDefaultValue>, tagging_interface: KmName, override_field_names: HashSet<String>, containing_field: Option<Field>, synthesized_connection_args: HashSet<String>) -> CustomClassBuilder {
    let builder = km_class_files_builder.custom_class_builder(ClassKind::class, class_name);
    InputClassGen::new(self, fields, builder, override_field_names, synthesized_connection_args);
    builder.add_supertype(tagging_interface.as_type());
    self.input_builder_gen(fields, builder, tagging_interface, containing_field);
    builder.add_input_of_object();
    return builder;
}

// Kotlin line 90
pub struct InputClassGen {
    grt_class_files_builder: GRTClassFilesBuilderBase,
    fields: Vec<HasDefaultValue>,
    input_class: CustomClassBuilder,
    override_field_names: HashSet<String>,
    synthesized_connection_args: HashSet<String>,
    pkg: Inferred,
    base_type_mapper: Inferred,
    context_type: Inferred,
    graph_ql_input_object_type: Inferred,
}

impl InputClassGen {
    pub fn new(grt_class_files_builder: GRTClassFilesBuilderBase, fields: Vec<HasDefaultValue>, input_class: CustomClassBuilder, override_field_names: HashSet<String>, synthesized_connection_args: HashSet<String>) -> Self {
        Self { grt_class_files_builder, fields, input_class, override_field_names, synthesized_connection_args, pkg: grt_class_files_builder.pkg, base_type_mapper: grt_class_files_builder.base_type_mapper, context_type: cfg.internal_context.as_km_name.as_type(), graph_ql_input_object_type: KmName::new("graphql/schema/GraphQLInputObjectType".to_owned())::as_type() }
    }

    fn add_synthesized_connection_arg_properties(&self) -> CustomClassBuilder {
        todo!("translate ForExpression at Kotlin line 122");
        return self;
    }

    fn add_context_property(&self) -> CustomClassBuilder { add_property(KmPropertyBuilder::new(JavaIdName::new("context".to_owned()), self.context_type, self.context_type, false, true)::todo!("translate CallExpression at Kotlin line 163")) }

    fn add_input_data_property(&self) -> CustomClassBuilder {
        let input_data_type = Km::map::as_type()::todo!("translate CallExpression at Kotlin line 170");
        self.add_property(KmPropertyBuilder::new(JavaIdName::new("inputData".to_owned()), input_data_type, input_data_type, false, true)::todo!("translate CallExpression at Kotlin line 188"));
        return self;
    }

    fn add_graph_ql_input_object_type_property(&self) -> CustomClassBuilder { add_property(KmPropertyBuilder::new(JavaIdName::new("graphQLInputObjectType".to_owned()), self.graph_ql_input_object_type, self.graph_ql_input_object_type, false, true)::todo!("translate CallExpression at Kotlin line 205")) }

    fn add_primary_constructor(&self) -> CustomClassBuilder {
        let km_constructor = KmConstructor::new()::todo!("translate CallExpression at Kotlin line 212");
        self.add_constructor(km_constructor, todo!("translate CallExpression at Kotlin line 241"));
        return self;
    }

    fn add_field_properties(&self) -> CustomClassBuilder {
        todo!("translate ForExpression at Kotlin line 255");
        return self;
    }

    fn add_field_property(&self, field: HasDefaultValue) {
        self.grt_class_files_builder.add_schema_grt_reference(field.type_.base_type_def);
        let field_type = field.km_type(self.pkg, self.base_type_mapper);
        if todo!("translate BinaryExpression at Kotlin line 270") {
            todo!("translate CallExpression at Kotlin line 271");
        };
        let km_property = KmPropertyBuilder::new(JavaIdName::new(field.name), field_type, field_type, false, false)::todo!("translate CallExpression at Kotlin line 282");
        self.add_property(km_property);
    }

    fn add_to_builder_fun(&self) -> CustomClassBuilder {
        let builder_name = self.km_name.append(".Builder".to_owned());
        let km_fun = KmFunction::new("toBuilder".to_owned())::todo!("translate CallExpression at Kotlin line 301");
        self.add_function(km_fun, todo!("translate CallExpression at Kotlin line 310"));
        return self;
    }
}

// Kotlin line 323
fn add_input_of_object(receiver: CustomClassBuilder) {
    add_of_object(cfg.execution_context.as_km_name.as_type());
}
