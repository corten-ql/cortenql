// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/kotlingen/ArgsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::base_type_mapper::ViaductBaseTypeMapper;

// Kotlin line 9
pub struct ArgsTest {

}

impl ArgsTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn mk_file(&self) -> File { File::create_temp_file("pre".to_owned(), "post".to_owned()) }

    pub fn properties(&self) {
        let modern_module_generated_dir = mk_file();
        let metainf_generated_dir = mk_file();
        let resolver_generated_dir = mk_file();
        let args = Args::new("TENANT PACKAGE".to_owned(), "TENANT PACKAGE PREFIX".to_owned(), "TENANT NAME".to_owned(), "GRT PACKAGE".to_owned(), modern_module_generated_dir, metainf_generated_dir, resolver_generated_dir, ViaductBaseTypeMapper::new(ViaductSchema::empty));
        assert_eq!("TENANT PACKAGE".to_owned(), args.tenant_package);
        assert_eq!("TENANT PACKAGE PREFIX".to_owned(), args.tenant_package_prefix);
        assert_eq!("TENANT NAME".to_owned(), args.tenant_name);
        assert_eq!("GRT PACKAGE".to_owned(), args.grt_package);
        assert_eq!(modern_module_generated_dir, args.modern_module_generated_dir);
        assert_eq!(metainf_generated_dir, args.metainf_generated_dir);
        assert_eq!(resolver_generated_dir, args.resolver_generated_dir);
    }
}
