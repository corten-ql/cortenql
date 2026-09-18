// Draft only. Source core/engine/runtime/src/jmh/kotlin/viaduct/engine/runtime/execution/QueryPlanBenchmark.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::selections_parser::SelectionsParser;
use crate::required_selection_set_registry::RequiredSelectionSetRegistry;
use crate::tests::schema_utils::create_schema;

// Kotlin line 25
pub struct QueryPlanBenchmark {
    simple: Fixture,
    many_fragments1: Fixture,
    extra_large1: Fixture,
    extra_large2: Fixture,
    extra_large3: Fixture,
}

impl QueryPlanBenchmark {
    pub fn new() -> Self {
        Self { simple: todo!("derive property at Kotlin line 123"), many_fragments1: todo!("derive property at Kotlin line 124"), extra_large1: todo!("derive property at Kotlin line 125"), extra_large2: todo!("derive property at Kotlin line 126"), extra_large3: todo!("derive property at Kotlin line 127") }
    }

    pub fn setup(&self) {
        self.simple = Fixture::new(TestData::new("type Query { simpleField: String }".to_owned(), "query SimpleQuery { simpleField } ".to_owned()));
        self.many_fragments1 = Fixture::new(TestData::load_from_resources("many-fragments-1".to_owned()));
        self.extra_large1 = Fixture::new(TestData::load_from_resources("extra-large-1".to_owned()));
        self.extra_large2 = Fixture::new(TestData::load_from_resources("extra-large-2".to_owned()));
        self.extra_large3 = Fixture::new(TestData::load_from_resources("extra-large-3".to_owned()));
    }

    pub fn simple(&self, blackhole: Blackhole) {
        let plan = self.simple.to_query_plan();
        blackhole.consume(plan);
    }

    pub fn many_fragments1(&self, blackhole: Blackhole) {
        let plan = self.many_fragments1.to_query_plan();
        blackhole.consume(plan);
    }

    pub fn extra_large1(&self, blackhole: Blackhole) {
        let plan = self.extra_large1.to_query_plan();
        blackhole.consume(plan);
    }

    pub fn extra_large2(&self, blackhole: Blackhole) {
        let plan = self.extra_large2.to_query_plan();
        blackhole.consume(plan);
    }

    pub fn extra_large3(&self, blackhole: Blackhole) {
        let plan = self.extra_large3.to_query_plan();
        blackhole.consume(plan);
    }

    pub fn wide_rss_children(&self, state: WideRssFixture, blackhole: Blackhole) {
        blackhole.consume(state.to_query_plan());
    }

    pub fn deep_rss_children(&self, state: DeepRssFixture, blackhole: Blackhole) {
        blackhole.consume(state.to_query_plan());
    }

    pub fn chained_rss_children(&self, state: ChainedRssFixture, blackhole: Blackhole) {
        blackhole.consume(state.to_query_plan());
    }

    pub fn wide_abstract_type_checker_children(&self, state: WideAbstractTypeFixture, blackhole: Blackhole) {
        blackhole.consume(state.to_query_plan());
    }
}

pub struct QueryPlanBenchmark_Fixture {
    pub data: TestData,
    pub registry: RequiredSelectionSetRegistry,
    pub schema: Inferred,
    pub document: Inferred,
    pub parameters: Inferred,
}

impl QueryPlanBenchmark_Fixture {
    pub fn new(data: TestData, registry: RequiredSelectionSetRegistry) -> Self {
        Self { data, registry, schema: create_schema(data.sdl), document: parse_document(data.query), parameters: QueryPlan::Parameters::new(data.query, self.schema, registry) }
    }

    pub fn to_query_plan(&self) -> QueryPlan { todo!("translate CallExpression at Kotlin line 47") }
}

pub struct QueryPlanBenchmark_WideRssFixture {
    pub logical_selection_count: i32,
    fixture: Fixture,
}

impl QueryPlanBenchmark_WideRssFixture {
    pub fn new() -> Self {
        Self { logical_selection_count: 0, fixture: todo!("derive property at Kotlin line 58") }
    }

    pub fn setup(&self) {
        self.fixture = create_wide_rss_fixture(self.logical_selection_count);
    }

    pub fn to_query_plan(&self) -> QueryPlan { self.fixture.to_query_plan() }
}

pub struct QueryPlanBenchmark_DeepRssFixture {
    pub logical_selection_count: i32,
    fixture: Fixture,
}

impl QueryPlanBenchmark_DeepRssFixture {
    pub fn new() -> Self {
        Self { logical_selection_count: 0, fixture: todo!("derive property at Kotlin line 74") }
    }

    pub fn setup(&self) {
        self.fixture = create_deep_rss_fixture(self.logical_selection_count);
    }

    pub fn to_query_plan(&self) -> QueryPlan { self.fixture.to_query_plan() }
}

pub struct QueryPlanBenchmark_ChainedRssFixture {
    pub logical_selection_count: i32,
    fixture: Fixture,
}

impl QueryPlanBenchmark_ChainedRssFixture {
    pub fn new() -> Self {
        Self { logical_selection_count: 0, fixture: todo!("derive property at Kotlin line 90") }
    }

    pub fn setup(&self) {
        self.fixture = create_chained_rss_fixture(self.logical_selection_count);
    }

    pub fn to_query_plan(&self) -> QueryPlan { self.fixture.to_query_plan() }
}

pub struct QueryPlanBenchmark_WideAbstractTypeFixture {
    pub abstract_type_width: i32,
    pub selected_field_count: i32,
    fixture: Fixture,
}

impl QueryPlanBenchmark_WideAbstractTypeFixture {
    pub fn new() -> Self {
        Self { abstract_type_width: 0, selected_field_count: 0, fixture: todo!("derive property at Kotlin line 110") }
    }

    pub fn setup(&self) {
        self.fixture = create_wide_abstract_type_fixture(self.abstract_type_width, self.selected_field_count);
    }

    pub fn to_query_plan(&self) -> QueryPlan { self.fixture.to_query_plan() }
}

pub struct QueryPlanBenchmark_Companion {
    wide_abstract_type_name: String,
}

impl QueryPlanBenchmark_Companion {
    pub fn new() -> Self {
        Self { wide_abstract_type_name: "WideAbstractType".to_owned() }
    }

    pub fn create_wide_rss_fixture(&self, logical_selection_count: i32) -> Fixture {
        todo!("translate CallExpression at Kotlin line 223");
        todo!("translate CallExpression at Kotlin line 226");
        let field_count = logical_selection_count / 2;
        let fields = (0 .. field_count).todo!("translate CallExpression at Kotlin line 232");
        let rss_fields = (0 .. field_count).todo!("translate CallExpression at Kotlin line 233");
        let sdl = todo!("translate CallExpression at Kotlin line 234");
        let query = fields.join_to_string("\n  ".to_owned(), "query WideRssChildren {\n  ".to_owned(), "\n}".to_owned());
        let field_resolver_entries = fields.zip(rss_fields).todo!("translate CallExpression at Kotlin line 247");
        return Fixture::new(TestData::new(sdl, query), StaticRequiredSelectionSetRegistry::new(field_resolver_entries));
    }

    pub fn create_deep_rss_fixture(&self, logical_selection_count: i32) -> Fixture {
        todo!("translate CallExpression at Kotlin line 258");
        todo!("translate CallExpression at Kotlin line 261");
        let child_depth = (logical_selection_count / 2) - 1;
        let sdl = todo!("translate CallExpression at Kotlin line 268");
        let query = todo!("translate StringTemplateExpression at Kotlin line 285");
        let field_resolver_entries = todo!("translate CallExpression at Kotlin line 286");
        return Fixture::new(TestData::new(sdl, query), StaticRequiredSelectionSetRegistry::new(field_resolver_entries));
    }

    pub fn create_wide_abstract_type_fixture(&self, abstract_type_width: i32, selected_field_count: i32) -> Fixture {
        todo!("translate CallExpression at Kotlin line 302");
        todo!("translate CallExpression at Kotlin line 305");
        let object_type_names = (0 .. abstract_type_width).todo!("translate CallExpression at Kotlin line 309");
        let field_names = (0 .. selected_field_count).todo!("translate CallExpression at Kotlin line 310");
        let sdl = todo!("translate CallExpression at Kotlin line 311");
        let query = field_names.todo!("translate CallExpression at Kotlin line 324");
        let type_checker_entries = object_type_names.todo!("translate CallExpression at Kotlin line 331");
        return Fixture::new(TestData::new(sdl, query), StaticRequiredSelectionSetRegistry::new(HashMap::new(), type_checker_entries, true));
    }

    pub fn create_chained_rss_fixture(&self, logical_selection_count: i32) -> Fixture {
        todo!("translate CallExpression at Kotlin line 346");
        let fields = (0 .. logical_selection_count).todo!("translate CallExpression at Kotlin line 352");
        let sdl = todo!("translate CallExpression at Kotlin line 353");
        let query = "query ChainedRssChildren {\n  field0\n}".to_owned();
        let field_resolver_entries = todo!("translate CallExpression at Kotlin line 359");
        return Fixture::new(TestData::new(sdl, query), StaticRequiredSelectionSetRegistry::new(field_resolver_entries));
    }

    fn nested_child_selection(&self, depth: i32, indent: i32) -> String {
        let spaces = " ".to_owned().repeat(indent);
        return if depth == 0 {
            format!("{}leaf", spaces);
        } else {
            todo!("translate StringTemplateExpression at Kotlin line 382").trim_margin();
        };
    }

    fn required_selection_set(&self, type_name: String, selections: String, for_checker: bool) -> RequiredSelectionSet { RequiredSelectionSet::new(SelectionsParser::parse(type_name, selections), vec![], for_checker) }
}

pub struct QueryPlanBenchmark_StaticRequiredSelectionSetRegistry {
    field_resolver_entries: HashMap<(String, String), Vec<RequiredSelectionSet>>,
    type_checker_entries: HashMap<String, Vec<RequiredSelectionSet>>,
    allocate_type_checker_lists_on_lookup: bool,
}

impl QueryPlanBenchmark_StaticRequiredSelectionSetRegistry {
    pub fn new(field_resolver_entries: HashMap<(String, String), Vec<RequiredSelectionSet>>, type_checker_entries: HashMap<String, Vec<RequiredSelectionSet>>, allocate_type_checker_lists_on_lookup: bool) -> Self {
        Self { field_resolver_entries, type_checker_entries, allocate_type_checker_lists_on_lookup }
    }

    pub fn get_field_resolver_required_selection_sets(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet> { self.field_resolver_entries[todo!("translate BinaryExpression at Kotlin line 410")].unwrap_or_else(|| vec![]) }

    pub fn get_field_checker_required_selection_sets(&self, type_name: String, field_name: String) -> Vec<RequiredSelectionSet> { vec![] }

    pub fn get_type_checker_required_selection_sets(&self, type_name: String) -> Vec<RequiredSelectionSet> {
        let entries = self.type_checker_entries[type_name].unwrap_or_else(|| return vec![]);
        if !self.allocate_type_checker_lists_on_lookup {
            return entries;
        };
        return todo!("translate CallExpression at Kotlin line 422");
    }
}
