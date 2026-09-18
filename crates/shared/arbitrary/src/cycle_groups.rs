// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/CycleGroups.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 11
pub struct CycleGroups {
    pub map: HashMap<String, HashSet<String>>,
}

impl CycleGroups {
    pub fn new(map: HashMap<String, HashSet<String>>) -> Self {
        Self { map }
    }

    pub fn is_empty(&self) -> bool { self.map.is_empty() }

    pub fn get(&self, name: String) -> HashSet<String> { self.map[name].unwrap_or_else(|| HashSet::new()) }

    pub fn to_string(&self) -> String { self.map.to_string() }
}

pub struct CycleGroups_Companion {
    pub empty: CycleGroups,
}

impl CycleGroups_Companion {
    pub fn new() -> Self {
        Self { empty: CycleGroups::new(HashMap::new()) }
    }

    pub fn mandatory_input_cycles(&self, schema: EngineSchema) -> CycleGroups { todo!("translate CallExpression at Kotlin line 47") }

    pub fn all_input_cycles(&self, schema: EngineSchema) -> CycleGroups { todo!("translate CallExpression at Kotlin line 74") }

    fn build_scc<T>(&self, schema: EngineSchema, target_class: KClass<T>, extract_neighbors: Box<dyn Fn(T) -> HashSet<String>>) -> CycleGroups {
        let types = schema.schema.all_types_as_list.filter_is_instance(target_class.java);
        if types.is_empty() { return self.empty };
        let adj = HashMap::new();
        let self_loops = HashSet::new();
        todo!("translate ForExpression at Kotlin line 97");
        let mut index = 0;
        let indices = HashMap::new();
        let lowlinks = HashMap::new();
        let on_stack = HashSet::new();
        let stack = ArrayDeque::new();
        let sccs = vec![];
        todo!("translate NamedFunction at Kotlin line 113");
        todo!("translate ForExpression at Kotlin line 140");
        let result = HashMap::new();
        todo!("translate ForExpression at Kotlin line 148");
        if result.is_empty() { return self.empty };
        return CycleGroups::new(result);
    }
}
