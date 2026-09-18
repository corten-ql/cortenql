// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/km/ctdiff/JavaClassLoaderClassFinder.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct JavaClassLoaderClassFinder {
    loader: ClassLoader,
}

impl JavaClassLoaderClassFinder {
    pub fn new(loader: ClassLoader) -> Self {
        Self { loader }
    }

    pub fn find(&self, class_name: String) -> Class<KotlinAny> { self.loader.load_class(class_name) }

    pub fn get_class_annotations(&self, cls: Class<KotlinAny>) -> Vec<String> { cls.annotations.todo!("translate CallExpression at Kotlin line 20").todo!("translate CallExpression at Kotlin line 21") }

    pub fn get_field_annotations(&self, cls: Class<KotlinAny>, field_name: String) -> Vec<String> {
        let field = cls.get_declared_field(field_name);
        return field.annotations.todo!("translate CallExpression at Kotlin line 28");
    }

    pub fn get_method_signatures(&self, cls: Class<KotlinAny>) -> Vec<MethodInfo> { cls.declared_methods.todo!("translate CallExpression at Kotlin line 33").todo!("translate CallExpression at Kotlin line 34") }

    pub fn get_constructor_signatures(&self, cls: Class<KotlinAny>) -> Vec<ConstructorInfo> { cls.declared_constructors.todo!("translate CallExpression at Kotlin line 43") }

    fn method_sig(&self, method: Method) -> String {
        let params = method.parameter_types.todo!("translate CallExpression at Kotlin line 52");
        return todo!("translate StringTemplateExpression at Kotlin line 53");
    }

    fn ctor_sig(&self, ctor: Constructor<KotlinAny>) -> String {
        let params = ctor.parameter_types.todo!("translate CallExpression at Kotlin line 57");
        return format!("<init> ({})V", params);
    }

    fn type_to_descriptor(&self, type_: Class<KotlinAny>) -> String { todo!("translate WhenExpression at Kotlin line 66") }
}

pub struct JavaClassLoaderClassFinder_Companion {

}

impl JavaClassLoaderClassFinder_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_system_class_loader(&self) -> Inferred { JavaClassLoaderClassFinder::new(ClassLoader::get_system_class_loader()) }
}
