use apollo_compiler::ast::{FragmentDefinition, FragmentSpread, InlineFragment};
use apollo_compiler::Node;
use vd_shared_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};

use crate::ast_node::{parse_document, AstNode};
use crate::parsed_selections::FragmentDefinitions;
use crate::tests::schema;
use crate::viaduct_query_traverser::{traverse_query, FieldEnvironment, QueryVisitor};

/// Records every call. `/` marks leaving a node.
#[derive(Default)]
struct Log(Vec<String>);

fn describe(env: &FieldEnvironment) -> String {
    let parent = env.parent.map(|parent| format!(" in {}", parent.field.name)).unwrap_or_default();
    format!("{}.{}: {}{parent}", env.parent_type, env.field.name, env.field_definition.ty)
}

impl QueryVisitor for Log {
    fn enter_field(&mut self, env: &FieldEnvironment) -> Result<(), Throwable> {
        self.0.push(describe(env));
        Ok(())
    }
    fn leave_field(&mut self, env: &FieldEnvironment) -> Result<(), Throwable> {
        self.0.push(format!("/{}", env.field.name));
        Ok(())
    }
    fn enter_inline_fragment(&mut self, fragment: &Node<InlineFragment>) -> Result<(), Throwable> {
        self.0.push(format!("on {:?}", fragment.type_condition.as_deref().unwrap_or("")));
        Ok(())
    }
    fn leave_inline_fragment(&mut self, _: &Node<InlineFragment>) -> Result<(), Throwable> {
        self.0.push("/on".to_owned());
        Ok(())
    }
    fn enter_fragment_spread(&mut self, spread: &Node<FragmentSpread>) -> Result<(), Throwable> {
        self.0.push(format!("...{}", spread.fragment_name));
        Ok(())
    }
    fn leave_fragment_spread(&mut self, spread: &Node<FragmentSpread>) -> Result<(), Throwable> {
        self.0.push(format!("/...{}", spread.fragment_name));
        Ok(())
    }
    fn enter_fragment_definition(&mut self, fragment: &Node<FragmentDefinition>) -> Result<(), Throwable> {
        self.0.push(format!("fragment {}", fragment.name));
        Ok(())
    }
    fn leave_fragment_definition(&mut self, fragment: &Node<FragmentDefinition>) -> Result<(), Throwable> {
        self.0.push(format!("/fragment {}", fragment.name));
        Ok(())
    }
}

const SDL: &str = "
    type Query { foo: Foo bar: String nodes: [Node!]! either: Either }
    type Mutation { bar: String }
    interface Node { id: ID! }
    type Foo implements Node { id: ID! subFoo: String foo: Foo }
    type Baz implements Node { id: ID! }
    union Either = Foo | Baz
";

fn try_traverse(parent_type: &str, document: &str) -> Result<Vec<String>, Throwable> {
    let document = parse_document(document).unwrap();
    let fragments = FragmentDefinitions::of_document(&document);
    // The first definition only, as when an operation is executed.
    let root = AstNode::from(&document).children()[0];
    let mut log = Log::default();
    traverse_query(&schema(SDL), root, parent_type, &fragments, &mut log)?;
    Ok(log.0)
}

fn traverse(document: &str) -> Vec<String> {
    try_traverse("Query", document).unwrap()
}

#[test]
fn visits_fields_before_and_after_their_children() {
    assert_eq!(
        traverse("{ foo { subFoo } bar }"),
        ["Query.foo: Foo", "Foo.subFoo: String in foo", "/subFoo", "/foo", "Query.bar: String", "/bar"]
    );
    assert_eq!(try_traverse("Mutation", "mutation { bar }").unwrap(), ["Mutation.bar: String", "/bar"]);
}

#[test]
fn visits_inline_fragments() {
    assert_eq!(
        traverse("{ ... on Query { bar } ... { bar } }"),
        ["on \"Query\"", "Query.bar: String", "/bar", "/on", "on \"\"", "Query.bar: String", "/bar", "/on"]
    );
}

#[test]
fn follows_fragment_spreads_once() {
    assert_eq!(
        traverse("{ foo { ...F } ...Q ...Q } fragment F on Foo { subFoo ...F } fragment Q on Query { bar }"),
        [
            "Query.foo: Foo",
            "...F",
            "fragment F",
            "Foo.subFoo: String in foo",
            "/subFoo",
            "...F",
            "/...F",
            "/fragment F",
            "/...F",
            "/foo",
            "...Q",
            "fragment Q",
            "Query.bar: String",
            "/bar",
            "/fragment Q",
            "/...Q",
            "...Q",
            "/...Q",
        ]
    );
}

#[test]
fn visits_what_directives_would_leave_out() {
    assert_eq!(
        traverse("{ bar @skip(if: true) ... on Query @include(if: false) { bar } }"),
        ["Query.bar: String", "/bar", "on \"Query\"", "Query.bar: String", "/bar", "/on"]
    );
}

#[test]
fn works_for_abstract_types_and_introspection() {
    let fields = |document: &str| -> Vec<String> {
        traverse(document).into_iter().filter(|entry| entry.contains(':')).collect()
    };
    assert_eq!(
        fields("{ nodes { id ... on Foo { subFoo } } }"),
        ["Query.nodes: [Node!]!", "Node.id: ID! in nodes", "Foo.subFoo: String in nodes"]
    );
    assert_eq!(
        fields("{ either { __typename ... on Baz { id } } }"),
        ["Query.either: Either", "Either.__typename: String! in either", "Baz.id: ID! in either"]
    );
    assert_eq!(
        fields("{ __schema { types { name } } }"),
        ["Query.__schema: __Schema!", "__Schema.types: [__Type!]! in __schema", "__Type.name: String in types"]
    );
}

#[test]
fn can_start_at_a_field() {
    let document = parse_document("{ foo { id } }").unwrap();
    let field = &document.definitions[0].as_operation_definition().unwrap().selection_set[0];
    let root = &field.as_field().unwrap().selection_set[0];
    let mut log = Log::default();
    traverse_query(&schema(SDL), root, "Node", &Default::default(), &mut log).unwrap();
    assert_eq!(log.0, ["Node.id: ID!", "/id"]);
}

#[test]
fn fails_for_documents_that_do_not_fit_the_schema() {
    assert!(try_traverse("Nope", "{ bar }").unwrap_err().is::<IllegalArgumentException>());
    for document in ["{ nope }", "{ ...Missing }", "{ bar { deeper } }", "{ ... on Nope { x } }"] {
        assert!(try_traverse("Query", document).unwrap_err().is::<IllegalStateException>(), "{document}");
    }
}
