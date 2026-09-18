// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/GraphQLDocuments.kt
use std::collections::{HashMap, HashSet};
use crate::config::CompoundingWeight;
use crate::config::Config;
use crate::random_source_ext::count;
use crate::random_source_ext::sample_weight;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_graphql::graph_ql_oss_extensions::all_children;
use vd_shared_mapping::gj_value_conv::GJValueConv;

// Kotlin line 50
pub fn graph_ql_document(receiver: Companion, schema: EngineSchema, cfg: Config) -> Arb<Document> { graph_ql_document(schema.schema, cfg) }

// Kotlin line 60
pub fn graph_ql_document(receiver: Companion, schema: GraphQLSchema, cfg: Config) -> Arb<Document> { todo!("translate CallExpression at Kotlin line 69") }

// Kotlin line 73
pub trait DocumentGenEnv {
    fn schemas(&self) -> Schemas;
    fn cfg(&self) -> Config;
    fn rs(&self) -> RandomSource;
    fn document_gen(&self) -> GraphQLDocumentGen;
    fn operation_gen(&self) -> GraphQLOperationGen;
    fn selection_set_gen(&self) -> GraphQLSelectionSetGen;
    fn directive_gen(&self) -> GraphQLDirectivesGen;
    fn arguments_gen(&self) -> GraphQLArgumentsGen;
    fn ir_gen(&self) -> IRGen;
    fn check_depth(&self, depth: i32) -> bool { depth <= self.cfg[MaxSelectionSetDepth] }
}

pub struct DocumentGenEnv_Companion {

}

impl DocumentGenEnv_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, schema: GraphQLSchema, cfg: Config, rs: RandomSource) -> DocumentGenEnv { this(Schemas::new(schema), cfg, rs) }

    pub fn invoke(&self, schemas: Schemas, cfg: Config, rs: RandomSource) -> DocumentGenEnv { Impl::new(schemas, cfg, rs) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DocumentGenEnv_Companion_Impl {
    pub schemas: Schemas,
    pub cfg: Config,
    pub rs: RandomSource,
    pub document_gen: Inferred,
    pub operation_gen: Inferred,
    pub selection_set_gen: Inferred,
    pub directive_gen: Inferred,
    pub arguments_gen: Inferred,
    pub ir_gen: IRGen,
}

impl DocumentGenEnv_Companion_Impl {
    pub fn new(schemas: Schemas, cfg: Config, rs: RandomSource) -> Self {
        Self { schemas, cfg, rs, document_gen: GraphQLDocumentGen::new(self), operation_gen: GraphQLOperationGen::new(self), selection_set_gen: GraphQLSelectionSetGen::new(self), directive_gen: GraphQLDirectivesGen::new(self), arguments_gen: GraphQLArgumentsGen::new(self), ir_gen: IRGen::new(schemas.viaduct_schema, cfg[DocumentUncoercedValueWeight], cfg, rs) }
    }
}

// Kotlin line 118
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentGenCtx {
    pub schemas: Schemas,
    pub sb: SelectionsBuilder,
    pub type_condition: GraphQLCompositeType,
    pub fragments: Fragments,
    pub variables: Variables,
    pub incremental_labels: IncrementalLabels,
    pub is_subscription_operation: bool,
    pub depth: i32,
    pub is_subscription_selection: bool,
    pub is_mutation_selection: bool,
    pub type_as_implementing_type: GraphQLImplementingType,
    pub keep_generating: bool,
}

impl DocumentGenCtx {
    pub fn new(schemas: Schemas, sb: SelectionsBuilder, type_condition: GraphQLCompositeType, fragments: Fragments, variables: Variables, incremental_labels: IncrementalLabels, is_subscription_operation: bool, depth: i32) -> Self {
        Self { schemas, sb, type_condition, fragments, variables, incremental_labels, is_subscription_operation, depth, is_subscription_selection: todo!("derive property at Kotlin line 128"), is_mutation_selection: todo!("derive property at Kotlin line 129"), type_as_implementing_type: todo!("derive property at Kotlin line 131"), keep_generating: todo!("derive property at Kotlin line 151") }
    }

    pub fn selectable_fields(&self, cfg: Config) -> Vec<GraphQLFieldDefinition> { todo!("translate WhenExpression at Kotlin line 134") }

    pub fn push(&self, sb: SelectionsBuilder, type_condition: GraphQLCompositeType) -> DocumentGenCtx { copy(sb, type_condition, self.depth + 1) }
}

pub struct DocumentGenCtx_Companion {

}

impl DocumentGenCtx_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, schemas: Schemas, type_condition: GraphQLCompositeType, is_subscription_operation: bool) -> DocumentGenCtx { DocumentGenCtx::new(schemas, SelectionsBuilder::new(), type_condition, Fragments::new(schemas), Variables::new(schemas), IncrementalLabels::new(), is_subscription_operation, 0) }
}

// Kotlin line 187
pub struct GraphQLDocumentGen {
    pub env: DocumentGenEnv,
}

impl GraphQLDocumentGen {
    pub fn new(env: DocumentGenEnv) -> Self {
        Self { env }
    }

    pub fn gen_(&self) -> Document {
        let db = DocumentBuilder::new(schemas);
        let arb_operation = Arb::of(list_of_not_null(todo!("translate BinaryExpression at Kotlin line 195"), todo!("translate SafeQualifiedExpression at Kotlin line 196"), todo!("translate SafeQualifiedExpression at Kotlin line 197")));
        Arb::list(arb_operation, cfg[OperationCount])::next(rs)::todo!("translate CallExpression at Kotlin line 204");
        return db.build();
    }
}

// Kotlin line 218
pub struct GraphQLOperationGen {
    pub env: DocumentGenEnv,
}

impl GraphQLOperationGen {
    pub fn new(env: DocumentGenEnv) -> Self {
        Self { env }
    }

    pub fn gen_(&self, db: DocumentBuilder, object_type: GraphQLObjectType, operation_type: Operation, can_be_anonymous: bool) -> OperationDefinition {
        let variables = Variables::new(schemas);
        let name = if can_be_anonymous && rs.sample_weight(cfg[AnonymousOperationWeight]) {
            None;
        } else {
            Arb::graph_ql_name(cfg[TypeNameLength])::todo!("translate CallExpression at Kotlin line 235")::next(rs);
        };
        let directive_location = todo!("translate WhenExpression at Kotlin line 239");
        let ctx = DocumentGenCtx::new(schemas, SelectionsBuilder::new(), object_type, db.fragments, variables, db.incremental_labels, object_type == schemas.schema.subscription_type);
        return OperationDefinition::new_operation_definition()::name(name)::operation(operation_type)::selection_set(selection_set_gen.gen_(ctx))::directives(directive_gen.gen_(directive_location, ctx))::variable_definitions(variables.variables)::build();
    }
}

// Kotlin line 258
pub struct GraphQLSelectionSetGen {
    pub env: DocumentGenEnv,
}

impl GraphQLSelectionSetGen {
    pub fn new(env: DocumentGenEnv) -> Self {
        Self { env }
    }

    pub fn gen_(&self, ctx: DocumentGenCtx) -> SelectionSet {
        if check_depth(ctx.depth) {
            todo!("translate CallExpression at Kotlin line 267");
            todo!("translate CallExpression at Kotlin line 274");
            todo!("translate CallExpression at Kotlin line 282");
        };
        if ctx.sb.is_empty {
            let fallback_field = Arb::of(fallback_fields(ctx))::next(rs);
            gen_field(ctx, fallback_field);
        };
        return ctx.sb.build();
    }

    fn depth_adjusted_count(&self, ctx: DocumentGenCtx, cw: CompoundingWeight) -> i32 {
        let adjusted_weight = cw.copy(max(cw.max - ctx.depth, 0));
        return rs.count(adjusted_weight);
    }

    fn fallback_fields(&self, ctx: DocumentGenCtx) -> Vec<GraphQLFieldDefinition> { ctx.selectable_fields(cfg).todo!("translate CallExpression at Kotlin line 308") }

    fn gen_field(&self, ctx: DocumentGenCtx, field: GraphQLFieldDefinition) {
        let arguments = arguments_gen.gen_(field.arguments, ctx);
        let unwrapped_field_type = GraphQLTypeUtil::unwrap_all_as(field.type_);
        let mut key = FieldKey::new(field.name, None, arguments.map(todo!("translate CallableReferenceExpression at Kotlin line 319")).to_set(), TypeExpr::new(field.type_));
        let field_composite_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 323");
        if !ctx.sb.can_add(key) || rs.sample_weight(cfg[AliasWeight]) {
            key = with_alias(ctx, key, cfg[FieldNameLength]);
        };
        let directives = gen_directives(ctx, DirectiveLocation::field);
        let field_selections = todo!("translate SafeQualifiedExpression at Kotlin line 331");
        if field_selections != None {
            gen_(ctx.push(field_selections, field_composite_type));
        };
        let field_selection = FieldSelection::new(key, field_selections, directives);
        ctx.sb.add(field_selection);
    }

    fn with_alias(&self, ctx: DocumentGenCtx, key: FieldKey, alias_name_size: IntRange) -> FieldKey {
        let key_with_alias = Arb::graph_ql_name(alias_name_size)::with_edgecases(ctx.selectable_fields(cfg).todo!("translate CallExpression at Kotlin line 350"))::generate(rs)::take(100)::todo!("translate CallExpression at Kotlin line 353")::filter(todo!("translate CallableReferenceExpression at Kotlin line 354"))::first_or_null();
        if todo!("translate BinaryExpression at Kotlin line 357") { return key_with_alias };
        let new_alias_name_size = (alias_name_size.first + 1) ..= (alias_name_size.last + 1);
        return with_alias(ctx, key, new_alias_name_size);
    }

    fn gen_inline_fragment(&self, ctx: DocumentGenCtx) {
        let spreadable_types = schemas.rels.spreadable_types(ctx.type_condition);
        if spreadable_types.is_empty() { return };
        let type_condition = Arb::of(spreadable_types)::next(rs);
        let spread_scope = ctx.sb.new_spread_scope();
        let spread_ctx = ctx.push(spread_scope, type_condition);
        gen_(spread_ctx);
        let is_untyped = type_condition == ctx.type_condition && rs.sample_weight(cfg[UntypedInlineFragmentWeight]);
        let sdl_type_condition = if is_untyped { None } else { type_condition.name };
        let directives = directive_gen.gen_(DirectiveLocation::inline_fragment, ctx);
        let selection = InlineFragmentSelection::new(sdl_type_condition, spread_ctx.sb.selections, directives);
        ctx.sb.add(selection);
    }

    fn gen_fragment_spread(&self, ctx: DocumentGenCtx) {
        let spreadable_fragments = ctx.fragments.spreadable_fragments(ctx.sb, ctx.type_condition).todo!("translate CallExpression at Kotlin line 392");
        let mut fragment: Option<FragmentDef> = None;
        if spreadable_fragments.is_empty() || rs.sample_weight(cfg[FragmentDefinitionWeight]) {
            let spreadable_types = schemas.rels.spreadable_types(ctx.type_condition);
            if spreadable_types.is_not_empty() {
                let fragment_type_condition = Arb::of(spreadable_types)::next(rs);
                fragment = gen_fragment_def(ctx, fragment_type_condition);
            };
        };
        if fragment == None && spreadable_fragments.is_not_empty() {
            fragment = Arb::of(spreadable_fragments)::next(rs);
        };
        if fragment == None { return };
        fragment.variables.todo!("translate CallExpression at Kotlin line 421");
        let selection = FragmentSpreadSelection::new(fragment.name, fragment.sb.selections, gen_directives(ctx, DirectiveLocation::fragment_spread));
        ctx.sb.add(selection);
    }

    fn gen_fragment_def(&self, ctx: DocumentGenCtx, type_condition: GraphQLCompositeType) -> FragmentDef {
        let fragment_scope = ctx.sb.new_fragment_scope();
        let frag_ctx = ctx.push(fragment_scope, type_condition).also(todo!("translate CallableReferenceExpression at Kotlin line 443"));
        let name = Arb::graph_ql_name(cfg[TypeNameLength])::todo!("translate CallExpression at Kotlin line 448")::todo!("translate CallExpression at Kotlin line 449")::next(rs);
        let directives = gen_directives(frag_ctx, DirectiveLocation::fragment_definition);
        let def = FragmentDefinition::new_fragment_definition()::name(name)::type_condition(TypeName::new(type_condition.name))::directives(directives)::selection_set(frag_ctx.sb.build())::build();
        let variables = extract_variables(ctx, def);
        return FragmentDef::new(name, type_condition, def, frag_ctx.sb, variables)::also(todo!("translate CallableReferenceExpression at Kotlin line 463"));
    }

    fn extract_variables(&self, ctx: DocumentGenCtx, node: Node<KotlinAny>) -> Vec<VariableDefinition> {
        let seen = HashSet::new();
        let vars = HashSet::new();
        let queue = LinkedList::new(vec![node]);
        todo!("translate WhileExpression at Kotlin line 478");
        return vars.to_list();
    }

    fn gen_directives(&self, ctx: DocumentGenCtx, location: DirectiveLocation) -> Vec<Directive> { directive_gen.gen_(location, ctx) }
}

// Kotlin line 502
pub struct GraphQLArgumentsGen {
    pub env: DocumentGenEnv,
}

impl GraphQLArgumentsGen {
    pub fn new(env: DocumentGenEnv) -> Self {
        Self { env }
    }

    pub fn gen_(&self, args: Vec<GraphQLArgument>, ctx: DocumentGenCtx, can_use_variables: bool) -> Vec<Argument> { args.todo!("translate CallExpression at Kotlin line 509") }

    pub fn gen_(&self, arg: GraphQLArgument, ctx: DocumentGenCtx, can_use_variables: bool) -> Option<Argument> {
        let can_inull = arg.has_set_default_value() || GraphQLTypeUtil::is_nullable(arg.type_);
        return if can_inull && rs.sample_weight(cfg[ImplicitNullValueWeight]) {
            None;
        } else {
            let arg_default = todo!("translate SafeQualifiedExpression at Kotlin line 525");
            Argument::new(arg.name, gen_value(arg.type_, ctx, arg_default, can_use_variables));
        };
    }

    fn gen_value(&self, type_: GraphQLInputType, ctx: DocumentGenCtx, location_default: Option<Value<KotlinAny>>, can_use_variables: bool) -> Value<KotlinAny> {
        return if can_use_variables && rs.sample_weight(cfg[VariableWeight]) {
            let possible_variables = ctx.variables.variables_for_type(type_, location_default);
            let variable = if possible_variables.is_empty() {
                gen_variable(type_, ctx);
            } else {
                Arb::of(possible_variables)::next(rs);
            };
            VariableReference::new(variable.name);
        } else {
            GJValueConv::new(type_)::invert(ir_gen.gen_value(type_));
        };
    }

    fn gen_variable(&self, for_type: GraphQLInputType, ctx: DocumentGenCtx) -> VariableDefinition {
        let default = if rs.sample_weight(cfg[DefaultValueWeight]) {
            GJValueConv::new(for_type)::invert(ir_gen.gen_value(for_type));
        } else {
            None;
        };
        let name = Arb::graph_ql_field_name(cfg)::todo!("translate CallExpression at Kotlin line 568")::next(rs);
        return VariableDefinition::new_variable_definition()::name(name)::type_(for_type.as_ast_type())::default_value(default)::directives(directive_gen.gen_(DirectiveLocation::variable_definition, ctx, false))::build()::also(todo!("translate CallableReferenceExpression at Kotlin line 581"));
    }
}

// Kotlin line 585
pub struct GraphQLDirectivesGen {
    pub env: DocumentGenEnv,
    incremental_dirs: Inferred,
    conditional_dirs: Inferred,
}

impl GraphQLDirectivesGen {
    pub fn new(env: DocumentGenEnv) -> Self {
        Self { env, incremental_dirs: set_of("stream".to_owned(), "defer".to_owned()), conditional_dirs: set_of("skip".to_owned(), "include".to_owned()) }
    }

    pub fn gen_(&self, location: DirectiveLocation, ctx: DocumentGenCtx, can_use_variables: bool) -> Vec<Directive> {
        let directive_weight = cfg[AppliedDirectiveWeight];
        todo!("translate NamedFunction at Kotlin line 599");
        let pool = todo!("translate SafeQualifiedExpression at Kotlin line 617").unwrap_or_else(|| HashSet::new());
        return loop_(vec![], pool.to_set());
    }

    fn gen_arguments(&self, defs: Vec<GraphQLArgument>, ctx: DocumentGenCtx, can_use_variables: bool, is_incremental: bool) -> Vec<Argument> {
        todo!("translate NamedFunction at Kotlin line 649");
        todo!("translate NamedFunction at Kotlin line 672");
        return loop_(vec![], defs);
    }
}
