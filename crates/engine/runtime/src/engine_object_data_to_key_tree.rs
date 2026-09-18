// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/EngineObjectDataToKeyTree.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::node_engine_object_data::NodeEngineObjectData;
use vd_engine_api::resolution_policy::ResolutionPolicy;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use crate::has_resolver::HasResolver;
use crate::lazy_engine_object_data::LazyEngineObjectData;
use crate::key_tree::KeyTree;
use crate::key_tree::KeyTreeFilter;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 24
pub async fn to_key_tree(receiver: Option<EngineObjectData>, schema: GraphQLSchema, selections: KeyTree, filter: KeyTreeFilter, field_value_reader: MaterializedFieldValueReader, resolution_policy: ResolutionPolicy) -> KeyTree { EngineObjectDataKeyTreeBuilder::new(schema, filter, field_value_reader)::build(self, selections, true, resolution_policy)::to_key_tree()::without_empty_type_branches() }

// Kotlin line 50
pub struct EngineObjectDataKeyTreeBuilder {
    schema: GraphQLSchema,
    output_selection_set_filter: KeyTreeFilter,
    field_value_reader: MaterializedFieldValueReader,
}

impl EngineObjectDataKeyTreeBuilder {
    pub fn new(schema: GraphQLSchema, output_selection_set_filter: KeyTreeFilter, field_value_reader: MaterializedFieldValueReader) -> Self {
        Self { schema, output_selection_set_filter, field_value_reader }
    }

    pub async fn build(&self, data: Option<EngineObjectData>, selections: KeyTree, at_output_selection_set_root: bool, inherited_resolution_policy: ResolutionPolicy) -> ReturnedCoverage {
        let resolution_policy = if data == None || at_output_selection_set_root {
            inherited_resolution_policy;
        } else {
            self.field_value_reader.resolution_policy(data, inherited_resolution_policy);
        };
        if data == None {
            return ReturnedCoverage::absent(selections.within_output_selection_set(at_output_selection_set_root, resolution_policy));
        };
        let type_ = self.schema.get_object_type(data.type_.name).unwrap_or_else(|| return ReturnedCoverage::no_child_coverage);
        if !at_output_selection_set_root && inherited_resolution_policy == ResolutionPolicy::parent_managed && resolution_policy == ResolutionPolicy::standard {
            return ReturnedCoverage::observed(type_, HashMap::new());
        };
        if todo!("translate IsExpression at Kotlin line 73") {
            return build_node_reference(data, selections, at_output_selection_set_root, resolution_policy);
        };
        if todo!("translate IsExpression at Kotlin line 76") {
            return ReturnedCoverage::observed(type_, HashMap::new());
        };
        let selections_for_type = selections.fields_for(type_);
        let returned_field_names = data.fetch_selections().to_set();
        let returned_fields = HashMap::new();
        todo!("translate ForExpression at Kotlin line 85");
        return ReturnedCoverage::observed(type_, returned_fields);
    }

    fn selections_for_returned_field(&self, field_definition: GraphQLFieldDefinition, selections: HashMap<Key, KeyTree>) -> HashMap<Key, KeyTree> {
        let field_name = field_definition.name;
        let matching_selections = selections.todo!("translate CallExpression at Kotlin line 127");
        if matching_selections.is_empty() {
            return if field_definition.arguments.is_empty() {
                map_of(todo!("translate BinaryExpression at Kotlin line 131"));
            } else {
                HashMap::new();
            };
        };
        return matching_selections.todo!("translate CallExpression at Kotlin line 138").or_empty();
    }

    async fn build_value(&self, value: Option<KotlinAny>, selections: KeyTree, resolution_policy: ResolutionPolicy) -> ReturnedCoverage { todo!("translate WhenExpression at Kotlin line 148") }

    async fn build_iterable(&self, values: Vec<KotlinAny>, selections: KeyTree, resolution_policy: ResolutionPolicy) -> ReturnedCoverage {
        let mut coverage = ReturnedCoverage::absent(selections.within_output_selection_set(false, resolution_policy));
        todo!("translate NamedFunction at Kotlin line 167");
        visit(values);
        return coverage;
    }

    fn build_node_reference(&self, data: NodeEngineObjectData, selections: KeyTree, at_output_selection_set_root: bool, resolution_policy: ResolutionPolicy) -> ReturnedCoverage {
        let type_ = self.schema.get_object_type(data.type_.name).unwrap_or_else(|| return ReturnedCoverage::no_child_coverage);
        let id_definition = type_.get_field_definition("id".to_owned()).unwrap_or_else(|| return ReturnedCoverage::observed(type_, HashMap::new()));
        let returned_selections = selections_for_returned_field(id_definition, selections.fields_for(type_)).todo!("translate CallExpression at Kotlin line 199");
        return ReturnedCoverage::observed(type_, returned_selections.todo!("translate CallExpression at Kotlin line 202"));
    }

    fn coverage_filter(&self, resolution_policy: ResolutionPolicy) -> KeyTreeFilter { if resolution_policy == ResolutionPolicy::parent_managed { FieldOutputSelectionSetFilter::new(HasResolver::never) } else { self.output_selection_set_filter } }

    fn within_output_selection_set(&self, at_output_selection_set_root: bool, resolution_policy: ResolutionPolicy) -> KeyTree { todo!("translate CallExpression at Kotlin line 212").without_empty_type_branches() }

    fn fields_for(&self, type_: GraphQLObjectType) -> HashMap<Key, KeyTree> {
        let fields_by_type = keys_by_type();
        return fields_by_type[type_].unwrap_or_else(|| todo!("translate SafeQualifiedExpression at Kotlin line 223")).unwrap_or_else(|| HashMap::new());
    }
}

// Kotlin line 228
pub struct ReturnedCoverage {
    fields_by_type: HashMap<GraphQLObjectType, HashMap<Key, ReturnedCoverage>>,
    absent_selections: KeyTree,
    blocks_child_coverage: bool,
}

impl ReturnedCoverage {
    pub fn new(fields_by_type: HashMap<GraphQLObjectType, HashMap<Key, ReturnedCoverage>>, absent_selections: KeyTree, blocks_child_coverage: bool) -> Self {
        Self { fields_by_type, absent_selections, blocks_child_coverage }
    }

    pub fn merge(&self, other: ReturnedCoverage) -> ReturnedCoverage { merge(other, IdentityHashMap::new()) }

    fn merge(&self, other: ReturnedCoverage, memo: IdentityHashMap<ReturnedCoverage, IdentityHashMap<ReturnedCoverage, ReturnedCoverage>>) -> ReturnedCoverage {
        if todo!("translate BinaryExpression at Kotlin line 240") { return self };
        if self.blocks_child_coverage || other.blocks_child_coverage { return NoChildCoverage };
        let by_other = memo.todo!("translate CallExpression at Kotlin line 242");
        todo!("translate SafeQualifiedExpression at Kotlin line 243");
        let merged = self.fields_by_type.to_mutable_map();
        todo!("translate ForExpression at Kotlin line 245");
        return ReturnedCoverage::new(merged, self.absent_selections + other.absent_selections)::todo!("translate CallExpression at Kotlin line 253");
    }

    pub fn to_key_tree(&self) -> KeyTree { to_key_tree(IdentityHashMap::new()) }

    fn to_key_tree(&self, memo: IdentityHashMap<ReturnedCoverage, KeyTree>) -> KeyTree {
        todo!("translate SafeQualifiedExpression at Kotlin line 259");
        let fields = self.absent_selections.keys_by_type().to_mutable_map();
        self.fields_by_type.todo!("translate CallExpression at Kotlin line 261");
        return KeyTree::new(fields)::todo!("translate CallExpression at Kotlin line 262");
    }
}

pub struct ReturnedCoverage_Companion {
    pub no_child_coverage: Inferred,
}

impl ReturnedCoverage_Companion {
    pub fn new() -> Self {
        Self { no_child_coverage: ReturnedCoverage::new(true) }
    }

    pub fn absent(&self, selections: KeyTree) -> ReturnedCoverage { ReturnedCoverage::new(selections) }

    pub fn observed(&self, type_: GraphQLObjectType, fields: HashMap<Key, ReturnedCoverage>) -> ReturnedCoverage { ReturnedCoverage::new(map_of(todo!("translate BinaryExpression at Kotlin line 273"))) }
}
