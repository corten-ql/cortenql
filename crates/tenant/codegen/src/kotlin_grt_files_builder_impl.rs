// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/KotlinGRTFilesBuilderImpl.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;

// Kotlin line 7
pub struct KotlinGRTFilesBuilderImpl {
    pub args: KotlinCodeGenArgs,
}

impl KotlinGRTFilesBuilderImpl {
    pub fn new(args: KotlinCodeGenArgs) -> Self {
        Self { args }
    }

    pub fn add_enum(&self, def: Enum) {
        if !def.is_generated { return };
        let dst = File::new(self.args.dir_for_output, todo!("translate StringTemplateExpression at Kotlin line 12"));
        enum_kotlin_gen(def).write(dst);
    }

    pub fn add_input(&self, def: Input) {
        if !def.is_generated { return };
        let desc = InputTypeDescriptor::new(def.name, def.fields, def);
        let dst = File::new(self.args.dir_for_output, todo!("translate StringTemplateExpression at Kotlin line 19"));
        input_kotlin_gen(desc, cfg.input_grt.to_string()).write(dst);
    }

    pub fn add_interface(&self, def: Interface) {
        if !def.is_generated { return };
        let dst = File::new(self.args.dir_for_output, todo!("translate StringTemplateExpression at Kotlin line 25"));
        interface_kotlin_gen(def).write(dst);
    }

    pub fn add_object(&self, def: Object) {
        if !def.is_generated { return };
        let dst = File::new(self.args.dir_for_output, todo!("translate StringTemplateExpression at Kotlin line 31"));
        object_kotlin_gen(def).write(dst);
        todo!("translate ForExpression at Kotlin line 34");
    }

    pub fn add_union(&self, def: Union) {
        if !def.is_generated { return };
        let dst = File::new(self.args.dir_for_output, todo!("translate StringTemplateExpression at Kotlin line 49"));
        union_kotlin_gen(def).write(dst);
    }
}
