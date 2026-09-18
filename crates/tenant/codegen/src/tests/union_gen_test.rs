// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/UnionGenTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::st_utils::STContents;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 8
pub struct UnionGenTest {

}

impl UnionGenTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn gen_union(&self, sdl: String, typename: String) -> STContents {
        let schema = mk_schema(sdl);
        let builder = mk_kotlin_grt_files_builder(schema);
        let def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 15");
        return builder.union_kotlin_gen(def);
    }

    pub fn generates_reflection(&self) {
        let result = gen_union(todo!("translate StringTemplateExpression at Kotlin line 22").trim_indent(), "Union".to_owned()).to_string();
        assert!(result.contains("object Reflection : viaduct.api.reflect.Type<pkg.Union>".to_owned()));
        assert!(result.contains("object Fields".to_owned()));
    }
}
