// Draft only. Source core/shared/graphql/src/main/kotlin/viaduct/graphql/utils/ViaductQueryTraverser.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 30
pub struct ViaductQueryTraverser {
    schema: GraphQLSchema,
    roots: Vec<Node<KotlinAny>>,
    root_parent_type: GraphQLCompositeType,
    fragments_by_name: HashMap<String, FragmentDefinition>,
    coerced_variables: Option<CoercedVariables>,
    options: Option<QueryTraversalOptions>,
}

impl ViaductQueryTraverser {
    pub fn new(schema: GraphQLSchema, roots: Vec<Node<KotlinAny>>, root_parent_type: GraphQLCompositeType, fragments_by_name: HashMap<String, FragmentDefinition>, coerced_variables: Option<CoercedVariables>, options: Option<QueryTraversalOptions>) -> Self {
        Self { schema, roots, root_parent_type, fragments_by_name, coerced_variables, options }
    }

    pub fn visit_depth_first(&self, query_visitor: Option<QueryVisitor>) -> Option<KotlinAny> { visit_impl(query_visitor, None) }

    pub fn visit_post_order(&self, visitor: Option<QueryVisitor>) {
        visit_impl(visitor, false);
    }

    pub fn visit_pre_order(&self, visitor: Option<QueryVisitor>) {
        visit_impl(visitor, true);
    }

    pub fn reduce_post_order<T>(&self, query_reducer: QueryReducer<Option<T>>, initial_value: Option<T>) -> Option<T> {
        let mut acc: Option<T> = initial_value;
        visit_post_order(todo!("translate ObjectLiteralExpression at Kotlin line 181"));
        return acc;
    }

    pub fn reduce_pre_order<T>(&self, query_reducer: QueryReducer<Option<T>>, initial_value: Option<T>) -> Option<T> {
        let mut acc: Option<T> = initial_value;
        visit_pre_order(todo!("translate ObjectLiteralExpression at Kotlin line 203"));
        return acc;
    }

    fn children_of(&self, node: Node<KotlinAny>) -> Option<Vec<Option<Node<KotlinAny>>>> {
        if todo!("translate IsExpression at Kotlin line 212") {
            return node.children;
        };
        return vec![self.fragments_by_name[node.name]];
    }

    fn visit_impl(&self, visit_field_callback: Option<QueryVisitor>, pre_order: Option<bool>) -> Option<KotlinAny> {
        let root_vars: HashMap<Option<Class<KotlinAny>>, Option<KotlinAny>> = LinkedHashMap::new();
        let context = query_traversal_context_constructor.new_instance(self.root_parent_type, None, None, GraphQLContext::get_default());
        root_vars[query_traversal_context_klass] = context;
        let pre_order_callback: Option<QueryVisitor>;
        let post_order_callback: Option<QueryVisitor>;
        if pre_order == None {
            pre_order_callback = visit_field_callback;
            post_order_callback = visit_field_callback;
        } else {
            let no_op: QueryVisitor = QueryVisitorStub::new();
            pre_order_callback = if pre_order { visit_field_callback } else { no_op };
            post_order_callback = if !pre_order { visit_field_callback } else { no_op };
        };
        let node_traverser = todo!("translate CallExpression at Kotlin line 242");
        let node_visitor_with_type_tracking = ViaductNodeVisitorWithTypeTracking::new(todo!("translate PostfixExpression at Kotlin line 251"), todo!("translate PostfixExpression at Kotlin line 252"), todo!("translate PostfixExpression at Kotlin line 253").to_map(), self.schema, self.fragments_by_name, self.options.unwrap_or_else(|| query_traversal_options));
        return node_traverser.depth_first(node_visitor_with_type_tracking, self.roots);
    }
}

pub struct ViaductQueryTraverser_Companion {
    query_traversal_context_klass: Inferred,
    query_traversal_options: Inferred,
    query_traversal_context_constructor: Inferred,
}

impl ViaductQueryTraverser_Companion {
    pub fn new() -> Self {
        Self { query_traversal_context_klass: Class::for_name("graphql.analysis.QueryTraversalContext".to_owned()), query_traversal_options: QueryTraversalOptions::default_options(), query_traversal_context_constructor: self.query_traversal_context_klass.get_declared_constructor(todo!("translate ClassLiteralExpression at Kotlin line 64").java, todo!("translate ClassLiteralExpression at Kotlin line 65").java, todo!("translate ClassLiteralExpression at Kotlin line 66").java, todo!("translate ClassLiteralExpression at Kotlin line 67").java).todo!("translate CallExpression at Kotlin line 68") }
    }

    pub fn from_document_with_raw_variables(&self, schema: GraphQLSchema, document: Document, operation: Option<String>, raw_variables: RawVariables, options: Option<QueryTraversalOptions>) -> ViaductQueryTraverser {
        let get_operation_result = NodeUtil::get_operation(document, operation);
        let variable_definitions = get_operation_result.operation_definition.variable_definitions;
        let coerced_vars = ValuesResolver::coerce_variable_values(schema, variable_definitions, raw_variables, GraphQLContext::get_default(), Locale::get_default());
        return ViaductQueryTraverser::new(schema, vec![get_operation_result.operation_definition], get_root_type_from_operation(schema, get_operation_result.operation_definition), get_operation_result.fragments_by_name, coerced_vars, options);
    }

    pub fn from_document(&self, schema: GraphQLSchema, document: Document, operation: Option<String>, coerced_variables: CoercedVariables, options: Option<QueryTraversalOptions>) -> Inferred { NodeUtil::get_operation(document, operation)::todo!("translate CallExpression at Kotlin line 105") }

    pub fn from_root(&self, schema: GraphQLSchema, root: Node<KotlinAny>, root_parent_type: GraphQLCompositeType, fragments_by_name: HashMap<String, FragmentDefinition>, coerced_variables: CoercedVariables, options: Option<QueryTraversalOptions>) -> ViaductQueryTraverser { ViaductQueryTraverser::new(schema, vec![root], root_parent_type, fragments_by_name, coerced_variables, options) }

    fn get_root_type_from_operation(&self, schema: GraphQLSchema, operation_definition: OperationDefinition) -> GraphQLObjectType { todo!("translate WhenExpression at Kotlin line 137") }

    pub fn new_query_traverser(&self) -> Builder { Builder::new() }
}

pub struct ViaductQueryTraverser_Builder {
    schema: GraphQLSchema,
    document: Option<Document>,
    operation: Option<String>,
    coerced_variables: CoercedVariables,
    raw_variables: Option<RawVariables>,
    root: Option<Node<KotlinAny>>,
    root_parent_type: Option<GraphQLCompositeType>,
    fragments_by_name: HashMap<String, FragmentDefinition>,
    options: Option<QueryTraversalOptions>,
}

impl ViaductQueryTraverser_Builder {
    pub fn new() -> Self {
        Self { schema: todo!("derive property at Kotlin line 262"), document: None, operation: None, coerced_variables: CoercedVariables::empty_variables(), raw_variables: None, root: None, root_parent_type: None, fragments_by_name: HashMap::new(), options: QueryTraversalOptions::default_options() }
    }

    pub fn schema(&self, schema: GraphQLSchema) -> Inferred { todo!("translate CallExpression at Kotlin line 280") }

    pub fn operation_name(&self, operation_name: String) -> Inferred { todo!("translate CallExpression at Kotlin line 290") }

    pub fn document(&self, document: Document) -> Inferred { todo!("translate CallExpression at Kotlin line 300") }

    pub fn variables(&self, variables: HashMap<String, KotlinAny>) -> Inferred { todo!("translate CallExpression at Kotlin line 309") }

    pub fn coerced_variables(&self, coerced_variables: CoercedVariables) -> Inferred { todo!("translate CallExpression at Kotlin line 318") }

    pub fn root(&self, root: Node<KotlinAny>) -> Inferred { todo!("translate CallExpression at Kotlin line 328") }

    pub fn root_parent_type(&self, root_parent_type: GraphQLCompositeType) -> Inferred { todo!("translate CallExpression at Kotlin line 337") }

    pub fn fragments_by_name(&self, fragments_by_name: HashMap<String, FragmentDefinition>) -> Inferred { todo!("translate CallExpression at Kotlin line 346") }

    pub fn options(&self, options: QueryTraversalOptions) -> Inferred { todo!("translate CallExpression at Kotlin line 354") }

    pub fn build(&self) -> ViaductQueryTraverser {
        check_state();
        return todo!("translate WhenExpression at Kotlin line 361");
    }

    fn check_state(&self) {
        todo!("translate WhenExpression at Kotlin line 404");
    }
}

// Kotlin line 415
pub struct ViaductNodeVisitorWithTypeTracking {
    pub pre_order_callback: QueryVisitor,
    pub post_order_callback: QueryVisitor,
    pub variables: HashMap<String, Option<KotlinAny>>,
    pub schema: GraphQLSchema,
    pub fragments_by_name: HashMap<String, FragmentDefinition>,
    pub options: QueryTraversalOptions,
}

impl ViaductNodeVisitorWithTypeTracking {
    pub fn new(pre_order_callback: QueryVisitor, post_order_callback: QueryVisitor, variables: HashMap<String, Option<KotlinAny>>, schema: GraphQLSchema, fragments_by_name: HashMap<String, FragmentDefinition>, options: QueryTraversalOptions) -> Self {
        Self { pre_order_callback, post_order_callback, variables, schema, fragments_by_name, options }
    }
}

pub struct ViaductNodeVisitorWithTypeTracking_Companion {
    include_all: Inferred,
}

impl ViaductNodeVisitorWithTypeTracking_Companion {
    pub fn new() -> Self {
        Self { include_all: todo!("translate ObjectLiteralExpression at Kotlin line 432") }
    }
}
