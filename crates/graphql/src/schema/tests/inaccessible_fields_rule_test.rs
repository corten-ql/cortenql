use super::validate;
use crate::schema::validation::inaccessible_fields_rule::InaccessibleFieldsRule;

fn check(sdl: &str, expected: &[(&str, &str)]) {
    let schema = super::schema(&format!("directive @inaccessible on FIELD_DEFINITION {sdl}"));
    let errors = validate(InaccessibleFieldsRule, &schema);
    let errors: Vec<_> = errors.iter().map(|error| (error.code, error.message.as_str())).collect();
    assert_eq!(errors, expected, "{sdl}");
}

#[test]
fn inaccessible_fields_are_not_in_interfaces() {
    let on_interface = "INACCESSIBLE_INTERFACE_FIELD";
    let inherited = "INACCESSIBLE_IMPLEMENTED_INTERFACE_FIELD";
    let on_interface_message = |field: &str| {
        format!(
            "Field {field} has @inaccessible but is declared on an interface. \
             @inaccessible is not allowed on interface fields."
        )
    };
    let inherited_message = |field: &str| {
        format!(
            "Field {field} has @inaccessible but implements an interface field. \
             @inaccessible is not allowed on fields inherited from interfaces."
        )
    };
    check(
        "interface Named { name: String @inaccessible description: String }
           type User implements Named { id: ID name: String description: String }",
        &[(on_interface, &on_interface_message("Named.name"))],
    );
    check(
        "interface Named { name: String }
           type User implements Named { id: ID name: String @inaccessible }",
        &[(inherited, &inherited_message("User.name"))],
    );
    check(
        "interface Node { id: ID }
           interface Resource implements Node { id: ID @inaccessible name: String }
           type Image implements Resource & Node { id: ID name: String }",
        &[(on_interface, &on_interface_message("Resource.id")), (inherited, &inherited_message("Resource.id"))],
    );
    check(
        "interface User { name: String }  extend interface User { internal: String @inaccessible }
           type Guest implements User { name: String internal: String @inaccessible }",
        &[(on_interface, &on_interface_message("User.internal")), (inherited, &inherited_message("Guest.internal"))],
    );
}
