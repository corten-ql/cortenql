// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/ResolverSelectionProjectorTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolver_metadata::ResolverType;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::selections_parser::SelectionsParser;
use crate::engine_selection_set_impl::EngineSelectionSetImpl;

// Kotlin line 15
pub struct ResolverSelectionProjectorTest {
    schema: Inferred,
}

impl ResolverSelectionProjectorTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 17").trim_indent()) }
    }

    pub fn projection_retains_embedded_fields_and_stops_before_field_and_node_boundaries(&self) {
        let dispatcher_registry = FakeDispatcherRegistry::new(set_of(todo!("translate BinaryExpression at Kotlin line 65"), todo!("translate BinaryExpression at Kotlin line 65")), set_of("User".to_owned()));
        let projected = project(todo!("translate StringTemplateExpression at Kotlin line 69").trim_indent(), dispatcher_registry);
        assert_eq!(vec!["title".to_owned(), "address".to_owned(), "metadata".to_owned(), "contact".to_owned()], projected.selections().todo!("translate CallExpression at Kotlin line 86"));
        assert!(projected.selection_set_for_field("Listing".to_owned(), "address".to_owned()).contains_field("Address".to_owned(), "city".to_owned()));
        let metadata = projected.selection_set_for_field("Listing".to_owned(), "metadata".to_owned());
        assert_eq!(vec!["__typename".to_owned()], metadata.selections().todo!("translate CallExpression at Kotlin line 91"));
        let contact = projected.selection_set_for_field("Listing".to_owned(), "contact".to_owned());
        assert_eq!(vec!["label".to_owned(), "hours".to_owned()], contact.selection_set_for_type("LocalContact".to_owned()).selections().todo!("translate CallExpression at Kotlin line 96"));
        assert!(contact.selection_set_for_type("User".to_owned()).is_empty());
    }

    pub fn abstract_field_is_omitted_when_every_concrete_type_is_a_node_boundary(&self) {
        let projected = project("contact { label }".to_owned(), FakeDispatcherRegistry::new(set_of("User".to_owned(), "LocalContact".to_owned(), "OtherContact".to_owned())));
        assert_false(projected.contains_field("Listing".to_owned(), "contact".to_owned()));
    }

    pub fn abstract_projection_does_not_add_unrequested_concrete_branches(&self) {
        let projected = project("contact { ... on LocalContact { hours } }".to_owned(), FakeDispatcherRegistry::new(set_of("User".to_owned())));
        let contact = projected.selection_set_for_field("Listing".to_owned(), "contact".to_owned());
        assert_eq!(vec!["hours".to_owned()], contact.selection_set_for_type("LocalContact".to_owned()).selections().todo!("translate CallExpression at Kotlin line 121"));
        assert!(contact.selection_set_for_type("OtherContact".to_owned()).is_empty());
    }

    pub fn abstract_root_omits_node_owned_concrete_types(&self) {
        let projected = project(todo!("translate StringTemplateExpression at Kotlin line 129").trim_indent(), FakeDispatcherRegistry::new(set_of("User".to_owned())), "Contact".to_owned());
        assert!(projected.selection_set_for_type("User".to_owned()).is_empty());
        assert_eq!(vec!["label".to_owned(), "hours".to_owned()], projected.selection_set_for_type("LocalContact".to_owned()).selections().todo!("translate CallExpression at Kotlin line 141"));
    }

    pub fn abstract_projection_checks_field_boundary_on_concrete_parent_type(&self) {
        let projected = project("label".to_owned(), FakeDispatcherRegistry::new(set_of(todo!("translate BinaryExpression at Kotlin line 149"))), "Contact".to_owned());
        assert!(projected.selection_set_for_type("User".to_owned()).contains_field("User".to_owned(), "label".to_owned()));
        assert_false(projected.selection_set_for_type("LocalContact".to_owned()).contains_field("LocalContact".to_owned(), "label".to_owned()));
        assert!(projected.selection_set_for_type("LocalContact".to_owned()).contains_field("LocalContact".to_owned(), "__typename".to_owned()));
    }

    pub fn abstract_field_retains_typename_when_runtime_directives_remove_every_child(&self) {
        let projected = project(format!("contact { label @skip(if: \{}) }", skip_label), FakeDispatcherRegistry::new(set_of("User".to_owned())), map_of(todo!("translate BinaryExpression at Kotlin line 163")));
        let contact = projected.selection_set_for_field("Listing".to_owned(), "contact".to_owned());
        assert!(projected.contains_field("Listing".to_owned(), "contact".to_owned()));
        assert!(contact.selection_set_for_type("User".to_owned()).is_empty());
        assert!(contact.selection_set_for_type("LocalContact".to_owned()).contains_field("LocalContact".to_owned(), "__typename".to_owned()));
        assert!(contact.selection_set_for_type("OtherContact".to_owned()).contains_field("OtherContact".to_owned(), "__typename".to_owned()));
    }

    pub fn conditional_exclusions_preserve_accumulated_abstract_constraints(&self) {
        let projected = project(todo!("translate StringTemplateExpression at Kotlin line 176").trim_indent(), DispatcherRegistry::empty);
        let contact = projected.selection_set_for_field("Listing".to_owned(), "contact".to_owned());
        assert!(contact.selection_set_for_type("LocalContact".to_owned()).contains_field("LocalContact".to_owned(), "__typename".to_owned()));
        assert!(contact.selection_set_for_type("OtherContact".to_owned()).is_empty());
    }

    pub fn node_root_remains_owned_while_field_root_stops_at_the_same_node_boundary(&self) {
        let dispatcher_registry = FakeDispatcherRegistry::new(set_of("User".to_owned()));
        let field_projection = project("id name".to_owned(), dispatcher_registry, "User".to_owned());
        let node_projection = project("id name".to_owned(), dispatcher_registry, "User".to_owned(), ResolverType::node);
        assert!(field_projection.is_empty());
        assert_eq!(vec!["name".to_owned()], node_projection.selections().todo!("translate CallExpression at Kotlin line 210"));
    }

    pub fn projection_preserves_executable_field_metadata_and_source_order(&self) {
        let retained = project(todo!("translate StringTemplateExpression at Kotlin line 216").trim_indent(), FakeDispatcherRegistry::new());
        let root_field = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 224")).selections.single().field;
        let children = retained.selection_set_for_selection("Listing".to_owned(), "selected".to_owned());
        assert_eq!("selected".to_owned(), root_field.alias);
        assert_eq!(vec!["include".to_owned()], root_field.directives.todo!("translate CallExpression at Kotlin line 228"));
        assert_eq!(vec!["first".to_owned(), "last".to_owned()], children.selections().todo!("translate CallExpression at Kotlin line 229"));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 231")), children.arguments_of_selection("Address".to_owned(), "first".to_owned()));
    }

    pub fn field_boundary_avoids_node_classification_and_abstract_classification_is_cached(&self) {
        let dispatcher_registry = FakeDispatcherRegistry::new(set_of(todo!("translate BinaryExpression at Kotlin line 239")), set_of("User".to_owned()));
        let projector = ResolverSelectionProjector::new(self.schema, dispatcher_registry);
        projector.project(selection_set("host { name }".to_owned()), ResolverType::field);
        assert_false(todo!("translate BinaryExpression at Kotlin line 245"));
        projector.project(selection_set("contact { label }".to_owned()), ResolverType::field);
        projector.project(selection_set("contact { label }".to_owned()), ResolverType::field);
        assert_eq!(1, dispatcher_registry.checked_types.todo!("translate CallExpression at Kotlin line 250"));
        assert_eq!(1, dispatcher_registry.checked_types.todo!("translate CallExpression at Kotlin line 251"));
    }

    fn project(&self, selections: String, dispatcher_registry: DispatcherRegistry, type_name: String, resolver_type: ResolverType, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet { ResolverSelectionProjector::new(self.schema, dispatcher_registry)::project(selection_set(selections, type_name, variables), resolver_type) }

    fn selection_set(&self, selections: String, type_name: String, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSetImpl { EngineSelectionSetImpl::create(SelectionsParser::parse(type_name, selections), variables, self.schema) }
}

pub struct ResolverSelectionProjectorTest_FakeDispatcherRegistry {
    field_boundaries: HashSet<Coordinate>,
    node_boundaries: HashSet<String>,
    pub checked_types: Inferred,
    field_dispatcher: Inferred,
    node_dispatcher: Inferred,
}

impl ResolverSelectionProjectorTest_FakeDispatcherRegistry {
    pub fn new(field_boundaries: HashSet<Coordinate>, node_boundaries: HashSet<String>) -> Self {
        Self { field_boundaries, node_boundaries, checked_types: vec![], field_dispatcher: mockk(), node_dispatcher: mockk() }
    }

    pub fn get_field_resolver_dispatcher(&self, type_name: String, field_name: String) -> Option<FieldResolverDispatcher> { self.field_dispatcher.todo!("translate CallExpression at Kotlin line 286") }

    pub fn get_node_resolver_dispatcher(&self, type_name: String) -> Option<NodeResolverDispatcher> {
        self.checked_types += type_name;
        return self.node_dispatcher.todo!("translate CallExpression at Kotlin line 290");
    }
}
