// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/GraphQLSchemas.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::random_source_ext::sample_weight;
use vd_engine_wiring::viaduct_wiring_factory::ViaductWiringFactory;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_runtime::default_coroutine_interop::DefaultCoroutineInterop;
use vd_shared_mapping::gj_value_conv::GJValueConv;

// Kotlin line 54
pub fn graph_ql_schema(receiver: Companion, cfg: Config) -> Arb<GraphQLSchema> { Arb::graph_ql_types(cfg)::todo!("translate CallExpression at Kotlin line 56") }

// Kotlin line 60
pub fn graph_ql_schema(receiver: Companion, types: GraphQLTypes, cfg: Config) -> Arb<GraphQLSchema> { todo!("translate CallExpression at Kotlin line 66") }

// Kotlin line 70
pub struct SchemaGenerator {
    pub cfg: Config,
    pub rs: RandomSource,
    empty_query: GraphQLObjectType,
}

impl SchemaGenerator {
    pub fn new(cfg: Config, rs: RandomSource) -> Self {
        Self { cfg, rs, empty_query: GraphQLObjectType::new_object()::name("EmptyQuery".to_owned())::field(GraphQLFieldDefinition::new_field_definition()::name("placeholder".to_owned())::type_(Scalars::graph_ql_int)::build())::build() }
    }

    fn code_registry(&self, types: GraphQLTypes) -> GraphQLCodeRegistry {
        let type_resolver = todo!("translate CallExpression at Kotlin line 85");
        return GraphQLCodeRegistry::new_code_registry()::todo!("translate CallExpression at Kotlin line 96")::todo!("translate CallExpression at Kotlin line 112")::build();
    }

    pub fn create_schema(&self, types: GraphQLTypes) -> GraphQLSchema {
        let query_type = todo!("translate SafeQualifiedExpression at Kotlin line 124").unwrap_or_else(|| self.empty_query);
        return GraphQLSchema::new_schema()::query(query_type)::additional_types(types.interfaces.values.to_set())::additional_types((types.objects.values.to_set() - query_type))::additional_types(types.inputs.values.to_set())::additional_types(types.unions.values.to_set())::additional_types(types.scalars.values.to_set())::additional_types(types.enums.values.to_set())::additional_directives(types.directives.values.to_set())::code_registry(code_registry(types))::build()::let_(todo!("translate CallableReferenceExpression at Kotlin line 137"));
    }

    pub fn create_schema(&self, sdl: String) -> GraphQLSchema {
        let tdr = SchemaParser::new()::parse(sdl);
        return FastSchemaGenerator::new()::make_executable_schema(tdr, ViaductWiringFactory::build_runtime_wiring(DefaultCoroutineInterop));
    }

    pub fn finalize(&self, schema: GraphQLSchema) -> GraphQLSchema {
        let vschema = EngineSchema::new(schema);
        let ir_gen = IRGen::new(vschema, CycleGroups::all_input_cycles(vschema), CycleGroups::mandatory_input_cycles(vschema), self.cfg[SchemaUncoercedValueWeight], self.cfg, self.rs);
        return schema.todo!("translate CallExpression at Kotlin line 175").todo!("translate CallExpression at Kotlin line 184");
    }
}

// Kotlin line 190
pub struct AddDefaults {
    ir_gen: IRGen,
    cfg: Config,
    rs: RandomSource,
}

impl AddDefaults {
    pub fn new(ir_gen: IRGen, cfg: Config, rs: RandomSource) -> Self {
        Self { ir_gen, cfg, rs }
    }

    pub fn visit_graph_ql_directive(&self, node: GraphQLDirective, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl { if todo!("translate BinaryExpression at Kotlin line 200") {
        TraversalControl::abort;
    } else {
        TraversalControl::continue_;
    } }

    pub fn visit_graph_ql_input_object_field(&self, field: GraphQLInputObjectField, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl {
        let parent = context.parent_node;
        if todo!("translate IsExpression at Kotlin line 212") && parent.is_one_of {
            return TraversalControl::continue_;
        };
        if self.rs.sample_weight(self.cfg[DefaultValueWeight]) {
            change_node(context, field.todo!("translate CallExpression at Kotlin line 219"));
        };
        return TraversalControl::continue_;
    }

    pub fn visit_graph_ql_argument(&self, arg: GraphQLArgument, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl {
        if self.rs.sample_weight(self.cfg[DefaultValueWeight]) {
            change_node(context, arg.todo!("translate CallExpression at Kotlin line 235"));
        };
        return TraversalControl::continue_;
    }

    fn gen_default_value(&self, type_: GraphQLInputType) -> Value<KotlinAny> {
        let ir = self.ir_gen.gen_value(type_);
        return GJValueConv::new(type_)::invert(ir);
    }
}

// Kotlin line 250
pub struct AddAppliedDirectives {
    schema: EngineSchema,
    ir_gen: IRGen,
    cfg: Config,
    rs: RandomSource,
    directives_by_location: Inferred,
    directives_by_name: Inferred,
    directive_dependency_info_by_name: Inferred,
    directives_by_referenced_input_like_type: HashMap<String, HashSet<String>>,
    directive_dependencies: HashMap<String, HashSet<String>>,
    as_reference: GraphQLInputType,
}

impl AddAppliedDirectives {
    pub fn new(schema: EngineSchema, ir_gen: IRGen, cfg: Config, rs: RandomSource) -> Self {
        Self { schema, ir_gen, cfg, rs, directives_by_location: schema.schema.directives.todo!("translate CallExpression at Kotlin line 262"), directives_by_name: schema.schema.directives.todo!("translate CallExpression at Kotlin line 277").todo!("translate CallExpression at Kotlin line 278"), directive_dependency_info_by_name: self.directives_by_name.todo!("translate CallExpression at Kotlin line 281"), directives_by_referenced_input_like_type: self.directive_dependency_info_by_name.entries.todo!("translate CallExpression at Kotlin line 287"), directive_dependencies: self.directive_dependency_info_by_name.todo!("translate CallExpression at Kotlin line 295"), as_reference: todo!("derive property at Kotlin line 610") }
    }

    pub fn visit_graph_ql_directive(&self, node: GraphQLDirective, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl { if todo!("translate BinaryExpression at Kotlin line 304") {
        TraversalControl::abort;
    } else {
        TraversalControl::continue_;
    } }

    pub fn visit_graph_ql_argument(&self, node: GraphQLArgument, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl { todo!("translate CallExpression at Kotlin line 314") }

    pub fn visit_graph_ql_object_type(&self, node: GraphQLObjectType, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl { todo!("translate CallExpression at Kotlin line 329") }

    pub fn visit_graph_ql_field_definition(&self, node: GraphQLFieldDefinition, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl { todo!("translate CallExpression at Kotlin line 339") }

    pub fn visit_graph_ql_interface_type(&self, node: GraphQLInterfaceType, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl { todo!("translate CallExpression at Kotlin line 349") }

    pub fn visit_graph_ql_union_type(&self, node: GraphQLUnionType, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl { todo!("translate CallExpression at Kotlin line 359") }

    pub fn visit_graph_ql_enum_type(&self, node: GraphQLEnumType, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl { todo!("translate CallExpression at Kotlin line 369") }

    pub fn visit_graph_ql_enum_value_definition(&self, node: GraphQLEnumValueDefinition, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl { todo!("translate CallExpression at Kotlin line 379") }

    pub fn visit_graph_ql_input_object_type(&self, node: GraphQLInputObjectType, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl { todo!("translate CallExpression at Kotlin line 389") }

    pub fn visit_graph_ql_input_object_field(&self, node: GraphQLInputObjectField, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl { todo!("translate CallExpression at Kotlin line 399") }

    fn replace_applied_directives(&self, ctx: TraverserContext<GraphQLSchemaElement>, loc: DirectiveLocation, allow_deprecated: bool, do_replace: Box<dyn Fn(Vec<GraphQLAppliedDirective>) -> GraphQLSchemaElement>) -> TraversalControl { ctx.todo!("translate CallExpression at Kotlin line 416") }

    fn gen_applied_directives(&self, loc: DirectiveLocation, traversed_directives: HashSet<String>, allow_deprecated: bool, owner_directives: HashSet<String>) -> Vec<GraphQLAppliedDirective> {
        todo!("translate NamedFunction at Kotlin line 445");
        let pool = candidate_directives(loc, traversed_directives, allow_deprecated, owner_directives);
        return loop_(vec![], pool.to_set());
    }

    fn candidate_directives(&self, loc: DirectiveLocation, traversed_directives: HashSet<String>, allow_deprecated: bool, owner_directives: HashSet<String>) -> HashSet<GraphQLDirective> { (self.directives_by_location[loc].unwrap_or_else(|| HashSet::new())).todo!("translate CallExpression at Kotlin line 484").todo!("translate CallExpression at Kotlin line 493").todo!("translate CallExpression at Kotlin line 501") }

    fn would_create_directive_cycle(&self, host_directive: String, candidate_directive: String) -> bool {
        if host_directive == candidate_directive {
            return true;
        };
        let seen = HashSet::new();
        todo!("translate NamedFunction at Kotlin line 526");
        return can_reach(candidate_directive);
    }

    fn build_directive_dependency_info(&self, directive: GraphQLDirective) -> DirectiveDependencyInfo {
        let dependencies = HashSet::new();
        let traversed_directive_defs = HashSet::new();
        let referenced_input_like_types = HashSet::new();
        let traversed_input_like_types = HashSet::new();
        let traverser = Traverser::depth_first_with_named_children(todo!("translate LambdaExpression at Kotlin line 546"), None, None);
        let visitor = todo!("translate ObjectLiteralExpression at Kotlin line 558");
        directive.arguments.todo!("translate CallExpression at Kotlin line 560");
        return DirectiveDependencyInfo::new(dependencies, referenced_input_like_types);
    }

    fn dependency_children(&self, element: GraphQLSchemaElement, dependencies: HashSet<String>, referenced_input_like_types: HashSet<String>, traversed_directive_defs: HashSet<String>, traversed_input_like_types: HashSet<String>) -> HashMap<String, Vec<GraphQLSchemaElement>> { todo!("translate WhenExpression at Kotlin line 577") }

    fn resolved_children(&self, element: GraphQLSchemaElement) -> HashMap<String, Vec<GraphQLSchemaElement>> { element.children_with_type_references.children.todo!("translate CallExpression at Kotlin line 600") }

    fn unless_introspection(&self, fn_: Box<dyn Fn() -> TraversalControl>) -> TraversalControl {
        let node = this_node();
        if todo!("translate IsExpression at Kotlin line 624") && node.name.starts_with("__".to_owned()) {
            return TraversalControl::abort;
        };
        if todo!("translate IsExpression at Kotlin line 627") && node.name.starts_with("__".to_owned()) {
            return TraversalControl::abort;
        };
        return fn_();
    }

    fn collect_traversed_directives(&self) -> HashSet<String> { parent_nodes.todo!("translate CallExpression at Kotlin line 633").to_set() }

    fn containing_directive_name(&self) -> Option<String> { parent_nodes.todo!("translate CallExpression at Kotlin line 635") }

    fn owner_directive_names(&self) -> HashSet<String> { HashSet::new()::todo!("translate CallExpression at Kotlin line 638") }

    fn collect_containing_input_like_type_names(&self) -> HashSet<String> { HashSet::new()::todo!("translate CallExpression at Kotlin line 646") }

    fn input_like_type_name(&self) -> Option<String> { todo!("translate WhenExpression at Kotlin line 654") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AddAppliedDirectives_DirectiveDependencyInfo {
    pub directives: HashSet<String>,
    pub referenced_input_like_types: HashSet<String>,
}

impl AddAppliedDirectives_DirectiveDependencyInfo {
    pub fn new(directives: HashSet<String>, referenced_input_like_types: HashSet<String>) -> Self {
        Self { directives, referenced_input_like_types }
    }
}
