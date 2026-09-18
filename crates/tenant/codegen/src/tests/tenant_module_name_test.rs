// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/util/TenantModuleNameTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct TenantModuleNameTest {

}

impl TenantModuleNameTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn strips_the_default_viaduct_prefix_and_converts_dots_to_slashes(&self) {
        assert_eq!("data/example".to_owned(), tenant_module_name_from_package("com.airbnb.viaduct.data.example".to_owned(), "com.airbnb.viaduct".to_owned()));
    }

    pub fn preserves_hyphens_in_tenant_segments(&self) {
        assert_eq!("data/demo-todo".to_owned(), tenant_module_name_from_package("com.airbnb.viaduct.data.demo-todo".to_owned(), "com.airbnb.viaduct".to_owned()));
    }

    pub fn handles_multi_segment_hyphenated_tenants(&self) {
        assert_eq!("data/stays-listing".to_owned(), tenant_module_name_from_package("com.airbnb.viaduct.data.stays-listing".to_owned(), "com.airbnb.viaduct".to_owned()));
    }

    pub fn honors_a_package_override_whose_prefix_differs_from_the_default(&self) {
        assert_eq!("foo".to_owned(), tenant_module_name_from_package("com.airbnb.computron.foo".to_owned(), "com.airbnb.computron".to_owned()));
    }

    pub fn does_not_strip_a_prefix_the_package_does_not_start_with(&self) {
        assert_eq!("com/airbnb/other/tenant".to_owned(), tenant_module_name_from_package("com.airbnb.other.tenant".to_owned(), "com.airbnb.viaduct".to_owned()));
    }

    pub fn treats_a_blank_prefix_as_no_prefix(&self) {
        assert_eq!("com/airbnb/viaduct/data/example".to_owned(), tenant_module_name_from_package("com.airbnb.viaduct.data.example".to_owned(), "".to_owned()));
        assert_eq!("com/airbnb/viaduct/data/example".to_owned(), tenant_module_name_from_package("com.airbnb.viaduct.data.example".to_owned(), None));
    }

    pub fn root_package_retains_its_identity_when_it_equals_the_prefix(&self) {
        assert_eq!("com/airbnb/viaduct".to_owned(), tenant_module_name_from_package("com.airbnb.viaduct".to_owned(), "com.airbnb.viaduct".to_owned()));
    }

    pub fn blank_package_cannot_identify_a_tenant(&self) {
        todo!("translate CallExpression at Kotlin line 50");
    }
}
