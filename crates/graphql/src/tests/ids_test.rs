use crate::graphql_schema::GraphQLSchema;
use crate::ids::{global_id_type_input, id_of_directive};
use crate::tests::schema_with_defaults;

fn test_schema() -> GraphQLSchema {
    schema_with_defaults(
        r#"
        type TestUser implements Node {
          id: ID!
          id2: ID!
          id3: [ID] @idOf(type: "TestUser")
          id4: [ID]
        }

        input InputWithGlobalIDs {
          id: ID!
          id2: ID! @idOf(type: "O1")
          id3: [ID] @idOf(type: "O1")
          ids: [[ID]!] @idOf(type: "O2")
        }

        type ObjectWithGlobalIds {
          # named "id" like a Node.id field, though the type does not implement Node
          id: ID!
          id1: ID @idOf(type: "TestUser")
        }
        "#,
    )
}

#[test]
fn id_of_directive_is_found_when_present() {
    let schema = test_schema();
    let fields = &schema.get_object("TestUser").unwrap().fields;
    assert_eq!(id_of_directive(&fields["id3"].directives).unwrap().name, "idOf");
    assert!(id_of_directive(&fields["id"].directives).is_none());
}

#[test]
fn input_fields_need_the_directive() {
    let schema = test_schema();
    let fields = &schema.get_input_object("InputWithGlobalIDs").unwrap().fields;
    assert_eq!(global_id_type_input(&fields["id2"]), "O1");
    assert_eq!(global_id_type_input(&fields["ids"]), "O2");
}

#[test]
#[should_panic(expected = "no @idOf directive")]
fn global_id_type_of_a_plain_input_field_panics() {
    let schema = test_schema();
    global_id_type_input(&schema.get_input_object("InputWithGlobalIDs").unwrap().fields["id"]);
}
