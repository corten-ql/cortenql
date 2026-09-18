// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/AppliedDirectiveTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_utils::h_map::HMap;

// Kotlin line 7
pub struct AppliedDirectiveTest {

}

impl AppliedDirectiveTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn applied_directive_smoke_test(&self) {
        let args: HashMap<String, Literal> = map_of(todo!("translate BinaryExpression at Kotlin line 11"), todo!("translate BinaryExpression at Kotlin line 12"));
        let mock_directive = MockDirective::new("name".to_owned());
        let applied_directive = ViaductSchema::applied_directive::of(mock_directive, args);
        assert_eq!(applied_directive.name, "name".to_owned());
        assert_eq!(applied_directive.directive, mock_directive);
        assert_eq!(applied_directive.arguments.entries, args.entries);
    }
}

pub struct AppliedDirectiveTest_MockDirective {
    pub name: String,
    pub containing_schema: ViaductSchema,
    pub args: Vec<DirectiveArg>,
    pub is_repeatable: bool,
    pub allowed_locations: HashSet<Location>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub source_location: Option<SourceLocation>,
    pub description: Option<String>,
    pub holder: HMap,
}

impl AppliedDirectiveTest_MockDirective {
    pub fn new(name: String) -> Self {
        Self { name, containing_schema: ViaductSchema::empty, args: vec![], is_repeatable: false, allowed_locations: HashSet::new(), applied_directives: vec![], source_location: None, description: None, holder: HMap::singleton(None) }
    }

    pub fn describe(&self) -> String { format!("MockDirective<{}>", self.name) }
}
