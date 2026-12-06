use std::sync::Arc;

use vd_shared_errors::throwable::{IllegalStateException, Throwable};

use crate::code_injector::{Class, CodeInjector, Provider};

struct GoodFixture {
    f: i32,
}
impl Default for GoodFixture {
    fn default() -> Self {
        Self { f: 1 }
    }
}
struct FixtureWithoutDefault;

#[test]
fn creates_types_with_a_default_constructor() {
    let class = Class::with_default::<GoodFixture>();
    let provider = <dyn CodeInjector>::naive().provider_of::<GoodFixture>(&class).unwrap();
    let first = provider().unwrap();
    assert_eq!(1, first.f);
    assert!(!Arc::ptr_eq(&first, &provider().unwrap()), "each call creates a new instance");
}

#[test]
fn fails_without_a_default_constructor() {
    let class = Class::of::<FixtureWithoutDefault>();
    let error = <dyn CodeInjector>::naive().get_provider(&class).err().unwrap();
    assert!(error.to_string().contains("FixtureWithoutDefault has no default constructor"), "{error}");
}

/// Upstream: "When constructorCache is broken then fail".
#[test]
fn fails_if_the_injector_returns_another_type() {
    struct Broken;
    impl CodeInjector for Broken {
        fn get_provider(&self, _: &Class) -> Result<Provider, Throwable> {
            Ok(Arc::new(|| Ok(Arc::new(GoodFixture::default()))))
        }
    }
    let injector: &dyn CodeInjector = &Broken;
    let class = Class::of::<FixtureWithoutDefault>();
    let provider = injector.provider_of::<FixtureWithoutDefault>(&class).unwrap();
    assert!(provider().err().unwrap().is::<IllegalStateException>());
}

#[test]
fn classes_compare_by_type() {
    assert_eq!(Class::of::<GoodFixture>(), Class::with_default::<GoodFixture>());
    assert_ne!(Class::of::<GoodFixture>(), Class::of::<FixtureWithoutDefault>());
}
