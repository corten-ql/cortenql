// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/context/ResolverExecutionContextExtensions.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use crate::type_::Type;
use crate::node_object::NodeObject;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 11
pub struct GeneratedTypesCache {
    cache: Inferred,
}

impl GeneratedTypesCache {
    pub fn new() -> Self {
        Self { cache: ConcurrentHashMap::new() }
    }

    pub fn get<T>(&self, clazz: Class<T>) -> Type<T> {
        let cached = self.cache[clazz];
        if cached != None { return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 19") };
        let reflection_class = todo!("translate CallExpression at Kotlin line 21");
        let instance_field = reflection_class.get_field("INSTANCE".to_owned());
        let instance = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 28").unwrap_or_else(|| error(todo!("translate StringTemplateExpression at Kotlin line 29")));
        self.cache[clazz] = instance;
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 32");
    }
}

// Kotlin line 36
pub fn published_generated_type<T>(clazz: Class<T>) -> Type<T> { GeneratedTypesCache::get(clazz) }

// Kotlin line 42
pub fn ref_<T>(receiver: ResolverExecutionContext<KotlinAny>, local_node_id: String) -> T {
    let type_ = published_generated_type(todo!("translate ClassLiteralExpression at Kotlin line 49").java);
    let gid = global_id_for(type_, local_node_id);
    return ref_(gid);
}

// Kotlin line 54
pub fn global_id_for<T>(receiver: ExecutionContext, local_id: String) -> GlobalID<T> {
    return global_id_for(published_generated_type(todo!("translate ClassLiteralExpression at Kotlin line 61").java), local_id);
}
