// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/ObjectGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::generated_accessor_names::GeneratedAccessorNames;
use vd_shared_codegen::custom_class_builder::CustomClassBuilder;
use vd_shared_codegen::km_property_builder::KmPropertyBuilder;
use vd_shared_codegen::km_utils::boxed_java_name;
use vd_shared_codegen::km_utils::cast_object_expression;
use vd_shared_codegen::km_utils::check_not_null_parameter_expression;
use vd_shared_codegen::km_utils::check_not_null_parameter_expressions;
use vd_shared_codegen::km_utils::getter_name;
use vd_shared_codegen::names::JavaIdName;
use vd_shared_codegen::common_utils::Km;
use vd_shared_codegen::names::KmName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::accessor_form::AccessorForm;
use crate::config::cfg;
use crate::backing_data::codegen_included_fields;
use crate::viaduct_schema_extensions::connection_edge_type_name;
use crate::viaduct_schema_extensions::has_connection_directive;
use crate::viaduct_schema_extensions::has_edge_directive;
use crate::viaduct_schema_extensions::is_node;
use crate::viaduct_schema_extensions::root_object_fields;
use crate::viaduct_schema_extensions::type_of_node_field;

// Kotlin line 43
pub fn object_gen_v2(receiver: GRTClassFilesBuilder, def: Object) {
    let builder = self.km_class_files_builder.custom_class_builder(ClassKind::class, def.name.km_fqn(self.pkg));
    ObjectClassGenV2::new(self, def, builder);
    self.object_builder_gen_v2(def, builder);
    self.reflected_type_gen(def, builder);
    self.fields_object_gen(def, builder);
}

// Kotlin line 55
pub struct ObjectClassGenV2 {
    grt_class_files_builder: GRTClassFilesBuilder,
    def: Object,
    object_class: CustomClassBuilder,
    pkg: Inferred,
    base_type_mapper: Inferred,
}

impl ObjectClassGenV2 {
    pub fn new(grt_class_files_builder: GRTClassFilesBuilder, def: Object, object_class: CustomClassBuilder) -> Self {
        Self { grt_class_files_builder, def, object_class, pkg: grt_class_files_builder.pkg, base_type_mapper: grt_class_files_builder.base_type_mapper }
    }

    fn add_connection_interface(&self) {
        let edge_type_name = self.def.connection_edge_type_name.unwrap_or_else(|| return);
        let edge_type_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 118").unwrap_or_else(|| return);
        let node_type_name = edge_type_def.type_of_node_field;
        let edge_km_type = KmName::new(format!("{}/{}", self.pkg, edge_type_name))::as_type();
        let node_km_type = KmName::new(format!("{}/{}", self.pkg, node_type_name))::as_type();
        let connection_type = cfg.connection_grt.as_km_name.as_type().todo!("translate CallExpression at Kotlin line 124");
        self.object_class.add_supertype(connection_type);
    }

    fn add_edge_interface(&self) {
        let node_type_name = self.def.type_of_node_field;
        let node_km_type = KmName::new(format!("{}/{}", self.pkg, node_type_name))::as_type();
        let edge_type = cfg.edge_grt.as_km_name.as_type().todo!("translate CallExpression at Kotlin line 140");
        self.object_class.add_supertype(edge_type);
    }

    fn add_primary_constructor(&self) -> CustomClassBuilder {
        let km_constructor = KmConstructor::new()::todo!("translate CallExpression at Kotlin line 147");
        self.add_constructor(km_constructor, format!("super({}, {});", v_1, v_2), todo!("translate CallExpression at Kotlin line 165"));
        return self;
    }

    fn add_field_getters(&self) -> CustomClassBuilder {
        GeneratedAccessorNames::validate_no_collisions(self.def.name, self.def.codegen_included_fields.todo!("translate CallExpression at Kotlin line 178"), cfg.field_accessor_suffixes);
        todo!("translate ForExpression at Kotlin line 182");
        return self;
    }

    fn add_field_getter(&self, field: Field, form: AccessorForm) {
        self.grt_class_files_builder.add_schema_grt_reference(field.type_.base_type_def);
        let method_name = form.method_name(getter_name(field.name));
        let km_fun = KmFunction::new(method_name)::todo!("translate CallExpression at Kotlin line 199");
        let return_type = field.km_type(self.pkg, self.base_type_mapper).todo!("translate CallExpression at Kotlin line 213");
        let fetch_expr = field.fetch_expression(format!("{}", v_1), form.fetch_method);
        let bridge = field.covariant_return_type_bridge(return_type, fetch_expr);
        self.add_function_with_return_type_bridge(km_fun, return_body(return_type, fetch_expr), bridge);
    }

    fn add_field_getter_to_pass_default_value(&self, field: Field, form: AccessorForm) {
        self.grt_class_files_builder.add_schema_grt_reference(field.type_.base_type_def);
        let method_name = form.method_name(getter_name(field.name));
        let km_fun = KmFunction::new(method_name)::todo!("translate CallExpression at Kotlin line 233");
        let bridge = field.covariant_return_type_bridge(km_fun.return_type, field.fetch_expression("(String)null".to_owned(), form.fetch_method));
        self.add_function_with_return_type_bridge(km_fun, todo!("translate CallExpression at Kotlin line 245"), bridge);
    }

    fn add_function_with_return_type_bridge(&self, function: KmFunction, body: String, bridge: Option<ReturnTypeBridge>) {
        self.add_function(function, body, todo!("translate SafeQualifiedExpression at Kotlin line 262").unwrap_or_else(|| HashSet::new()), todo!("translate SafeQualifiedExpression at Kotlin line 263"), todo!("translate SafeQualifiedExpression at Kotlin line 264"));
    }

    fn return_body(&self, return_type: KmType, expression: String) -> String { todo!("translate CallExpression at Kotlin line 272") }

    fn fetch_expression(&self, alias_expression: String, fetch_method: String) -> String { todo!("translate CallExpression at Kotlin line 284") }

    fn covariant_override_bridge_return_type(&self, return_km_type: KmType) -> Option<KmType> {
        if !is_override { return None };
        let overridden_field = self.def.find_overridden_field_with_different_type(name, return_km_type).unwrap_or_else(|| return None);
        self.grt_class_files_builder.add_schema_grt_reference(overridden_field.type_.base_type_def);
        return overridden_field.km_type(self.pkg, self.base_type_mapper);
    }

    fn covariant_return_type_bridge(&self, return_type: KmType, fetch_expr: String) -> Option<ReturnTypeBridge> {
        let bridge_return_type = todo!("translate SafeQualifiedExpression at Kotlin line 305").unwrap_or_else(|| return None);
        if bridge_return_type.java_type_name == return_type.java_type_name { return None };
        return ReturnTypeBridge::new(bridge_return_type, return_body(bridge_return_type, fetch_expr));
    }

    fn find_overridden_field_with_different_type(&self, field_name: String, concrete_type: KmType) -> Option<Field> { supers.todo!("translate CallExpression at Kotlin line 321") }

    fn find_field_with_different_type_in_hierarchy(&self, field_name: String, concrete_type: KmType) -> Option<Field> {
        let f = field(field_name);
        if f != None && f.km_type(self.pkg, self.base_type_mapper).java_type_name != concrete_type.java_type_name { return f };
        return supers.todo!("translate CallExpression at Kotlin line 329");
    }

    fn add_of_object(&self) -> CustomClassBuilder {
        add_of_object(cfg.execution_context.as_km_name.as_type());
        return self;
    }

    fn add_root_field_references(&self) -> CustomClassBuilder {
        let fields = self.def.root_object_fields(self.grt_class_files_builder.reverse_schema, self.grt_class_files_builder.schema.query_type_def);
        if fields.is_empty() { return self };
        let companion = companion_object_builder();
        fields.todo!("translate CallExpression at Kotlin line 343");
        return self;
    }

    fn add_stored_property(&self, name: String, type_: KmType) {
        add_property(KmPropertyBuilder::new(JavaIdName::new(name), type_, type_, false, true)::todo!("translate CallExpression at Kotlin line 373"));
    }

    fn add_root_field_reference_method(&self, field: Field, arguments_class: Option<CustomClassBuilder>, call_class: CustomClassBuilder) {
        let return_type = root_field_call_type(field);
        let function = KmFunction::new(field.name)::todo!("translate CallExpression at Kotlin line 386");
        add_function(function, todo!("translate CallExpression at Kotlin line 399"));
    }

    fn add_root_field_call(&self, field: Field, arguments_class: Option<CustomClassBuilder>) {
        let return_type = field.km_type(self.pkg, self.base_type_mapper).todo!("translate CallExpression at Kotlin line 415");
        add_supertype(root_field_call_type(field));
        todo!("translate SafeQualifiedExpression at Kotlin line 418");
        add_function(KmFunction::new("field".to_owned())::todo!("translate CallExpression at Kotlin line 425"), root_field_call_field_body(field));
        add_function(KmFunction::new("arguments".to_owned())::todo!("translate CallExpression at Kotlin line 433"), root_field_call_arguments_body(field, arguments_class));
    }

    fn add_properties_constructor(&self, properties: Vec<(String, KmType)>) {
        let constructor = KmConstructor::new()::todo!("translate CallExpression at Kotlin line 446");
        add_constructor(constructor, todo!("translate CallExpression at Kotlin line 454"));
    }

    fn root_field_call_field_body(&self, field: Field) -> String {
        let fields_name = self.object_class.km_name.append(".Fields".to_owned()).as_java_binary_name;
        return todo!("translate StringTemplateExpression at Kotlin line 467");
    }

    fn root_field_call_arguments_body(&self, field: Field, arguments_class: Option<CustomClassBuilder>) -> String { todo!("translate CallExpression at Kotlin line 474") }

    fn root_object_field_type(&self, unwrapped_type: KmType) -> KmType { cfg.reflected_root_object_field.as_km_name.as_type().todo!("translate CallExpression at Kotlin line 495") }

    fn root_field_call_type(&self, field: Field) -> KmType { cfg.root_field_call.as_km_name.as_type().todo!("translate CallExpression at Kotlin line 502") }

    fn root_field_reference_configure_type(&self, arguments_class: CustomClassBuilder) -> KmType { Km::function1::as_type()::todo!("translate CallExpression at Kotlin line 508") }

    fn add_argument_setter(&self, arg: FieldArg) {
        let arg_type = arg.km_type(self.pkg, self.base_type_mapper, true);
        let function = KmFunction::new(arg.name)::todo!("translate CallExpression at Kotlin line 516");
        add_function(function, todo!("translate CallExpression at Kotlin line 524"));
    }

    fn add_to_builder_fun(&self) -> CustomClassBuilder {
        let builder_name = self.km_name.append(".Builder".to_owned());
        let km_fun = KmFunction::new("toBuilder".to_owned())::todo!("translate CallExpression at Kotlin line 535");
        self.add_function(km_fun, todo!("translate CallExpression at Kotlin line 543"));
        return self;
    }

    fn root_field_reference_arguments_name(&self, field: Field) -> String { field.name.todo!("translate CallExpression at Kotlin line 556") + "Arguments".to_owned() }

    fn root_field_call_name(&self, field: Field) -> String { field.name.todo!("translate CallExpression at Kotlin line 558") + "RootFieldCall".to_owned() }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObjectClassGenV2_ReturnTypeBridge {
    pub return_type: KmType,
    pub body: String,
}

impl ObjectClassGenV2_ReturnTypeBridge {
    pub fn new(return_type: KmType, body: String) -> Self {
        Self { return_type, body }
    }
}
