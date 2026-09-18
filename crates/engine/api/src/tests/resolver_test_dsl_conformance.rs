// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/api/testing/ResolverTestDslConformance.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct ResolverTestDslConformance {
    pub rejected_outputs: Vec<RejectedOutput>,
    pub rejected_declarations: Vec<(String, String)>,
    pub accepted_declarations: Vec<(String, String)>,
    pub rejected_checker_declarations: Vec<(String, String)>,
    pub accepted_checker_declarations: Vec<AcceptedCheckerDeclaration>,
}

impl ResolverTestDslConformance {
    pub fn new() -> Self {
        Self { rejected_outputs: vec![RejectedOutput::new("nonfinite float".to_owned(), "Float".to_owned(), "1.0e999d".to_owned(), "".to_owned(), "finite number".to_owned()), RejectedOutput::new("integer overflow".to_owned(), "Int".to_owned(), "2147483648L".to_owned(), "".to_owned(), "outside GraphQL Int range".to_owned()), RejectedOutput::new("unknown enum".to_owned(), "Kind".to_owned(), "'UNKNOWN'".to_owned(), "".to_owned(), "Kind".to_owned()), RejectedOutput::new("invalid list element".to_owned(), "[Int]".to_owned(), "[1, 'wrong']".to_owned(), "".to_owned(), "Query/value[1]".to_owned()), RejectedOutput::new("unknown object field".to_owned(), "Item".to_owned(), "{'x': 1, 'unexpected': 2}".to_owned(), "{ x }".to_owned(), "unexpected".to_owned()), RejectedOutput::new("argument-bearing output field".to_owned(), "Item".to_owned(), "{'x': 1, 'echo': 2}".to_owned(), "{ x }".to_owned(), "argument".to_owned()), RejectedOutput::new("missing abstract typename".to_owned(), "Value".to_owned(), "{'x': 1}".to_owned(), "{ x }".to_owned(), "__typename".to_owned()), RejectedOutput::new("impossible abstract typename".to_owned(), "Value".to_owned(), "{'__typename': 'Other', 'x': 1}".to_owned(), "{ x }".to_owned(), "not a possible".to_owned()), RejectedOutput::new("nonobject typename".to_owned(), "Value".to_owned(), "{'__typename': 'Kind'}".to_owned(), "{ x }".to_owned(), "__typename".to_owned())], rejected_declarations: vec![todo!("translate BinaryExpression at Kotlin line 34"), todo!("translate BinaryExpression at Kotlin line 35"), todo!("translate BinaryExpression at Kotlin line 36"), todo!("translate BinaryExpression at Kotlin line 37"), todo!("translate BinaryExpression at Kotlin line 38"), todo!("translate BinaryExpression at Kotlin line 42"), todo!("translate BinaryExpression at Kotlin line 43"), todo!("translate BinaryExpression at Kotlin line 47")], accepted_declarations: vec![todo!("translate BinaryExpression at Kotlin line 51"), todo!("translate BinaryExpression at Kotlin line 52"), todo!("translate BinaryExpression at Kotlin line 53"), todo!("translate BinaryExpression at Kotlin line 54")], rejected_checker_declarations: vec![todo!("translate BinaryExpression at Kotlin line 64"), todo!("translate BinaryExpression at Kotlin line 65"), todo!("translate BinaryExpression at Kotlin line 66"), todo!("translate BinaryExpression at Kotlin line 67"), todo!("translate BinaryExpression at Kotlin line 70"), todo!("translate BinaryExpression at Kotlin line 71")], accepted_checker_declarations: vec![AcceptedCheckerDeclaration::new("inferred checker argument".to_owned(), checker_declaration("".to_owned(), "inputs.first.queryValue.echo == v ? allow : deny".to_owned())), AcceptedCheckerDeclaration::new("explicit checker source overrides argument inference".to_owned(), checker_declaration("variables: [{name: \"v\", fromObjectField: [\"seed\"]}]".to_owned(), "inputs.first.queryValue.echo == 3 ? allow : deny".to_owned())), AcceptedCheckerDeclaration::new("renamed nested checker argument".to_owned(), checker_declaration("variables: [{name: \"v\", fromArgument: [\"input\", \"nested\"]}]".to_owned(), "checked(input: Input)".to_owned(), "inputs.first.queryValue.echo == 5 ? allow : deny".to_owned()), "{ checked(input: {nested: 5}) }".to_owned()), AcceptedCheckerDeclaration::new("checker pairs reuse provider names independently".to_owned(), checker_declaration("vars: {names: [\"v\"], script: \"{'v': 2}\"}".to_owned(), "checked".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 93"), "inputs.first.queryValue.echo == 2 && inputs.second.queryValue.echo == 3 ? allow : deny".to_owned()), "{ checked }".to_owned())] }
    }

    fn checker_declaration(&self, variables: String, field: String, second_input: String, script: String, type_checker: bool) -> String {
        let checker = todo!("translate StringTemplateExpression at Kotlin line 107");
        return todo!("translate StringTemplateExpression at Kotlin line 108").trim_indent();
    }

    fn declaration(&self, variables: String, field: String) -> String { todo!("translate StringTemplateExpression at Kotlin line 123").trim_indent() }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolverTestDslConformance_RejectedOutput {
    pub name: String,
    pub type_: String,
    pub script: String,
    pub selection: String,
    pub diagnostic: String,
    pub schema_sdl: String,
    pub query: String,
}

impl ResolverTestDslConformance_RejectedOutput {
    pub fn new(name: String, type_: String, script: String, selection: String, diagnostic: String) -> Self {
        Self { name, type_, script, selection, diagnostic, schema_sdl: todo!("translate StringTemplateExpression at Kotlin line 11").trim_indent(), query: format!("{ value {} }", selection) }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolverTestDslConformance_AcceptedCheckerDeclaration {
    pub name: String,
    pub schema_sdl: String,
    pub query: String,
}

impl ResolverTestDslConformance_AcceptedCheckerDeclaration {
    pub fn new(name: String, schema_sdl: String, query: String) -> Self {
        Self { name, schema_sdl, query }
    }
}
