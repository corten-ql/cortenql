// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/km/ctdiff/JavassistClassFinder.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct JavassistClassFinder {
    class_pool: ClassPool,
    loader: ClassLoader,
}

impl JavassistClassFinder {
    pub fn new(class_pool: ClassPool, loader: ClassLoader) -> Self {
        Self { class_pool, loader }
    }

    pub fn find(&self, class_name: String) -> Class<KotlinAny> { self.loader.load_class(class_name) }

    pub fn get_class_annotations(&self, cls: Class<KotlinAny>) -> Vec<String> {
        let ct_class = self.class_pool.get(cls.name);
        return ct_class.class_file2.attributes.comparable_annotations();
    }

    pub fn get_field_annotations(&self, cls: Class<KotlinAny>, field_name: String) -> Vec<String> {
        let ct_class = self.class_pool.get_ct_class(cls.name);
        let ct_field = ct_class.declared_fields.todo!("translate CallExpression at Kotlin line 35");
        return ct_field.field_info2.attributes.comparable_annotations();
    }

    pub fn get_method_signatures(&self, cls: Class<KotlinAny>) -> Vec<MethodInfo> {
        let ct_class = self.class_pool.get(cls.name);
        return ct_class.declared_methods.todo!("translate CallExpression at Kotlin line 42").todo!("translate CallExpression at Kotlin line 43");
    }

    pub fn get_constructor_signatures(&self, cls: Class<KotlinAny>) -> Vec<ConstructorInfo> {
        let ct_class = self.class_pool.get(cls.name);
        return ct_class.declared_constructors.todo!("translate CallExpression at Kotlin line 54");
    }

    fn ctor_sig(&self, ctor: CtConstructor, ct_class: CtClass) -> String { todo!("translate WhenExpression at Kotlin line 67") }

    fn comparable_annotations(&self) -> Vec<String> { self.todo!("translate CallExpression at Kotlin line 74") }
}
