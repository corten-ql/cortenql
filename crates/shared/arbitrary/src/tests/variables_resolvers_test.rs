// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/VariablesResolversTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;

// Kotlin line 22
pub struct VariablesResolversTest {
    schema: String,
    variable_def: Inferred,
}

impl VariablesResolversTest {
    pub fn new() -> Self {
        Self { schema: "extend type Query { x:Int }".to_owned().as_viaduct_schema, variable_def: VariableDefinition::new_variable_definition("var".to_owned(), TypeName::new("Int".to_owned()))::build() }
    }

    pub fn variables_resolver_gen_instrumented(&self) {
        let instr = VariablesResolver::factory::Instrumented::new();
        let cfg = Config::default + (todo!("translate BinaryExpression at Kotlin line 33")) + (todo!("translate BinaryExpression at Kotlin line 34"));
        let resolver = ViaductGenEnv::new(self.schema, cfg, random_source)::variables_resolver_gen::gen_(todo!("translate BinaryExpression at Kotlin line 37"), self.variable_def, false, 0);
        assert_eq!(todo!("translate BinaryExpression at Kotlin line 39"), instr.recorder.arg.tfc);
        assert_same(resolver, instr.resolver(todo!("translate BinaryExpression at Kotlin line 40"), self.variable_def.name));
        todo!("translate CallExpression at Kotlin line 43");
        assert!(todo!("translate IsExpression at Kotlin line 47"));
    }

    pub fn variables_resolver_gen_exercise_required_selections_weight(&self) { todo!("translate CallExpression at Kotlin line 52") }

    pub fn variables_resolver_gen_required_selection_set_weight(&self) { todo!("translate CallExpression at Kotlin line 71") }
}
