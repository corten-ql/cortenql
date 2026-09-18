// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/ResolverValueGen.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::engine_value_conv::EngineValueConv;
use crate::config::Config;
use crate::random_source_ext::sample_weight;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::node_reference::NodeReference;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::root_field_reference::RootFieldReference;
use vd_engine_api::coordinate::gj;
use vd_service_api::global_id_codec::GlobalIDCodec;

// Kotlin line 38
pub fn field_resolver_value(receiver: Companion, schema: EngineSchema, coord: Coordinate, selections: Option<EngineSelectionSet>, ctx: EngineCtx, selective: bool, cfg: Config) -> Arb<Option<KotlinAny>> { todo!("translate CallExpression at Kotlin line 59") }

// Kotlin line 70
pub trait FieldResolverValueGen {
    fn gen_(&self, coord: Coordinate, selective: bool, selections: Option<EngineSelectionSet>, ctx: EngineCtx) -> Option<KotlinAny>;
}

pub struct FieldResolverValueGen_Companion {

}

impl FieldResolverValueGen_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, env: ViaductGenEnv) -> FieldResolverValueGen { ResolverValueGen::new(env) }
}

// Kotlin line 83
pub fn node_resolver_value(receiver: Companion, schema: EngineSchema, type_: String, selections: EngineSelectionSet, ctx: EngineCtx, selective: bool, cfg: Config) -> Arb<Option<KotlinAny>> { todo!("translate CallExpression at Kotlin line 103") }

// Kotlin line 114
pub trait NodeResolverValueGen {
    fn gen_(&self, type_: String, selective: bool, selections: EngineSelectionSet, ctx: EngineCtx) -> EngineObjectData;
}

pub struct NodeResolverValueGen_Companion {

}

impl NodeResolverValueGen_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, env: ViaductGenEnv) -> NodeResolverValueGen { ResolverValueGen::new(env) }
}

// Kotlin line 127
pub struct ResolverValueGen {
    schema: EngineSchema,
    resolver_config: ResolverConfig,
    cfg: Config,
    coordinate_index: CoordinateIndex,
    rs: RandomSource,
    enum_gen: Inferred,
    scalar_gen: Inferred,
}

impl ResolverValueGen {
    pub fn new(schema: EngineSchema, resolver_config: ResolverConfig, cfg: Config, coordinate_index: CoordinateIndex, rs: RandomSource) -> Self {
        Self { schema, resolver_config, cfg, coordinate_index, rs, enum_gen: EnumValueGen::new(rs), scalar_gen: ScalarValueGen::new(schema, cfg, rs) }
    }

    pub fn gen_(&self, coord: Coordinate, selective: bool, selections: Option<EngineSelectionSet>, ctx: EngineCtx) -> Option<KotlinAny> {
        let field = self.schema.schema.get_field_definition(coord.gj);
        let parent = self.schema.schema.get_type(coord.first);
        let type_ctx = TypeCtx::new(field.type_, field, parent);
        return gen_value(root_ctx(type_ctx, coord), selective, selections, ctx);
    }

    pub fn gen_(&self, type_: String, selective: bool, selections: EngineSelectionSet, ctx: EngineCtx) -> EngineObjectData {
        let def = self.schema.schema.get_object_type(type_);
        let value = gen_value(root_ctx(TypeCtx::new(def), todo!("translate BinaryExpression at Kotlin line 168"), NonNullable, true), selective, selections, ctx);
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 176");
    }

    fn root_ctx(&self, tc: TypeCtx, resolver_coordinate: TypeOrFieldCoordinate, nullability: Nullability, gen_for_node_resolver: bool) -> Ctx { Ctx::new(tc, resolver_coordinate, self.cfg[MaxValueDepth], nullability, gen_for_node_resolver) }

    fn gen_value(&self, value_ctx: Ctx, selective: bool, selections: Option<EngineSelectionSet>, ctx: EngineCtx) -> Option<KotlinAny> {
        if todo!("translate IsExpression at Kotlin line 221") && value_ctx.nullability.can_be_null {
            return if value_ctx.over_budget || self.rs.sample_weight(self.cfg[ExplicitNullValueWeight]) {
                None;
            } else {
                gen_value(value_ctx.copy(Nullable::new(false)), selective, selections, ctx);
            };
        };
        return todo!("translate WhenExpression at Kotlin line 229");
    }

    fn maybe_gen_root_field_ref(&self, value_ctx: Ctx, ctx: EngineCtx, type_: GraphQLObjectType) -> Option<RootFieldReference> {
        let avail_refs = ctx.field_refs.ref_fields_for(type_).todo!("translate CallExpression at Kotlin line 369").todo!("translate CallExpression at Kotlin line 376");
        if avail_refs.is_empty() || !self.rs.sample_weight(self.cfg[ResolverFieldRefWeight]) {
            return None;
        };
        let ref_ = Arb::element(avail_refs)::next(self.rs);
        let args = ref_.ref_field.arguments.todo!("translate CallExpression at Kotlin line 392");
        return ctx.create_root_field_reference(ref_.root_field_path, ref_.ref_type, args);
    }

    fn maybe_gen_node_ref(&self, value_ctx: Ctx, ctx: EngineCtx, type_: GraphQLObjectType) -> Option<NodeReference> { todo!("translate WhenExpression at Kotlin line 407") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolverValueGen_Ctx {
    pub tc: TypeCtx,
    pub resolver_coordinate: TypeOrFieldCoordinate,
    pub depth: i32,
    pub max_depth: i32,
    pub nullability: Nullability,
    pub gen_for_node_resolver: bool,
    pub over_budget: bool,
}

impl ResolverValueGen_Ctx {
    pub fn new(tc: TypeCtx, resolver_coordinate: TypeOrFieldCoordinate, depth: i32, max_depth: i32, nullability: Nullability, gen_for_node_resolver: bool) -> Self {
        Self { tc, resolver_coordinate, depth, max_depth, nullability, gen_for_node_resolver, over_budget: todo!("derive property at Kotlin line 198") }
    }

    pub fn traverse(&self, field: GraphQLFieldDefinition) -> Ctx { push(self.tc.traverse(field)).copy(false) }

    pub fn traverse(&self, type_: GraphQLType) -> Ctx { copy(self.tc.traverse(type_)) }

    fn push(&self, type_: TypeCtx) -> Ctx { copy(type_, self.depth + 1, Nullability::new(type_.type_)) }
}

pub trait ResolverValueGen_Nullability {

}

pub struct ResolverValueGen_Nullability_Companion {

}

impl ResolverValueGen_Nullability_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, type_: GraphQLType) -> Nullability { if todo!("translate IsExpression at Kotlin line 431") {
        NonNullable;
    } else {
        Nullable::new(true);
    } }
}

pub struct ResolverValueGen_NonNullable {

}

impl ResolverValueGen_NonNullable {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolverValueGen_Nullable {
    pub can_be_null: bool,
}

impl ResolverValueGen_Nullable {
    pub fn new(can_be_null: bool) -> Self {
        Self { can_be_null }
    }
}

// Kotlin line 446
pub trait EngineCtx {
    fn global_id_codec(&self) -> GlobalIDCodec;
    fn field_refs(&self) -> FieldRefs;
    fn create_node_reference(&self, id: String, object_type: GraphQLObjectType) -> NodeReference;
    fn create_root_field_reference(&self, root_field_path: Vec<String>, type_: GraphQLObjectType, args: HashMap<String, Option<KotlinAny>>) -> RootFieldReference;
}

pub struct EngineCtx_AdaptedEngineExecutionContext {
    pub ctx: EngineExecutionContext,
    pub global_id_codec: GlobalIDCodec,
    pub field_refs: FieldRefs,
}

impl EngineCtx_AdaptedEngineExecutionContext {
    pub fn new(ctx: EngineExecutionContext) -> Self {
        Self { ctx, global_id_codec: todo!("derive property at Kotlin line 462"), field_refs: FieldRefs::new(ctx.full_schema) }
    }

    pub fn create_node_reference(&self, id: String, object_type: GraphQLObjectType) -> NodeReference { self.ctx.create_node_reference(id, object_type) }

    pub fn create_root_field_reference(&self, root_field_path: Vec<String>, type_: GraphQLObjectType, args: HashMap<String, Option<KotlinAny>>) -> RootFieldReference { self.ctx.create_root_field_reference(root_field_path, type_, args) }
}

pub struct EngineCtx_Companion {

}

impl EngineCtx_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, ctx: EngineExecutionContext) -> EngineCtx { AdaptedEngineExecutionContext::new(ctx) }
}

// Kotlin line 483
#[derive(Debug, Clone, PartialEq)]
pub struct FieldRef {
    pub root_field_path: Vec<String>,
    pub ref_field_coord: Coordinate,
    pub ref_field: GraphQLFieldDefinition,
    pub ref_type: GraphQLObjectType,
}

impl FieldRef {
    pub fn new(root_field_path: Vec<String>, ref_field_coord: Coordinate, ref_field: GraphQLFieldDefinition, ref_type: GraphQLObjectType) -> Self {
        Self { root_field_path, ref_field_coord, ref_field, ref_type }
    }
}

// Kotlin line 494
pub trait FieldRefs {
    fn ref_fields_for(&self, type_: GraphQLOutputType) -> Vec<FieldRef>;
}

pub struct FieldRefs_Impl {
    pub map: HashMap<TypeExpr, Vec<FieldRef>>,
}

impl FieldRefs_Impl {
    pub fn new(map: HashMap<TypeExpr, Vec<FieldRef>>) -> Self {
        Self { map }
    }

    pub fn ref_fields_for(&self, type_: GraphQLOutputType) -> Vec<FieldRef> { self.map[TypeExpr::new(type_)].unwrap_or_else(|| vec![]) }
}

pub struct FieldRefs_Companion {
    pub empty: FieldRefs,
}

impl FieldRefs_Companion {
    pub fn new() -> Self {
        Self { empty: todo!("translate ObjectLiteralExpression at Kotlin line 502") }
    }

    pub fn invoke(&self, schema: EngineSchema) -> FieldRefs { Impl::new(build_ref_map(schema.schema.query_type)) }

    fn build_ref_map(&self, root: GraphQLObjectType) -> HashMap<TypeExpr, Vec<FieldRef>> {
        let map = HashMap::new();
        todo!("translate NamedFunction at Kotlin line 511");
        walk(vec![], root);
        return map;
    }
}
