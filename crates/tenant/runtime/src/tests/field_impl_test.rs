// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/internal/FieldImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_impl::FieldImpl;
use vd_tenant_api::type_::Type;
use vd_tenant_api::grt::GRT;

// Kotlin line 9
pub struct FieldImplTest {
    foo: Inferred,
}

impl FieldImplTest {
    pub fn new() -> Self {
        Self { foo: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 12")) }
    }

    pub fn simple(&self) {
        let f = FieldImpl::new("field".to_owned(), self.foo);
        assert_eq!("field".to_owned(), f.name);
        assert_eq!(self.foo, f.containing_type);
    }
}

pub struct FieldImplTest_Foo {

}

impl FieldImplTest_Foo {
    pub fn new() -> Self {
        Self {  }
    }
}
