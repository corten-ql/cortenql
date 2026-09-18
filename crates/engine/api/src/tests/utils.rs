// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/select/utils.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 9
pub fn assert_nodes_equal(expected: Option<Node<KotlinAny>>, actual: Option<Node<KotlinAny>>) {
    assert_eq!(AstPrinter::print_ast_compact(expected), AstPrinter::print_ast_compact(actual));
}

// Kotlin line 16
pub fn assert_parsed_selections_equal(expected: ParsedSelections, actual: Option<ParsedSelections>) {
    assert_eq!(expected.type_name, todo!("translate SafeQualifiedExpression at Kotlin line 20"));
    assert_nodes_equal(expected.selections, todo!("translate SafeQualifiedExpression at Kotlin line 21"));
    assert_eq!(expected.fragment_map.keys, todo!("translate SafeQualifiedExpression at Kotlin line 22"));
    expected.fragment_map.todo!("translate CallExpression at Kotlin line 23");
}

// Kotlin line 29
pub fn render(receiver: Document) -> String { AstPrinter::print_ast_compact(self) }
