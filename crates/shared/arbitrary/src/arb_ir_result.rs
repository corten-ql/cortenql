// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/ArbIRResult.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::config::ConfigKey;
use crate::random_source_ext::sample_weight;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_mapping::ir::IR;

// Kotlin line 29
pub fn ir(receiver: Companion, schema: EngineSchema, type_: GraphQLOutputType, selections: Option<SelectionSet>, fragments: HashMap<String, FragmentDefinition>, cfg: Config) -> Arb<Value> { todo!("translate CallExpression at Kotlin line 48") }

// Kotlin line 52
pub struct IRResultGen {
    schema: EngineSchema,
    cfg: Config,
    rs: RandomSource,
    enum_gen: Inferred,
    scalar_gen: Inferred,
}

impl IRResultGen {
    pub fn new(schema: EngineSchema, cfg: Config, rs: RandomSource) -> Self {
        Self { schema, cfg, rs, enum_gen: EnumValueGen::new(rs), scalar_gen: ScalarValueGen::new(schema, cfg, rs, 0.0) }
    }

    pub fn gen_value(&self, type_: GraphQLOutputType, selections: Option<SelectionSet>, fragments: HashMap<String, FragmentDefinition>) -> Value { gen_(TypeCtx::new(type_), selections, fragments, true) }

    fn enull_or(&self, nullable: bool, fn_: Box<dyn Fn() -> Value>) -> Inferred { if nullable && self.rs.sample_weight(self.cfg[ExplicitNullValueWeight]) {
        IR::value::null;
    } else {
        fn_();
    } }

    fn gen_(&self, tc: TypeCtx, selections: Option<SelectionSet>, fragments: HashMap<String, FragmentDefinition>, nullable: bool) -> Value { todo!("translate WhenExpression at Kotlin line 87") }

    fn gen_object(&self, tc: TypeCtx, selections: SelectionSet, fragments: HashMap<String, FragmentDefinition>) -> Object {
        let concrete_type = concretize_type(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 144"), selections, fragments);
        return selections.selections.todo!("translate CallExpression at Kotlin line 146");
    }

    fn concretize_type(&self, type_: GraphQLCompositeType, selections: SelectionSet, fragments: HashMap<String, FragmentDefinition>) -> GraphQLObjectType {
        if todo!("translate IsExpression at Kotlin line 211") { return type_ };
        let mut candidate_types = vec![];
        if self.rs.sample_weight(self.cfg[SelectedTypeBias]) {
            let concrete_candidates = selected_object_types(selections, fragments);
            if concrete_candidates.is_not_empty() {
                candidate_types = concrete_candidates.to_list();
            };
        };
        if candidate_types.is_empty() {
            candidate_types = self.schema.rels.possible_object_types(type_).to_list();
        };
        return Arb::of(candidate_types)::next(self.rs);
    }

    fn selected_object_types(&self, selections: SelectionSet, fragments: HashMap<String, FragmentDefinition>) -> HashSet<GraphQLObjectType> {
        todo!("translate NamedFunction at Kotlin line 234");
        return loop_(HashSet::new(), selections.selections);
    }
}
