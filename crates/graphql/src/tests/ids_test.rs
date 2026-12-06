use crate::graph_ql_schema::GraphQLSchema;
use crate::ids::{global_id_type, global_id_type_input, id_of_directive, is_global_id, is_global_id_input};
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
fn is_global_id_for_output_fields() {
    let schema = test_schema();
    let check = |type_name: &str, field: &str| {
        let parent = schema.get_object(type_name).unwrap();
        is_global_id(&parent.fields[field], parent)
    };
    assert!(check("TestUser", "id"), "the id of a Node");
    assert!(!check("TestUser", "id2"), "ID! without @idOf");
    assert!(check("TestUser", "id3"), "[ID] with @idOf");
    assert!(!check("TestUser", "id4"), "[ID] without @idOf");
    assert!(!check("ObjectWithGlobalIds", "id"), "not a Node");
}

#[test]
fn id_of_directive_is_found_when_present() {
    let schema = test_schema();
    let fields = &schema.get_object("TestUser").unwrap().fields;
    assert_eq!(id_of_directive(&fields["id3"].directives).unwrap().name, "idOf");
    assert!(id_of_directive(&fields["id"].directives).is_none());
}

#[test]
fn global_id_type_prefers_the_directive_over_the_parent() {
    let schema = test_schema();
    let user = schema.get_object("TestUser").unwrap();
    let object = schema.get_object("ObjectWithGlobalIds").unwrap();
    assert_eq!(global_id_type(&object.fields["id1"], object), "TestUser");
    assert_eq!(global_id_type(&user.fields["id"], user), "TestUser");
}

#[test]
fn input_fields_need_the_directive() {
    let schema = test_schema();
    let fields = &schema.get_input_object("InputWithGlobalIDs").unwrap().fields;
    assert!(!is_global_id_input(&fields["id"]));
    assert!(is_global_id_input(&fields["id2"]));
    assert!(is_global_id_input(&fields["ids"]));
    assert_eq!(global_id_type_input(&fields["id2"]), "O1");
    assert_eq!(global_id_type_input(&fields["ids"]), "O2");
}

#[test]
#[should_panic(expected = "no @idOf directive")]
fn global_id_type_of_a_plain_input_field_panics() {
    let schema = test_schema();
    global_id_type_input(&schema.get_input_object("InputWithGlobalIDs").unwrap().fields["id"]);
}
