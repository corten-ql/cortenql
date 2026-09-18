// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/ct/CtGenContext.kt
use std::collections::{HashMap, HashSet};
use crate::names::JavaBinaryName;

// Kotlin line 8
pub struct CtGenContext {
    pool: ClassPool,
    context: Inferred,
    pub full_context: String,
    compilables: Inferred,
}

impl CtGenContext {
    pub fn new(pool: ClassPool) -> Self {
        Self { pool, context: vec![], full_context: todo!("derive property at Kotlin line 31"), compilables: vec![] }
    }

    pub fn push_context(&self, label: String) -> Inferred { self.context.add(label) }

    pub fn pop_context(&self) -> Inferred { self.context.remove_last() }

    pub fn with_context<T>(&self, label: String, block: Box<dyn Fn() -> T>) -> T {
        push_context(label);
        let result = block();
        pop_context();
        return result;
    }

    pub fn add_compilable(&self, body: String, behavior: CtBehavior) -> CtGenContext {
        self.compilables.add(todo!("translate BinaryExpression at Kotlin line 44"));
        return self;
    }

    pub fn compile_compilables(&self) {
        self.compilables.todo!("translate CallExpression at Kotlin line 49");
    }

    pub fn handle_compiler_error<T>(&self, code_to_be_compiled: String, block_calling_compiler: Box<dyn Fn(String) -> T>) -> T {
        todo!("translate TryExpression at Kotlin line 64");
    }

    fn get_class(&self, name: String) -> CtClass { todo!("translate TryExpression at Kotlin line 72") }

    pub fn get_class(&self, ct_name: CtName) -> Inferred { get_class(ct_name.to_string()) }

    pub fn get_class(&self, jb_name: JavaBinaryName) -> Inferred { get_class(jb_name.to_string()) }

    pub fn get_class_or_null(&self, jb_name: JavaBinaryName) -> Option<CtClass> { self.pool.get_or_null(jb_name.to_string()) }
}
