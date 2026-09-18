// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ResolverOwnedSelectionsArbitrarySchemaTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::checked_arb::CheckedArb;
use vd_shared_arbitrary::config::CompoundingWeight;
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::tests::deep_arb_suite::DeepArbSuite;
use vd_shared_arbitrary::checked_arb::with_check;
use vd_shared_arbitrary::configs::AppliedDirectiveWeight;
use vd_shared_arbitrary::configs::BatchingResolverWeight;
use vd_shared_arbitrary::configs::FieldSelectionWeight;
use vd_shared_arbitrary::configs::GenInterfaceStubsIfNeeded;
use vd_shared_arbitrary::configs::IncludeRequiredResolvers;
use vd_shared_arbitrary::configs::InterfaceTypeSize;
use vd_shared_arbitrary::configs::ListTypeWeight;
use vd_shared_arbitrary::configs::MaxValueDepth;
use vd_shared_arbitrary::configs::ObjectTypeSize;
use vd_shared_arbitrary::configs::OperationCount;
use vd_shared_arbitrary::resolver_config::ResolverConfig;
use vd_shared_arbitrary::configs::SchemaSize;
use vd_shared_arbitrary::configs::UndeclaredFieldResolverWeight;
use vd_shared_arbitrary::configs::UndeclaredNodeResolverWeight;
use vd_shared_arbitrary::configs::UnionTypeSize;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolver_metadata::ResolverType;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::field_resolver_dispatcher::FieldResolverDispatcher;
use crate::node_resolver_dispatcher::NodeResolverDispatcher;
use crate::resolver_selection_projector::ResolverSelectionProjector;
use crate::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 57
pub struct ResolverOwnedSelectionsArbitrarySchemaTest {
    schema_config: Inferred,
    selection_config: Inferred,
    pub comparator: Comparator<GeneratedProjectionCase>,
    pub checked_arb: CheckedArb<GeneratedProjectionCase>,
}

impl ResolverOwnedSelectionsArbitrarySchemaTest {
    pub fn new() -> Self {
        Self { schema_config: Config::default + (todo!("translate BinaryExpression at Kotlin line 68")) + (todo!("translate BinaryExpression at Kotlin line 69")) + (todo!("translate BinaryExpression at Kotlin line 70")) + (todo!("translate BinaryExpression at Kotlin line 71")) + (todo!("translate BinaryExpression at Kotlin line 72")) + (todo!("translate BinaryExpression at Kotlin line 73")) + (todo!("translate BinaryExpression at Kotlin line 74")) + (todo!("translate BinaryExpression at Kotlin line 75")) + (todo!("translate BinaryExpression at Kotlin line 76")) + (todo!("translate BinaryExpression at Kotlin line 77")) + (todo!("translate BinaryExpression at Kotlin line 78")) + (todo!("translate BinaryExpression at Kotlin line 79")), selection_config: self.schema_config + (todo!("translate BinaryExpression at Kotlin line 81")) + (todo!("translate BinaryExpression at Kotlin line 82")), comparator: todo!("translate CallExpression at Kotlin line 85"), checked_arb: Arb::viaduct_schema(self.schema_config)::todo!("translate CallExpression at Kotlin line 92")::with_check(todo!("translate CallableReferenceExpression at Kotlin line 122")) }
    }

    fn check_projection(&self, case: GeneratedProjectionCase) {
        let query_plan = build_plan(case.document, case.schema);
        let root_type = require_not_null(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 127"));
        let non_mat = EngineSelectionSetFactoryImpl::new(case.schema)::engine_selection_set(ParsedSelections::new(root_type.name, case.operation.selection_set, case.fragments), case.variables);
        let native = ExecutionSelectionSet::create(case.schema, query_plan, case.variables);
        let registry = GeneratedDispatcherRegistry::new(case.resolver_config);
        let projector = ResolverSelectionProjector::new(case.schema, registry);
        todo!("translate ForExpression at Kotlin line 145");
    }

    fn check_projection(&self, case: GeneratedProjectionCase, resolver_type: ResolverType, non_mat: EngineSelectionSet, native: EngineSelectionSet, projector: ResolverSelectionProjector) {
        let projected_non_mat = projector.project(non_mat, resolver_type);
        let projected_native = projector.project(native, resolver_type);
        let expected = projected_non_mat.snapshot();
        let actual = projected_native.snapshot();
        let description = todo!("translate StringTemplateExpression at Kotlin line 167");
        assert_snapshots_equal(expected, actual, description);
        assert_no_boundaries(projected_native, case, resolver_type, description);
        assert_eq!(actual, projector.project(projected_native, resolver_type).snapshot(), description);
        assert_selection_order_preserved(native, projected_native, description);
        assert_fragment_round_trips(projected_native, case, description);
    }

    fn assert_fragment_round_trips(&self, selections: EngineSelectionSet, case: GeneratedProjectionCase, description: String) {
        let fragment = selections.to_fragment();
        assert_eq!(selections.variables, fragment.variables.as_map(), description);
        if fragment.document.is_empty() { return };
        let reparsed = EngineSelectionSetFactoryImpl::new(case.schema)::engine_selection_set(ParsedSelections::from_document(selections.type_, fragment.parsed_document), fragment.variables.as_map());
        assert_snapshots_equal(selections.snapshot().with_canonical_typenames(), reparsed.snapshot().with_canonical_typenames(), todo!("translate StringTemplateExpression at Kotlin line 201"));
    }

    fn assert_snapshots_equal(&self, expected: SelectionSnapshot, actual: SelectionSnapshot, description: String, path: String) {
        assert_eq!(expected.type_, actual.type_, format!("{}\nAt {}", description, path));
        assert_eq!(expected.fields.len(), actual.fields.len(), format!("{}\n", description) + format!("Field count at {}\n", path) + todo!("translate StringTemplateExpression at Kotlin line 217") + todo!("translate StringTemplateExpression at Kotlin line 218"));
        expected.fields.zip(actual.fields).todo!("translate CallExpression at Kotlin line 220");
    }

    fn assert_no_boundaries(&self, selections: EngineSelectionSet, case: GeneratedProjectionCase, resolver_type: ResolverType, description: String, top_level: bool) {
        let declared_type = require_not_null(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 253"));
        todo!("translate ForExpression at Kotlin line 255");
    }

    fn assert_selection_order_preserved(&self, source: EngineSelectionSet, projected: EngineSelectionSet, description: String, path: String) {
        let source_type = require_not_null(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 315"));
        if todo!("translate IsExpression at Kotlin line 317") {
            source.schema.rels.possible_object_types(source_type).todo!("translate CallExpression at Kotlin line 318");
            return;
        };
        let source_order = source.selections().todo!("translate CallExpression at Kotlin line 330").todo!("translate CallExpression at Kotlin line 331").distinct();
        let projected_order = projected.selections().todo!("translate CallExpression at Kotlin line 334").todo!("translate CallExpression at Kotlin line 335").distinct();
        assert_subsequence(source_order, projected_order, format!("{}\nAt {}", description, path));
        projected.traversable_selections().todo!("translate CallExpression at Kotlin line 344").todo!("translate CallExpression at Kotlin line 345");
    }

    fn snapshot(&self) -> SelectionSnapshot {
        let concrete_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 363");
        let semantic_selections = selections().todo!("translate CallExpression at Kotlin line 364");
        let traversable = traversable_selections().todo!("translate CallExpression at Kotlin line 371").to_set();
        let unique_selections = semantic_selections.todo!("translate CallExpression at Kotlin line 374");
        let type_conditions_with_data = unique_selections.todo!("translate CallExpression at Kotlin line 376").todo!("translate CallExpression at Kotlin line 377");
        let normalized_selections = unique_selections.todo!("translate CallExpression at Kotlin line 380").sorted_with(compare_by(todo!("translate LambdaExpression at Kotlin line 386"), todo!("translate LambdaExpression at Kotlin line 387"), todo!("translate LambdaExpression at Kotlin line 388")));
        return SelectionSnapshot::new(type_, normalized_selections.todo!("translate CallExpression at Kotlin line 394"));
    }

    fn assert_subsequence<T>(&self, expected: Vec<T>, actual: Vec<T>, description: String) {
        let mut expected_index = 0;
        todo!("translate ForExpression at Kotlin line 429");
    }
}

// Kotlin line 445
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticSelection {
    pub selection: EngineSelection,
    pub type_condition: String,
}

impl SemanticSelection {
    pub fn new(selection: EngineSelection, type_condition: String) -> Self {
        Self { selection, type_condition }
    }
}

// Kotlin line 450
#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedProjectionCase {
    pub schema: EngineSchema,
    pub document: String,
    pub operation: OperationDefinition,
    pub fragments: HashMap<String, FragmentDefinition>,
    pub variables: HashMap<String, Option<KotlinAny>>,
    pub resolver_config: ResolverConfig,
}

impl GeneratedProjectionCase {
    pub fn new(schema: EngineSchema, document: String, operation: OperationDefinition, fragments: HashMap<String, FragmentDefinition>, variables: HashMap<String, Option<KotlinAny>>, resolver_config: ResolverConfig) -> Self {
        Self { schema, document, operation, fragments, variables, resolver_config }
    }

    pub fn description(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 459").trim_indent() }
}

// Kotlin line 470
#[derive(Debug, Clone, PartialEq)]
pub struct SelectionSnapshot {
    pub type_: String,
    pub fields: Vec<SelectionFieldSnapshot>,
}

impl SelectionSnapshot {
    pub fn new(type_: String, fields: Vec<SelectionFieldSnapshot>) -> Self {
        Self { type_, fields }
    }

    pub fn with_canonical_typenames(&self) -> SelectionSnapshot { copy(self.fields.todo!("translate CallExpression at Kotlin line 477").todo!("translate CallExpression at Kotlin line 484")) }
}

// Kotlin line 488
#[derive(Debug, Clone, PartialEq)]
pub struct SelectionFieldSnapshot {
    pub type_condition: String,
    pub field_name: String,
    pub result_key: String,
    pub arguments: Option<HashMap<String, Option<KotlinAny>>>,
    pub children: Option<SelectionSnapshot>,
}

impl SelectionFieldSnapshot {
    pub fn new(type_condition: String, field_name: String, result_key: String, arguments: Option<HashMap<String, Option<KotlinAny>>>, children: Option<SelectionSnapshot>) -> Self {
        Self { type_condition, field_name, result_key, arguments, children }
    }
}

// Kotlin line 496
pub struct GeneratedDispatcherRegistry {
    pub resolver_config: ResolverConfig,
    field_boundaries: HashSet<Coordinate>,
    node_boundaries: HashSet<String>,
    field_dispatcher: Inferred,
    node_dispatcher: Inferred,
}

impl GeneratedDispatcherRegistry {
    pub fn new(resolver_config: ResolverConfig) -> Self {
        Self { resolver_config, field_boundaries: resolver_config.field_resolvers, node_boundaries: resolver_config.node_resolvers, field_dispatcher: mockk(), node_dispatcher: mockk() }
    }

    pub fn get_field_resolver_dispatcher(&self, type_name: String, field_name: String) -> Option<FieldResolverDispatcher> { self.field_dispatcher.todo!("translate CallExpression at Kotlin line 507") }

    pub fn get_node_resolver_dispatcher(&self, type_name: String) -> Option<NodeResolverDispatcher> { self.node_dispatcher.todo!("translate CallExpression at Kotlin line 509") }
}
