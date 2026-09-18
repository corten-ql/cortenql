// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/EnumGenTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::st_utils::STContents;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 9
pub struct EnumGenTest {

}

impl EnumGenTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn gen_enum(&self, sdl: String, typename: String) -> STContents {
        let schema = mk_schema(sdl);
        let builder = mk_kotlin_grt_files_builder(schema);
        return builder.enum_kotlin_gen(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 16"));
    }

    pub fn generates_reflection(&self) {
        let result = gen_enum(todo!("translate StringTemplateExpression at Kotlin line 22").trim_indent(), "Enum".to_owned()).to_string();
        assert!(result.contains("object Reflection : viaduct.api.reflect.Type<pkg.Enum>".to_owned()));
        assert_false(result.contains("object Fields".to_owned()));
    }

    pub fn escapes_values_that_are_kotlin_keywords(&self) {
        let result = gen_enum(todo!("translate StringTemplateExpression at Kotlin line 35").trim_indent(), "Enum".to_owned()).to_string();
        assert!(result.contains("`if`,".to_owned()));
        assert!(result.contains("`class`,".to_owned()));
        assert!(result.contains("new,".to_owned()));
        assert_false(result.contains("`new`".to_owned()));
    }
}
