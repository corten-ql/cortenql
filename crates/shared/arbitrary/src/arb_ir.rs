// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/ArbIR.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::config::ConfigKey;
use crate::random_source_ext::sample_weight;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_graphql::ids::has_id_of_directive;
use vd_shared_mapping::ir::IR;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 56
pub fn object_ir(receiver: Companion, schema: EngineSchema, cfg: Config) -> Arb<Object> {
    let mandatory_edges_graph = CycleGroups::mandatory_input_cycles(schema);
    return todo!("translate CallExpression at Kotlin line 79");
}

// Kotlin line 84
pub fn output_object_ir(receiver: Companion, schema: EngineSchema, cfg: Config) -> Arb<Object> { object_ir(schema, cfg + (todo!("translate BinaryExpression at Kotlin line 96")) + (todo!("translate BinaryExpression at Kotlin line 96"))) }

// Kotlin line 98
pub fn input_object_ir(receiver: Companion, schema: EngineSchema, cfg: Config) -> Arb<Object> { object_ir(schema, cfg + (todo!("translate BinaryExpression at Kotlin line 110")) + (todo!("translate BinaryExpression at Kotlin line 110"))) }

// Kotlin line 112
pub fn ir(receiver: Companion, schema: EngineSchema, type_: GraphQLType, cfg: Config) -> Arb<Value> {
    let mandatory_edges_graph = CycleGroups::mandatory_input_cycles(schema);
    return todo!("translate CallExpression at Kotlin line 127");
}

// Kotlin line 132
pub fn ir(receiver: Companion, schema: EngineSchema, document: Document, cfg: Config) -> Arb<Value> {
    let fragments = HashMap::new();
    let operation_roots = HashMap::new();
    document.definitions.todo!("translate CallExpression at Kotlin line 141");
    return Arb::of(operation_roots.entries)::todo!("translate CallExpression at Kotlin line 165");
}

// Kotlin line 170
#[derive(Debug, Clone, PartialEq)]
pub struct TypeCtx {
    pub type_: GraphQLType,
    pub field: Option<GraphQLDirectiveContainer>,
    pub field_parent: Option<GraphQLType>,
    pub applied_directives: Vec<GraphQLAppliedDirective>,
    pub coord: Option<Coordinate>,
}

impl TypeCtx {
    pub fn new(type_: GraphQLType, field: Option<GraphQLDirectiveContainer>, field_parent: Option<GraphQLType>) -> Self {
        Self { type_, field, field_parent, applied_directives: todo!("derive property at Kotlin line 175"), coord: todo!("derive property at Kotlin line 178") }
    }

    pub fn traverse(&self, field: GraphQLFieldDefinition) -> TypeCtx {
        assert!(todo!("translate IsExpression at Kotlin line 186"));
        return TypeCtx::new(field.type_, field, self.type_);
    }

    pub fn traverse(&self, field: GraphQLInputObjectField) -> TypeCtx {
        assert!(todo!("translate IsExpression at Kotlin line 191"));
        return TypeCtx::new(field.type_, field, self.type_);
    }

    pub fn traverse(&self, type_: GraphQLType) -> TypeCtx { copy(type_) }
}

// Kotlin line 199
pub struct IRGen {
    schema: EngineSchema,
    all_edges_graph: CycleGroups,
    mandatory_edges_graph: CycleGroups,
    uncoerced_value_weight: f64,
    cfg: Config,
    rs: RandomSource,
    enum_gen: Inferred,
    scalar_gen: Inferred,
    graph_ql_objectish_type_arb: Arb<GraphQLType>,
}

impl IRGen {
    pub fn new(schema: EngineSchema, all_edges_graph: CycleGroups, mandatory_edges_graph: CycleGroups, uncoerced_value_weight: f64, cfg: Config, rs: RandomSource) -> Self {
        Self { schema, all_edges_graph, mandatory_edges_graph, uncoerced_value_weight, cfg, rs, enum_gen: EnumValueGen::new(rs), scalar_gen: ScalarValueGen::new(schema, cfg, rs, uncoerced_value_weight), graph_ql_objectish_type_arb: todo!("derive property at Kotlin line 234") }
    }

    pub fn gen_object_value(&self) -> Object {
        let obj_type = self.graph_ql_objectish_type_arb.next(self.rs);
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 271");
    }

    pub fn gen_value(&self, type_: GraphQLType) -> Value { gen_value(Ctx::new(TypeCtx::new(type_), 0, self.cfg[MaxValueDepth])) }

    fn gen_value(&self, ctx: Ctx) -> Value { todo!("translate CallExpression at Kotlin line 277") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct IRGen_Ctx {
    pub tc: TypeCtx,
    pub depth: i32,
    pub max_depth: i32,
    pub non_nullable: bool,
    pub nullable: bool,
    pub over_budget: bool,
}

impl IRGen_Ctx {
    pub fn new(tc: TypeCtx, depth: i32, max_depth: i32, non_nullable: bool) -> Self {
        Self { tc, depth, max_depth, non_nullable, nullable: todo!("derive property at Kotlin line 230"), over_budget: todo!("derive property at Kotlin line 231") }
    }

    pub fn traverse(&self, field: GraphQLInputObjectField) -> Ctx { push(self.tc.traverse(field)) }

    pub fn traverse(&self, field: GraphQLFieldDefinition) -> Ctx { push(self.tc.traverse(field)) }

    fn push(&self, type_: TypeCtx) -> Ctx { copy(type_, self.depth + 1, todo!("translate IsExpression at Kotlin line 228")) }
}

pub struct IRGen_Companion {

}

impl IRGen_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, schema: EngineSchema, uncoerced_value_weight: f64, cfg: Config, rs: RandomSource) -> IRGen {
        let mandatory_edges_graph = CycleGroups::mandatory_input_cycles(schema);
        return IRGen::new(schema, mandatory_edges_graph, mandatory_edges_graph, uncoerced_value_weight, cfg, rs);
    }
}

// Kotlin line 411
pub fn plus(receiver: Object, entry: (String, Value)) -> Object { copy(fields + entry) }

// Kotlin line 413
pub struct EnumValueGen {
    rs: RandomSource,
}

impl EnumValueGen {
    pub fn new(rs: RandomSource) -> Self {
        Self { rs }
    }

    pub fn gen_(&self, type_: GraphQLEnumType) -> String { Arb::of(type_.values)::next(self.rs)::todo!("translate CallExpression at Kotlin line 414") }
}

// Kotlin line 417
pub struct ScalarValueGen {
    schema: EngineSchema,
    cfg: Config,
    rs: RandomSource,
    uncoerced_value_weight: f64,
    id_value_gen: Inferred,
}

impl ScalarValueGen {
    pub fn new(schema: EngineSchema, cfg: Config, rs: RandomSource, uncoerced_value_weight: f64) -> Self {
        Self { schema, cfg, rs, uncoerced_value_weight, id_value_gen: todo!("derive property at Kotlin line 423") }
    }

    pub fn gen_(&self, type_ctx: TypeCtx) -> Value {
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 428");
        let arb_override = self.cfg[ScalarValueOverrides][type_.name];
        if arb_override != None {
            return arb_override.next(self.rs);
        };
        return todo!("translate WhenExpression at Kotlin line 434");
    }
}

// Kotlin line 468
pub trait IDValueGen {
    fn gen_(&self, type_ctx: TypeCtx) -> String;
}

pub trait IDValueGen_Factory {
    fn invoke(&self, params: Params) -> IDValueGen;
}

#[derive(Debug, Clone, PartialEq)]
pub struct IDValueGen_Factory_Params {
    pub schema: EngineSchema,
    pub cfg: Config,
    pub rs: RandomSource,
}

impl IDValueGen_Factory_Params {
    pub fn new(schema: EngineSchema, cfg: Config, rs: RandomSource) -> Self {
        Self { schema, cfg, rs }
    }
}

pub struct IDValueGen_Factory_ArbString {

}

impl IDValueGen_Factory_ArbString {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, params: Params) -> IDValueGen { todo!("translate CallExpression at Kotlin line 484") }
}

pub struct IDValueGen_Factory_GlobalID {
    codec: GlobalIDCodec,
}

impl IDValueGen_Factory_GlobalID {
    pub fn new(codec: GlobalIDCodec) -> Self {
        Self { codec }
    }

    pub fn invoke(&self, params: Params) -> IDValueGen {
        let arb_string = ArbString::new(params);
        todo!("translate NamedFunction at Kotlin line 511");
        return todo!("translate CallExpression at Kotlin line 519");
    }
}

pub struct IDValueGen_Factory_Companion {
    pub default: Factory,
}

impl IDValueGen_Factory_Companion {
    pub fn new() -> Self {
        Self { default: GlobalID::new(GlobalIDCodecDefault) }
    }
}
