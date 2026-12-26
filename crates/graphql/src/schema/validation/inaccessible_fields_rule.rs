//! The rule for `@inaccessible`.
use super::{SchemaLocation, ValidationContext, ValidationRule};
use crate::schema::cortenql_schema::{Definition, Field};

/// A field with `@inaccessible` is in an object, and not from an interface.
pub struct InaccessibleFieldsRule;
impl ValidationRule for InaccessibleFieldsRule {
    fn id(&self) -> &'static str {
        "InaccessibleFields"
    }
    fn description(&self) -> &'static str {
        "@inaccessible fields must be on objects and must not implement a field of an interface"
    }
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        if !field.has_applied_directive("inaccessible") {
            return;
        }
        let start = format!("Field {} has @inaccessible but", field.coordinate());
        let mut report = |code, rest: &str| {
            context.report_error(code, format!("{start} {rest}"), SchemaLocation::of_field(field));
        };
        if field.containing_def().is_interface() {
            let rest = "is declared on an interface. @inaccessible is not allowed on interface fields.";
            report("INACCESSIBLE_INTERFACE_FIELD", rest);
        }
        if field.is_override() {
            let rest =
                "implements an interface field. @inaccessible is not allowed on fields inherited from interfaces.";
            report("INACCESSIBLE_IMPLEMENTED_INTERFACE_FIELD", rest);
        }
    }
}
