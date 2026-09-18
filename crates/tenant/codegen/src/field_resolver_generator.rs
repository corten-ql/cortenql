// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/FieldResolverGenerator.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::schema_analysis::ConnectionArgumentsDirection;
use vd_shared_codegen::schema_analysis::SchemaAnalysis;
use vd_shared_codegen::km_utils::kotlin_type_string;
use vd_shared_codegen::st_utils::STContents;
use vd_shared_codegen::names::JavaName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::viaduct_schema_extensions::has_connection_directive;
use crate::viaduct_schema_extensions::is_batching_resolver;
use crate::viaduct_schema_extensions::is_selective_resolver;
use crate::viaduct_schema_extensions::mutation_namespace_type_names;
use crate::viaduct_schema_extensions::tenant_module;
use crate::tenant_module_name::tenant_module_name_from_package;

// Kotlin line 19
pub const RESOLVER_DIRECTIVE: &'static str = "resolver";

// Kotlin line 21
pub fn generate_field_resolvers(receiver: ViaductSchema, args: Args) {
    FieldResolverGenerator::new(self, args.tenant_package, args.tenant_package_prefix, args.tenant_schema_module_prefix, args.resolver_generated_dir, args.grt_package, args.is_feature_app_test, args.base_type_mapper, todo!("translate SafeQualifiedExpression at Kotlin line 31"), todo!("translate SafeQualifiedExpression at Kotlin line 32"))::generate();
}

// Kotlin line 36
pub struct FieldResolverGenerator {
    schema: ViaductSchema,
    tenant_package: String,
    tenant_package_prefix: String,
    tenant_schema_module_prefix: Option<String>,
    resolver_generated_dir: File,
    grt_package: String,
    is_feature_app_test: bool,
    base_type_mapper: BaseTypeMapper,
    query_type_name: Option<String>,
    mutation_type_name: Option<String>,
}

impl FieldResolverGenerator {
    pub fn new(schema: ViaductSchema, tenant_package: String, tenant_package_prefix: String, tenant_schema_module_prefix: Option<String>, resolver_generated_dir: File, grt_package: String, is_feature_app_test: bool, base_type_mapper: BaseTypeMapper, query_type_name: Option<String>, mutation_type_name: Option<String>) -> Self {
        Self { schema, tenant_package, tenant_package_prefix, tenant_schema_module_prefix, resolver_generated_dir, grt_package, is_feature_app_test, base_type_mapper, query_type_name, mutation_type_name }
    }

    pub fn generate(&self) {
        let type_to_fields = self.schema.types.values.todo!("translate CallExpression at Kotlin line 49");
        let mutation_namespace_names = self.schema.mutation_namespace_type_names();
        todo!("translate ForExpression at Kotlin line 55");
    }

    fn tenant_resolver_fields(&self, type_def: TypeDef) -> Option<Vec<Field>> {
        if todo!("translate IsExpression at Kotlin line 65") { return None };
        let target_tenant_module = tenant_module_name_from_package(self.tenant_package, self.tenant_package_prefix);
        let resolver_fields = vec![];
        todo!("translate ForExpression at Kotlin line 69");
        return resolver_fields;
    }
}

// Kotlin line 82
pub fn tenant_owns_module(source_tenant_module: Option<String>, target_tenant_module: String, tenant_schema_module_prefix: Option<String>) -> bool {
    if source_tenant_module == None { return false };
    if tenant_schema_module_prefix != None {
        return source_tenant_module == tenant_schema_module_prefix || source_tenant_module.starts_with(format!("{}/", tenant_schema_module_prefix));
    };
    return source_tenant_module == target_tenant_module;
}

// Kotlin line 99
pub fn gen_resolver(type_name: String, fields: Vec<Field>, tenant_package: String, grt_package: String, base_type_mapper: BaseTypeMapper, query_type_name: Option<String>, mutation_type_name: Option<String>, mutation_namespace_names: HashSet<String>) -> STContents { STContents::new(st_group, ResolversModelImpl::new(tenant_package, grt_package, type_name, fields, base_type_mapper, query_type_name, mutation_type_name, mutation_namespace_names)) }

// Kotlin line 111
pub trait ResolversModel {
    fn pkg(&self) -> String;
    fn type_name(&self) -> String;
    fn resolvers(&self) -> Vec<ResolverModel>;
}

// Kotlin line 117
pub trait ResolverModel {
    fn gql_type_name(&self) -> String;
    fn gql_field_name(&self) -> String;
    fn resolver_name(&self) -> String;
    fn selective(&self) -> bool;
    fn selective_literal(&self) -> String;
    fn batching(&self) -> bool;
    fn batching_literal(&self) -> String;
    fn type_specifier(&self) -> String;
    fn ctx_interface(&self) -> String;
    fn selective_ctx_interface(&self) -> String;
    fn ctx_output_type(&self) -> String;
    fn owns_selections(&self) -> bool;
    fn resolver_base(&self) -> String;
    fn resolver_base_generic(&self) -> String;
}

// Kotlin line 134
pub struct ResolversModelImpl {
    pub tenant_package: String,
    pub grt_package: String,
    pub type_name: String,
    pub fields: Vec<Field>,
    pub base_type_mapper: BaseTypeMapper,
    pub query_type_name: Option<String>,
    pub mutation_type_name: Option<String>,
    pub mutation_namespace_names: HashSet<String>,
    pub pkg: String,
    pub resolvers: Vec<ResolverModel>,
}

impl ResolversModelImpl {
    pub fn new(tenant_package: String, grt_package: String, type_name: String, fields: Vec<Field>, base_type_mapper: BaseTypeMapper, query_type_name: Option<String>, mutation_type_name: Option<String>, mutation_namespace_names: HashSet<String>) -> Self {
        Self { tenant_package, grt_package, type_name, fields, base_type_mapper, query_type_name, mutation_type_name, mutation_namespace_names, pkg: tenant_package, resolvers: fields.todo!("translate CallExpression at Kotlin line 145") }
    }
}

// Kotlin line 148
pub struct ResolverModelImpl {
    pub field: Field,
    pub grt_package: String,
    pub base_type_mapper: BaseTypeMapper,
    pub query_type_name: Option<String>,
    pub mutation_type_name: Option<String>,
    pub mutation_namespace_names: HashSet<String>,
    pub gql_type_name: String,
    pub gql_field_name: String,
    pub resolver_name: String,
    pub selective: bool,
    pub selective_literal: String,
    pub batching: bool,
    pub batching_literal: String,
    query_grt_type_name: String,
    mutation_grt_type_name: String,
    grt_type_name: String,
    grt_args_name: String,
    grt_output_name: String,
    has_connection_arguments: bool,
    pub type_specifier: String,
    pub ctx_output_type: String,
    pub owns_selections: bool,
    pub ctx_interface: String,
    pub selective_ctx_interface: String,
    pub resolver_base: String,
    pub resolver_base_generic: String,
}

impl ResolverModelImpl {
    pub fn new(field: Field, grt_package: String, base_type_mapper: BaseTypeMapper, query_type_name: Option<String>, mutation_type_name: Option<String>, mutation_namespace_names: HashSet<String>) -> Self {
        Self { field, grt_package, base_type_mapper, query_type_name, mutation_type_name, mutation_namespace_names, gql_type_name: self.field.containing_def.name, gql_field_name: self.field.name, resolver_name: SchemaAnalysis::resolver_class_name(self.gql_field_name), selective: if is_mutation_side_type(field.containing_def.name) {
        todo!("translate CallExpression at Kotlin line 168");
        false;
    } else {
        field.is_selective_resolver;
    }, selective_literal: self.selective.to_string(), batching: if is_mutation_side_type(field.containing_def.name) {
        todo!("translate CallExpression at Kotlin line 177");
        false;
    } else {
        field.is_batching_resolver;
    }, batching_literal: self.batching.to_string(), query_grt_type_name: todo!("translate StringTemplateExpression at Kotlin line 186"), mutation_grt_type_name: if mutation_type_name != None { format!("{}.{}", grt_package, mutation_type_name) } else { "viaduct.api.types.Mutation".to_owned() }, grt_type_name: format!("{}.{}", grt_package, self.gql_type_name), grt_args_name: if field.has_args {
        todo!("translate StringTemplateExpression at Kotlin line 191");
    } else {
        "viaduct.api.types.Arguments.NoArguments".to_owned();
    }, grt_output_name: if field.type_.base_type_def.is_composite {
        todo!("translate StringTemplateExpression at Kotlin line 197");
    } else {
        "viaduct.api.types.CompositeOutput.NotComposite".to_owned();
    }, has_connection_arguments: field.type_.base_type_def.has_connection_directive && SchemaAnalysis::connection_arguments_direction(field) != ConnectionArgumentsDirection::none, type_specifier: field.km_type(JavaName::new(grt_package)::as_km_name, base_type_mapper).kotlin_type_string, ctx_output_type: self.grt_output_name, owns_selections: self.selective && field.type_.base_type_def.is_composite, ctx_interface: todo!("derive property at Kotlin line 213"), selective_ctx_interface: format!("viaduct.api.context.SelectiveFieldExecutionContext<{}>", self.grt_output_name), resolver_base: todo!("derive property at Kotlin line 223"), resolver_base_generic: format!("viaduct.api.ResolverBase<{}>", self.type_specifier) }
    }

    fn is_mutation_side_type(&self, name: String) -> bool { name == (self.mutation_type_name.unwrap_or_else(|| "Mutation".to_owned())) || todo!("translate BinaryExpression at Kotlin line 165") }
}

// Kotlin line 235
pub fn resolvers_st() -> Inferred { st_template(todo!("translate StringTemplateExpression at Kotlin line 236")) }

// Kotlin line 257
pub fn resolver_st() -> Inferred { st_template("resolver(mdl)".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 259")) }

// Kotlin line 297
pub fn st_group() -> Inferred { resolvers_st + resolver_st }
