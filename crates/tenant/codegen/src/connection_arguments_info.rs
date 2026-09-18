// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/util/ConnectionArgumentsInfo.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::schema_analysis::ConnectionArgumentsDirection;
use vd_shared_codegen::schema_analysis::SchemaAnalysis;
use vd_shared_codegen::names::KmName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;

// Kotlin line 9
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionArgumentsInfo {
    pub interface_to_add: Option<KmName>,
    pub override_field_names: HashSet<String>,
}

impl ConnectionArgumentsInfo {
    pub fn new(interface_to_add: Option<KmName>, override_field_names: HashSet<String>) -> Self {
        Self { interface_to_add, override_field_names }
    }
}

pub struct ConnectionArgumentsInfo_Companion {
    forward_fields: Inferred,
    backward_fields: Inferred,
    pub none: Inferred,
    pub forward: Inferred,
    pub backward: Inferred,
    pub multidirectional: Inferred,
}

impl ConnectionArgumentsInfo_Companion {
    pub fn new() -> Self {
        Self { forward_fields: SchemaAnalysis::forward_connection_arg_names, backward_fields: SchemaAnalysis::backward_connection_arg_names, none: ConnectionArgumentsInfo::new(None, HashSet::new()), forward: ConnectionArgumentsInfo::new(cfg.forward_connection_arguments.as_km_name, self.forward_fields), backward: ConnectionArgumentsInfo::new(cfg.backward_connection_arguments.as_km_name, self.backward_fields), multidirectional: ConnectionArgumentsInfo::new(cfg.multidirectional_connection_arguments.as_km_name, self.forward_fields + self.backward_fields) }
    }

    pub fn from(&self, field: Option<Field>) -> ConnectionArgumentsInfo {
        if field == None { return self.none };
        return todo!("translate WhenExpression at Kotlin line 41");
    }
}
