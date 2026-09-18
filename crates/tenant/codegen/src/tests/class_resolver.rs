// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ClassResolver.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::reflection_loader::MissingReflection;
use vd_tenant_api::type_::Type;
use vd_shared_codegen::names::JavaName;
use vd_tenant_runtime::reflection_loader_impl::ReflectionLoaderImpl;

// Kotlin line 10
pub trait ClassResolver {
    fn value_class_for(&self, name: String) -> Class<KotlinAny>;
    fn builder_class_for(&self, name: String) -> Class<KotlinAny>;
    fn v2_builder_class_for(&self, name: String) -> Class<KotlinAny>;
    fn main_class_for(&self, name: String) -> Class<KotlinAny>;
    fn arguments_class_for(&self, type_: String, field: String) -> Class<KotlinAny>;
    fn reflection_for(&self, type_: String) -> Type<KotlinAny>;
}

pub struct ClassResolver_Companion {

}

impl ClassResolver_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_system_class_loader(&self, pkg: JavaName) -> ClassResolver { from_class_loader(pkg, ClassLoader::get_system_class_loader()) }

    pub fn from_class_loader(&self, pkg: JavaName, loader: ClassLoader) -> ClassResolver { todo!("translate ObjectLiteralExpression at Kotlin line 104") }

    pub fn from_maps(&self, value_classes: HashMap<String, KClass<KotlinAny>>, argument_classes: HashMap<(String, String), KClass<KotlinAny>>, data_classes: HashMap<String, KClass<KotlinAny>>, builder_classes: HashMap<String, KClass<KotlinAny>>, reflections: HashMap<String, Type<KotlinAny>>) -> ClassResolver { todo!("translate ObjectLiteralExpression at Kotlin line 131") }
}
