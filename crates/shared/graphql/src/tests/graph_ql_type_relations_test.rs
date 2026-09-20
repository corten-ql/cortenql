use vd_shared_errors::throwable::IllegalArgumentException;

use crate::graph_ql_type_relations::{GraphQLTypeRelation, GraphQLTypeRelations};
use crate::tests::schema;

struct Fixture(GraphQLTypeRelations);

impl Fixture {
    fn new(sdl: &str) -> Self {
        Self(GraphQLTypeRelations::new(&schema(&format!("type Query {{ placeholder: Int }} {sdl}"))))
    }

    fn relation(&self, a: &str, b: &str) -> GraphQLTypeRelation {
        self.0.relation_unwrapped(a, b).unwrap()
    }

    fn is_spreadable(&self, a: &str, b: &str) -> bool {
        let spreadable = self.0.is_spreadable(a, b).unwrap();
        assert_eq!(self.0.spreadable_types(a).unwrap().contains(b), spreadable);
        spreadable
    }

    fn assert_mutually_spreadable(&self, types: &[&str]) {
        for a in types {
            for b in types {
                assert!(self.is_spreadable(a, b), "{a} -> {b}");
            }
        }
    }

    /// Each type is wider than all that follow it.
    fn assert_narrowing_sequence(&self, types: &[&str]) {
        for (i, a) in types.iter().enumerate() {
            for (j, b) in types.iter().enumerate() {
                let expected = match i.cmp(&j) {
                    std::cmp::Ordering::Less => GraphQLTypeRelation::WiderThan,
                    std::cmp::Ordering::Equal => GraphQLTypeRelation::Same,
                    std::cmp::Ordering::Greater => GraphQLTypeRelation::NarrowerThan,
                };
                assert_eq!(self.relation(a, b), expected, "{a} {b}");
            }
        }
    }

    fn assert_all_pairs(&self, types: &[&str], expected: GraphQLTypeRelation) {
        for a in types {
            for b in types.iter().filter(|b| *b != a) {
                assert_eq!(self.relation(a, b), expected, "{a} {b}");
                assert_eq!(self.is_spreadable(a, b), expected != GraphQLTypeRelation::None);
            }
        }
    }

    fn possible(&self, type_name: &str) -> Vec<String> {
        let types = self.0.possible_object_types(type_name).unwrap();
        let mut names: Vec<String> = types.iter().map(|name| name.to_string()).collect();
        names.sort();
        names
    }
}

#[test]
fn identity() {
    let f = Fixture::new("type Object { x: Int } union Union = Object interface Interface { id: ID! }");
    for name in ["Object", "Union", "Interface"] {
        assert!(f.is_spreadable(name, name));
        assert_eq!(f.relation(name, name), GraphQLTypeRelation::Same);
    }
}

#[test]
fn unrelated_types() {
    let f = Fixture::new(
        "type Foo { id: ID! } type Bar { id: ID! } interface Interface { id: ID! }
         type Baz { placeholder: ID! } union Union = Baz",
    );
    f.assert_all_pairs(&["Foo", "Bar", "Interface", "Union"], GraphQLTypeRelation::None);
}

#[test]
fn interface_coparents() {
    let f = Fixture::new(
        "interface Int1 { id: ID! } interface Int2 { id: ID! } interface Int3 { id: ID! }
         type Object implements Int1 & Int2 & Int3 { id: ID! }",
    );
    f.assert_all_pairs(&["Int1", "Int2", "Int3"], GraphQLTypeRelation::Coparent);
    f.assert_mutually_spreadable(&["Int1", "Object"]);
}

#[test]
fn interface_chain() {
    let f = Fixture::new(
        "interface Int1 { id: ID! } interface Int2 implements Int1 { id: ID! }
         interface Int3 implements Int1 & Int2 { id: ID! }
         type Object implements Int1 & Int2 & Int3 { id: ID! }",
    );
    f.assert_mutually_spreadable(&["Int1", "Int2", "Int3", "Object"]);
    f.assert_narrowing_sequence(&["Int1", "Int2", "Int3", "Object"]);
}

#[test]
fn union_coparents() {
    let f = Fixture::new(
        "type Object implements Interface { id: ID! } union Union1 = Object union Union2 = Object
         interface Interface { id: ID! }",
    );
    f.assert_mutually_spreadable(&["Object", "Union1", "Union2", "Interface"]);
    f.assert_all_pairs(&["Union1", "Union2", "Interface"], GraphQLTypeRelation::Coparent);
}

#[test]
fn union_members() {
    let f = Fixture::new(
        "interface Interface { id: ID } type Foo implements Interface { id: ID }
         type Bar implements Interface { id: ID } union FooOrBar = Foo | Bar",
    );
    for member in ["Foo", "Bar"] {
        f.assert_narrowing_sequence(&["FooOrBar", member]);
        f.assert_mutually_spreadable(&[member, "FooOrBar", "Interface"]);
    }
    f.assert_all_pairs(&["Foo", "Bar"], GraphQLTypeRelation::None);
}

#[test]
fn interfaces_without_an_object_are_related_but_not_spreadable() {
    let f = Fixture::new("interface A { x: Int } interface B implements A { x: Int }");
    f.assert_narrowing_sequence(&["A", "B"]);
    assert!(!f.is_spreadable("A", "B"));
    assert!(!f.is_spreadable("B", "A"));
}

#[test]
fn fails_for_types_that_are_not_in_the_schema() {
    let relations = Fixture::new("type Foo { id: ID! }").0;
    let errors = [
        relations.relation_unwrapped("Foo", "Other").unwrap_err(),
        relations.relation_unwrapped("Other", "Foo").unwrap_err(),
        relations.is_spreadable("Foo", "Other").unwrap_err(),
        relations.spreadable_types("Other").unwrap_err(),
    ];
    assert!(errors.iter().all(|error| error.is::<IllegalArgumentException>()));
    assert_eq!(relations.relation("Int", "Foo").unwrap(), GraphQLTypeRelation::None);
    assert_eq!(relations.relation("Int", "Int").unwrap(), GraphQLTypeRelation::Same);
}

#[test]
fn possible_object_types() {
    let f = Fixture::new(
        "interface Interface { id: ID } interface Mid implements Interface { id: ID, x: Int }
         type Foo implements Interface { id: ID } type Bar implements Mid & Interface { id: ID, x: Int }
         type Baz { y: Int } union Union = Bar | Baz",
    );
    assert_eq!(f.possible("Interface"), ["Bar", "Foo"]);
    assert_eq!(f.possible("Mid"), ["Bar"]);
    assert_eq!(f.possible("Foo"), ["Foo"]);
    assert_eq!(f.possible("Union"), ["Bar", "Baz"]);
}

#[test]
fn ignores_viaduct_ignore_members() {
    let f = Fixture::new("type VIADUCT_IGNORE { x: Int } union Union = VIADUCT_IGNORE");
    assert!(f.possible("Union").is_empty());
}
