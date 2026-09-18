// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/GraphQLNames.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;

// Kotlin line 10
pub struct GraphQLNames {
    pub names: HashMap<TypeType, HashSet<String>>,
    pub interfaces: HashSet<String>,
    pub objects: HashSet<String>,
    pub inputs: HashSet<String>,
    pub unions: HashSet<String>,
    pub scalars: HashSet<String>,
    pub enums: HashSet<String>,
    pub directives: HashSet<String>,
    pub all_names: HashSet<String>,
}

impl GraphQLNames {
    pub fn new(names: HashMap<TypeType, HashSet<String>>) -> Self {
        Self { names, interfaces: todo!("derive property at Kotlin line 21"), objects: todo!("derive property at Kotlin line 24"), inputs: todo!("derive property at Kotlin line 27"), unions: todo!("derive property at Kotlin line 30"), scalars: todo!("derive property at Kotlin line 33"), enums: todo!("derive property at Kotlin line 36"), directives: todo!("derive property at Kotlin line 39"), all_names: todo!("derive property at Kotlin line 42") }
    }

    pub fn plus(&self, other: GraphQLNames) -> GraphQLNames { GraphQLNames::new(TypeType::values()::todo!("translate CallExpression at Kotlin line 18")) }

    pub fn filter(&self, fn_: Box<dyn Fn(String) -> bool>) -> GraphQLNames { GraphQLNames::new(self.names.todo!("translate CallExpression at Kotlin line 47")) }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool { todo!("translate SafeQualifiedExpression at Kotlin line 52").unwrap_or_else(|| false) }

    pub fn hash_code(&self) -> i32 { self.names.hash_code() }

    pub fn to_string(&self) -> String { self.names.to_string() }
}

pub struct GraphQLNames_Companion {
    pub empty: GraphQLNames,
}

impl GraphQLNames_Companion {
    pub fn new() -> Self {
        Self { empty: GraphQLNames::new(HashMap::new()) }
    }

    fn prefix(&self, name_type: TypeType) -> Vec<String> { self.todo!("translate CallExpression at Kotlin line 62") }

    pub fn from_raw_names(&self, names: Vec<String>, cfg: Config) -> GraphQLNames {
        todo!("translate NamedFunction at Kotlin line 79");
        let type_types = TypeType::values()::todo!("translate CallExpression at Kotlin line 97");
        let type_type_counts = type_types.todo!("translate CallExpression at Kotlin line 106").todo!("translate CallExpression at Kotlin line 108");
        return loop_(HashMap::new(), names, type_type_counts.to_list());
    }
}

// Kotlin line 125
pub fn graph_ql_names(receiver: Companion, cfg: Config) -> Arb<GraphQLNames> { Arb::set(Arb::graph_ql_name(cfg[TypeNameLength]), cfg[SchemaSize])::todo!("translate CallExpression at Kotlin line 134")::with_edgecases(GraphQLNames::empty)::todo!("translate CallExpression at Kotlin line 138")::todo!("translate CallExpression at Kotlin line 144")::todo!("translate CallExpression at Kotlin line 150")::todo!("translate CallExpression at Kotlin line 161") }

// Kotlin line 170
pub fn graph_ql_names(receiver: Companion, cfg: Arb<Config>) -> Arb<GraphQLNames> { cfg.flat_map(todo!("translate CallableReferenceExpression at Kotlin line 170")) }
