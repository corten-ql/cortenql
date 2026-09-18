// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/ReflectedTypeGenTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::st_utils::STContents;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 8
pub struct ReflectedTypeGenTest {

}

impl ReflectedTypeGenTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn gen_type(&self, sdl: String, typename: String) -> STContents {
        let schema = mk_schema(sdl);
        let builder = mk_kotlin_grt_files_builder(schema);
        return builder.reflected_type_gen(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 15"));
    }

    pub fn simple(&self) {
        let result = gen_type("type Query { x: Int }".to_owned(), "Query".to_owned()).to_string();
        assert!(result.contains("object Reflection : viaduct.api.reflect.Type<pkg.Query>".to_owned()));
    }
}
