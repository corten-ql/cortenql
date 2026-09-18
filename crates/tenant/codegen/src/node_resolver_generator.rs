// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/NodeResolverGenerator.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::st_utils::STContents;
use vd_shared_viaductschema::schema_provenance::SchemaProvenance;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::viaduct_schema_extensions::is_batching_resolver;
use crate::viaduct_schema_extensions::is_node;
use crate::viaduct_schema_extensions::is_selective_resolver;
use crate::viaduct_schema_extensions::tenant_module;
use crate::tenant_module_name::tenant_module_name_from_package;

// Kotlin line 14
pub const RESOLVER_DIRECTIVE: &'static str = "resolver";

// Kotlin line 16
pub fn generate_node_resolvers(receiver: ViaductSchema, args: Args) {
    let gen_ = NodeResolverGenerator::new(self, args.tenant_package, args.tenant_package_prefix, args.tenant_schema_module_prefix, args.grt_package, args.resolver_generated_dir, args.is_feature_app_test);
    gen_.generate();
}

// Kotlin line 29
pub struct NodeResolverGenerator {
    schema: ViaductSchema,
    tenant_package: String,
    tenant_package_prefix: String,
    tenant_schema_module_prefix: Option<String>,
    grt_package: String,
    resolver_generated_dir: File,
    is_feature_app_test: bool,
    target_tenant_module: Inferred,
}

impl NodeResolverGenerator {
    pub fn new(schema: ViaductSchema, tenant_package: String, tenant_package_prefix: String, tenant_schema_module_prefix: Option<String>, grt_package: String, resolver_generated_dir: File, is_feature_app_test: bool) -> Self {
        Self { schema, tenant_package, tenant_package_prefix, tenant_schema_module_prefix, grt_package, resolver_generated_dir, is_feature_app_test, target_tenant_module: tenant_module_name_from_package(tenant_package, tenant_package_prefix) }
    }

    pub fn generate(&self) {
        let tenant_owned_nodes = self.schema.types.values.todo!("translate CallExpression at Kotlin line 42").todo!("translate CallExpression at Kotlin line 45");
        todo!("translate SafeQualifiedExpression at Kotlin line 47");
    }

    fn is_tenant_owned_node(&self, def: TypeDef) -> bool {
        return if !self.is_feature_app_test {
            let target = if SchemaProvenance::parse(todo!("translate SafeQualifiedExpression at Kotlin line 57")) == None && self.tenant_package.starts_with("viaduct.testapps.".to_owned()) {
                self.tenant_package.replace('.', '/');
            } else {
                self.target_tenant_module;
            };
            def.is_node && tenant_owns_module(todo!("translate SafeQualifiedExpression at Kotlin line 62"), target, self.tenant_schema_module_prefix);
        } else {
            def.is_node;
        };
    }

    fn has_resolver_directive(&self, def: TypeDef) -> bool { def.has_applied_directive(RESOLVER_DIRECTIVE) }
}

// Kotlin line 71
#[derive(Debug, Clone, PartialEq)]
pub struct NodeResolverConfig {
    pub type_name: String,
    pub is_selective: bool,
    pub is_batching: bool,
}

impl NodeResolverConfig {
    pub fn new(type_name: String, is_selective: bool, is_batching: bool) -> Self {
        Self { type_name, is_selective, is_batching }
    }
}

// Kotlin line 77
pub fn gen_node_resolvers(types: Vec<NodeResolverConfig>, tenant_package: String, grt_package: String) -> Option<STContents> { if types.is_empty() {
    None;
} else {
    STContents::new(st_group, NodesModelImpl::new(tenant_package, grt_package, types));
} }

// Kotlin line 88
pub trait NodesModel {
    fn tenant_package(&self) -> String;
    fn nodes(&self) -> Vec<NodeModel>;
}

// Kotlin line 93
pub trait NodeModel {
    fn grt_package(&self) -> String;
    fn type_name(&self) -> String;
    fn selective(&self) -> bool;
    fn selective_literal(&self) -> String;
    fn batching(&self) -> bool;
    fn batching_literal(&self) -> String;
    fn ctx_interface(&self) -> String;
}

// Kotlin line 103
pub struct NodesModelImpl {
    pub tenant_package: String,
    pub grt_package: String,
    pub type_names: Vec<NodeResolverConfig>,
    pub nodes: Vec<NodeModel>,
}

impl NodesModelImpl {
    pub fn new(tenant_package: String, grt_package: String, type_names: Vec<NodeResolverConfig>) -> Self {
        Self { tenant_package, grt_package, type_names, nodes: type_names.todo!("translate CallExpression at Kotlin line 104") }
    }
}

// Kotlin line 107
pub struct NodeModelImpl {
    pub config: NodeResolverConfig,
    pub grt_package: String,
    pub type_name: String,
    pub selective: bool,
    pub selective_literal: String,
    pub batching: bool,
    pub batching_literal: String,
    pub ctx_interface: String,
}

impl NodeModelImpl {
    pub fn new(config: NodeResolverConfig, grt_package: String) -> Self {
        Self { config, grt_package, type_name: config.type_name, selective: config.is_selective, selective_literal: self.selective.to_string(), batching: config.is_batching, batching_literal: self.batching.to_string(), ctx_interface: if self.selective {
        "viaduct.api.context.SelectiveNodeExecutionContext".to_owned();
    } else {
        "viaduct.api.context.NodeExecutionContext".to_owned();
    } }
    }
}

// Kotlin line 120
pub fn nodes_st() -> Inferred { st_template(todo!("translate StringTemplateExpression at Kotlin line 121").trim_indent()) }

// Kotlin line 139
pub fn node_st() -> Inferred { st_template("node(mdl)".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 141").trim_indent()) }

// Kotlin line 182
pub fn st_group() -> Inferred { nodes_st + node_st }
