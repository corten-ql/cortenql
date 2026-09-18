// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/graphql/schema/ScopeAndTenantLocalSchemaFilter.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::filtered_schema::SchemaFilter;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 7
pub struct ScopeAndTenantLocalSchemaFilter {
    applied_scopes: HashSet<String>,
    filter_by_scopes: bool,
    filter_bypass_policy_check_directive: bool,
}

impl ScopeAndTenantLocalSchemaFilter {
    pub fn new(applied_scopes: HashSet<String>, filter_by_scopes: bool, filter_bypass_policy_check_directive: bool) -> Self {
        Self { applied_scopes, filter_by_scopes, filter_bypass_policy_check_directive }
    }

    pub fn include_type_def(&self, type_def: TypeDef) -> bool {
        return !self.filter_by_scopes || self.applied_scopes.todo!("translate CallExpression at Kotlin line 54");
    }

    pub fn include_field(&self, field: Field) -> bool {
        return !field.is_tenant_local_equivalent_field() && (!self.filter_by_scopes || self.applied_scopes.todo!("translate CallExpression at Kotlin line 59"));
    }

    pub fn include_enum_value(&self, enum_value: EnumValue) -> bool {
        return !self.filter_by_scopes || self.applied_scopes.todo!("translate CallExpression at Kotlin line 63");
    }

    pub fn include_directive(&self, directive: Directive) -> bool { !self.filter_bypass_policy_check_directive || directive.name != BYPASS_POLICY_CHECK_DIRECTIVE_NAME }

    pub fn include_super(&self, record: OutputRecord, super_interface: Interface) -> bool {
        if !self.filter_by_scopes {
            return true;
        };
        let ext = record.extensions.todo!("translate CallExpression at Kotlin line 75");
        let extension_scopes = todo!("translate SafeQualifiedExpression at Kotlin line 76").unwrap_or_else(|| return false);
        if todo!("translate BinaryExpression at Kotlin line 77") { return true };
        return self.applied_scopes.todo!("translate CallExpression at Kotlin line 78");
    }

    fn is_tenant_local_equivalent_field(&self) -> bool { has_applied_directive(TENANT_LOCAL_DIRECTIVE_NAME) || has_applied_directive(PARENT_DIRECTIVE_NAME) || type_.base_type_def.name == BACKING_DATA_SCALAR_NAME }
}

pub struct ScopeAndTenantLocalSchemaFilter_Companion {
    backing_data_scalar_name: String,
    bypass_policy_check_directive_name: String,
    parent_directive_name: Inferred,
    tenant_local_directive_name: Inferred,
}

impl ScopeAndTenantLocalSchemaFilter_Companion {
    pub fn new() -> Self {
        Self { backing_data_scalar_name: "BackingData".to_owned(), bypass_policy_check_directive_name: "bypassPolicyCheck".to_owned(), parent_directive_name: DefaultSchemaFactory::default_directive::parent::directive_name, tenant_local_directive_name: DefaultSchemaFactory::default_directive::tenant_local::directive_name }
    }

    pub fn base_schema(&self) -> ScopeAndTenantLocalSchemaFilter { base_schema(false) }

    pub fn base_schema(&self, filter_bypass_policy_check_directive: bool) -> ScopeAndTenantLocalSchemaFilter { ScopeAndTenantLocalSchemaFilter::new(HashSet::new(), false, filter_bypass_policy_check_directive) }
}
