// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/internal/CompositeFieldImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::composite_field_impl::CompositeFieldImpl;
use vd_tenant_api::type_::Type;
use vd_tenant_api::grt::GRT;

// Kotlin line 9
pub struct CompositeFieldImplTest {
    foo: Inferred,
    bar: Inferred,
}

impl CompositeFieldImplTest {
    pub fn new() -> Self {
        Self { foo: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 12")), bar: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 16")) }
    }

    pub fn simple(&self) {
        let f = CompositeFieldImpl::new("field".to_owned(), self.foo, self.bar);
        assert_eq!("field".to_owned(), f.name);
        assert_eq!(self.foo, f.containing_type);
        assert_eq!(self.bar, f.type_);
    }
}

pub struct CompositeFieldImplTest_Foo {

}

impl CompositeFieldImplTest_Foo {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct CompositeFieldImplTest_Bar {

}

impl CompositeFieldImplTest_Bar {
    pub fn new() -> Self {
        Self {  }
    }
}
