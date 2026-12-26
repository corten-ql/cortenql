//! Walks a schema and lets rules report what is wrong with it.
//!
//! [`validate`] runs [`ValidationRule`]s over a `CortenQLSchema` and returns the [`SchemaValidationError`]s they
//! report through the [`ValidationContext`]. The submodules hold the rules, and [`default_schema_validator`] has the
//! list of all of them.
pub mod connection_rules;
pub mod default_schema_validator;
pub mod inaccessible_fields_rule;
pub mod namespace_type_constraints_rule;
pub mod parent_field_constraints_rule;
pub mod type_rules;

use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use crate::schema::cortenql_schema::{Arg, CortenQLSchema, Definition, Field, TypeDef, TypeDefKind};

/// Something a [`ValidationRule`] found wrong with a schema.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaValidationError {
    /// A stable identifier of the kind of problem, chosen by the rule.
    pub code: &'static str,
    /// What is wrong, for people.
    pub message: String,
    /// The part of the schema the problem is in.
    pub location: SchemaLocation,
}

/// A part of the schema, such as `Type.field`, and the file it is in.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct SchemaLocation {
    /// The names that lead to the part, such as `["Type", "field", "arg"]`.
    pub path: Vec<String>,
    /// The name of the file the part is in, if known.
    pub source_name: Option<String>,
}
impl SchemaLocation {
    /// A location with the given path and no file.
    pub fn new(path: &[&str]) -> Self {
        Self { path: path.iter().map(|it| (*it).to_owned()).collect(), source_name: None }
    }
    /// The location of a type, in the file of its base definition.
    pub fn of_type(def: TypeDef<'_>) -> Self {
        Self::new(&[def.name()]).in_file(def.source_name())
    }
    /// The location `Type.field`, in the file of the definition or extension that declares the field.
    pub fn of_field(field: Field<'_>) -> Self {
        Self::new(&[field.containing_def().name(), field.name()]).in_file(field.source_name())
    }
    /// The location `Type.field.arg`, in the file of the field.
    pub fn of_field_arg(field: Field<'_>, arg: Arg<'_>) -> Self {
        Self::new(&[field.containing_def().name(), field.name(), arg.name()]).in_file(arg.source_name())
    }
    /// The same path in another file, or in none.
    pub fn in_file(self, source_name: Option<&str>) -> Self {
        Self { source_name: source_name.map(Into::into), ..self }
    }
}
impl fmt::Display for SchemaLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(file) = &self.source_name {
            write!(f, "{file}:")?;
        }
        f.write_str(&self.path.join("."))
    }
}

/// Is called for each part of a schema. A rule implements the methods it needs.
pub trait ValidationRule: Send + Sync {
    /// Called once per walk, before any part of the schema.
    fn visit_schema(&self, _context: &mut ValidationContext<'_>) {}
    /// Called for every scalar type.
    fn visit_scalar<'s>(&self, _context: &mut ValidationContext<'s>, _scalar: TypeDef<'s>) {}
    /// Called for every union type.
    fn visit_union<'s>(&self, _context: &mut ValidationContext<'s>, _union: TypeDef<'s>) {}
    /// Called for every interface type.
    fn visit_interface<'s>(&self, _context: &mut ValidationContext<'s>, _interface: TypeDef<'s>) {}
    /// Called for every object type.
    fn visit_object<'s>(&self, _context: &mut ValidationContext<'s>, _object: TypeDef<'s>) {}
    /// Called for every field of an object, interface or input, after the type itself.
    fn visit_field<'s>(&self, _context: &mut ValidationContext<'s>, _field: Field<'s>) {}
    /// Called for every argument of a field, after the field itself.
    fn visit_field_arg<'s>(&self, _context: &mut ValidationContext<'s>, _field: Field<'s>, _arg: Arg<'s>) {}
}

/// The fields of a schema by the name of the type that they return, without lists.
pub type FieldsByType<'s> = HashMap<&'s str, Vec<Field<'s>>>;

/// The schema, and the errors found so far.
pub struct ValidationContext<'s> {
    schema: &'s CortenQLSchema,
    fields_by_type: Rc<FieldsByType<'s>>,
    errors: Vec<SchemaValidationError>,
}
impl<'s> ValidationContext<'s> {
    /// A context for `schema` without errors.
    fn new(schema: &'s CortenQLSchema) -> Self {
        let mut fields_by_type = FieldsByType::new();
        for field in schema.types().flat_map(|def| def.fields()) {
            fields_by_type.entry(field.base_type().name()).or_default().push(field);
        }
        Self { schema, fields_by_type: Rc::new(fields_by_type), errors: vec![] }
    }
    /// The schema being validated.
    pub fn schema(&self) -> &'s CortenQLSchema {
        self.schema
    }
    /// Which fields lead to a type.
    pub fn fields_by_type(&self) -> Rc<FieldsByType<'s>> {
        self.fields_by_type.clone()
    }
    /// Reports a problem. Nothing is deduplicated.
    pub fn report_error(&mut self, code: &'static str, message: impl Into<String>, location: SchemaLocation) {
        self.errors.push(SchemaValidationError { code, message: message.into(), location });
    }

    /// Calls all rules for a part of the schema before it goes on to the next part.
    fn walk_schema(&mut self, rules: &[Box<dyn ValidationRule>]) {
        rules.iter().for_each(|rule| rule.visit_schema(self));
        for def in self.schema.types() {
            rules.iter().for_each(|rule| match def.kind() {
                TypeDefKind::Scalar => rule.visit_scalar(self, def),
                TypeDefKind::Union => rule.visit_union(self, def),
                TypeDefKind::Interface => rule.visit_interface(self, def),
                TypeDefKind::Object => rule.visit_object(self, def),
                TypeDefKind::Enum | TypeDefKind::Input => {}
            });
            for field in def.fields() {
                rules.iter().for_each(|rule| rule.visit_field(self, field));
                for arg in field.args() {
                    rules.iter().for_each(|rule| rule.visit_field_arg(self, field, arg));
                }
            }
        }
    }
}

/// What the rules report about the schema, in the order they report it.
pub fn validate(schema: &CortenQLSchema, rules: &[Box<dyn ValidationRule>]) -> Vec<SchemaValidationError> {
    let mut context = ValidationContext::new(schema);
    context.walk_schema(rules);
    context.errors
}
