// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/ObjectBuilderGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::custom_class_builder::CustomClassBuilder;
use vd_shared_codegen::km_utils::boxing_expression;
use vd_shared_codegen::km_utils::cast_object_expression;
use vd_shared_codegen::km_utils::check_not_null_parameter_expression;
use vd_shared_codegen::names::JavaIdName;
use vd_shared_codegen::common_utils::Km;
use vd_shared_codegen::names::KmName;
use vd_shared_codegen::common_utils::name;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;
use crate::backing_data::codegen_included_fields;
use crate::viaduct_schema_extensions::connection_edge_type_name;
use crate::viaduct_schema_extensions::has_connection_directive;
use crate::viaduct_schema_extensions::type_of_node_field;

// Kotlin line 32
pub fn object_builder_gen_v2(receiver: GRTClassFilesBuilder, def: Object, container: CustomClassBuilder) -> CustomClassBuilder {
    let result = container.nested_class_builder(JavaIdName::new("Builder".to_owned()));
    ObjectBuilderGenV2::new(self, def, result, container.km_type);
    return result;
}

// Kotlin line 46
pub struct ObjectBuilderGenV2 {
    grt_class_files_builder: GRTClassFilesBuilderBase,
    def: Object,
    builder_class: CustomClassBuilder,
    builder_for: KmType,
    pkg: Inferred,
    base_type_mapper: Inferred,
    connection_info: Option<ConnectionInfo>,
}

impl ObjectBuilderGenV2 {
    pub fn new(grt_class_files_builder: GRTClassFilesBuilderBase, def: Object, builder_class: CustomClassBuilder, builder_for: KmType) -> Self {
        Self { grt_class_files_builder, def, builder_class, builder_for, pkg: grt_class_files_builder.pkg, base_type_mapper: grt_class_files_builder.base_type_mapper, connection_info: resolve_connection_info() }
    }

    fn resolve_connection_info(&self) -> Option<ConnectionInfo> {
        if !self.def.has_connection_directive { return None };
        let edge_type_name = todo!("translate CallExpression at Kotlin line 79");
        let edge_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 82").unwrap_or_else(|| error(todo!("translate StringTemplateExpression at Kotlin line 83")));
        let node_type_name = todo!("translate CallExpression at Kotlin line 84");
        return ConnectionInfo::new(edge_type_name, KmName::new(format!("{}/{}", self.pkg, edge_type_name))::as_type(), KmName::new(format!("{}/{}", self.pkg, node_type_name))::as_type());
    }

    fn add_supertype(&self) {
        let supertype = if self.connection_info != None {
            cfg.connection_builder.as_km_name.as_type().todo!("translate CallExpression at Kotlin line 98");
        } else {
            cfg.object_base_builder.as_km_name.as_type().todo!("translate CallExpression at Kotlin line 104");
        };
        self.builder_class.add_supertype(supertype);
    }

    fn add_primary_constructor(&self) -> CustomClassBuilder {
        let context_type = cfg.execution_context.as_km_name.as_type();
        let km_constructor = KmConstructor::new()::todo!("translate CallExpression at Kotlin line 114");
        add_constructor(km_constructor, build_super_call(), todo!("translate StringTemplateExpression at Kotlin line 126"));
        return self;
    }

    fn build_super_call(&self) -> String {
        let context_cast = cast_object_expression(cfg.internal_context.as_km_name.as_type(), format!("{}", v_1));
        let schema_lookup = todo!("translate StringTemplateExpression at Kotlin line 133");
        return if self.connection_info != None {
            let edge_reflection_class = KmName::new(todo!("translate StringTemplateExpression at Kotlin line 136"))::as_java_binary_name;
            todo!("translate StringTemplateExpression at Kotlin line 141");
        } else {
            format!("super({}, {}, null);", context_cast, schema_lookup);
        };
    }

    fn add_secondary_constructor_for_to_builder(&self) -> CustomClassBuilder {
        let km_constructor = KmConstructor::new()::todo!("translate CallExpression at Kotlin line 148");
        let super_call = if self.connection_info != None {
            let context_cast = cast_object_expression(cfg.execution_context.as_km_name.as_type(), format!("{}", v_1));
            let edge_reflection_class = KmName::new(todo!("translate StringTemplateExpression at Kotlin line 169"))::as_java_binary_name;
            todo!("translate StringTemplateExpression at Kotlin line 170");
        } else {
            format!("super({}, {}, {});", v_1, v_2, v_3);
        };
        self.add_constructor(km_constructor, super_call, todo!("translate CallExpression at Kotlin line 178"));
        return self;
    }

    fn add_field_setters(&self) -> CustomClassBuilder {
        todo!("translate ForExpression at Kotlin line 190");
        return self;
    }

    fn add_field_setter(&self, field: Field) {
        self.grt_class_files_builder.add_schema_grt_reference(field.type_.base_type_def);
        let field_km_type = field.km_type(self.pkg, self.base_type_mapper, true);
        let km_fun = KmFunction::new(field.name)::todo!("translate CallExpression at Kotlin line 201");
        self.add_function(km_fun, todo!("translate CallExpression at Kotlin line 212"));
    }

    fn add_put_fun(&self) -> CustomClassBuilder {
        let km_fun = KmFunction::new("put".to_owned())::todo!("translate CallExpression at Kotlin line 226");
        return add_function(km_fun, format!("{ super.put(\{}, \{}); return this; }", v_1, v_2), set_of(-1), cfg.object_base_builder.as_km_name.as_type(), vec![KmName::new("viaduct/api/internal/DynamicOutputValueBuilder".to_owned())::as_type()]);
    }

    fn add_build_fun(&self) -> CustomClassBuilder {
        let km_fun = KmFunction::new("build".to_owned())::todo!("translate CallExpression at Kotlin line 248");
        self.add_function(km_fun, todo!("translate CallExpression at Kotlin line 256"), set_of(-1));
        return self;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObjectBuilderGenV2_ConnectionInfo {
    pub edge_type_name: String,
    pub edge_km_type: KmType,
    pub node_km_type: KmType,
}

impl ObjectBuilderGenV2_ConnectionInfo {
    pub fn new(edge_type_name: String, edge_km_type: KmType, node_km_type: KmType) -> Self {
        Self { edge_type_name, edge_km_type, node_km_type }
    }
}
