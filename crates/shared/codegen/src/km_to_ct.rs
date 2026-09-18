// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/ct/KmToCt.kt
use std::collections::{HashMap, HashSet};
use crate::common_utils::DEFAULT_IMPLS;
use crate::common_utils::INVISIBLE;
use crate::names::JavaBinaryName;
use crate::names::JavaName;
use crate::names::KmName;
use crate::common_utils::VISIBLE;
use vd_shared_utils::timer::Timer;

// Kotlin line 27
pub fn build_ct_classes(pool: ClassPool, km_class_trees: Vec<KmClassTree>, extern_wrappers: Vec<ExternalClassWrapper>, imported_classes: Vec<JavaName>, class_file_major_version: Option<i32>, timer: Timer) -> Vec<CtClass> {
    timer.todo!("translate CallExpression at Kotlin line 43");
    todo!("translate ForExpression at Kotlin line 53");
    let ct_ctx = CtGenContext::new(pool);
    let results = HashMap::new();
    timer.todo!("translate CallExpression at Kotlin line 61");
    timer.todo!("translate CallExpression at Kotlin line 70");
    timer.todo!("translate CallExpression at Kotlin line 79");
    timer.todo!("translate CallExpression at Kotlin line 89");
    return km_class_trees.flatten().todo!("translate CallExpression at Kotlin line 95").todo!("translate CallExpression at Kotlin line 104");
}

// Kotlin line 111
fn prime_external_class(pool: ClassPool, wrapper: ExternalClassWrapper) {
    let cls = if wrapper.is_interface {
        pool.make_interface(wrapper.name.to_string());
    } else {
        pool.make_class(wrapper.name.to_string());
    };
    todo!("translate NamedFunction at Kotlin line 121");
    build_nested(wrapper.nested, cls);
}

// Kotlin line 138
fn prime_class_tree(pool: ClassPool, tree: KmClassTree) {
    todo!("translate NamedFunction at Kotlin line 142");
    build(vec![tree], None);
}

// Kotlin line 158
fn make_class(pool: ClassPool, km_class: KmClass, ct_outer: Option<CtClass>) -> CtClass {
    if km_class.is_inner {
        let n = todo!("translate StringTemplateExpression at Kotlin line 164");
        todo!("map exception to Result at Kotlin line 165");
    };
    let result: CtClass = if km_class.kind == ClassKind::interface {
        if ct_outer != None {
            todo!("map exception to Result at Kotlin line 170");
        };
        pool.make_interface(km_class.km_name.as_ct_name.to_string());
    } else { if ct_outer != None {
        ct_outer.make_nested_class_fixed(km_class.simple_name, km_class.jvm_access_flags);
    } else {
        pool.make_class(km_class.km_name.as_ct_name.to_string());
    } };
    result.class_file.remove_attribute("SourceFile".to_owned());
    return result;
}

// Kotlin line 183
pub fn make_nested_class_fixed(receiver: CtClass, name: String, acc_flags: i32, superclass: Option<CtClass>) -> CtClass {
    let cf = class_file;
    let ica = inner_classes_attribute.unwrap_or_else(|| InnerClassesAttribute::new(cf.const_pool)::also(todo!("translate CallableReferenceExpression at Kotlin line 198")));
    let nested_class = class_pool.make_class(todo!("translate StringTemplateExpression at Kotlin line 200"), superclass);
    let cf2 = nested_class.class_file;
    let ica2 = InnerClassesAttribute::new(cf2.const_pool)::also(todo!("translate CallableReferenceExpression at Kotlin line 203"));
    cf2.access_flags = todo!("translate BinaryExpression at Kotlin line 205");
    let edge = NestEdge::new(nested_class, self, name, Ct::static_public_final);
    edge.write(ica);
    edge.write(ica2);
    return nested_class;
}

// Kotlin line 217
fn km_to_ct(receiver: CtGenContext, km_class_wrapper: KmClassWrapper, outer: Option<KmClassWrapper>) -> CtClass { todo!("translate CallExpression at Kotlin line 221") }

// Kotlin line 238
fn update_attributes(pool: ClassPool, results: HashMap<KmName, (KmClassWrapper, CtClass)>) {
    results.values.todo!("translate CallExpression at Kotlin line 242");
    rebuild_inner_classes_attribute(pool, results);
}
