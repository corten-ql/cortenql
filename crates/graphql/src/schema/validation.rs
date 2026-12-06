//! Walks a schema and lets rules report what is wrong with it.
pub mod connection_rules;
pub mod default_schema_validator;
pub mod module_rules;
pub mod namespace_type_constraints_rule;
pub mod parent_field_constraints_rule;
pub mod scope_directives_rule;
pub mod type_rules;

use std::cell::OnceCell;
use std::fmt;
use std::rc::Rc;

use crate::schema::viaduct_reverse_schema::ViaductReverseSchema;
use crate::schema::viaduct_schema::{Arg, Definition, Directive, EnumValue, Field, TypeDef, TypeDefKind, ViaductSchema};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaValidationError {
    pub code: &'static str,
    pub message: String,
    pub location: SchemaLocation,
    pub severity: Severity,
}

/// A part of the schema, such as `Type.field`, and the file it is in.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct SchemaLocation {
    pub path: Vec<String>,
    pub source_name: Option<String>,
}
impl SchemaLocation {
    pub fn new(path: &[&str]) -> Self {
        Self { path: path.iter().map(|it| (*it).to_owned()).collect(), source_name: None }
    }
    pub fn of_type(def: TypeDef<'_>) -> Self {
        Self::new(&[def.name()]).in_file(def.source_name())
    }
    pub fn of_field(field: Field<'_>) -> Self {
        Self::new(&[field.containing_def().name(), field.name()]).in_file(field.source_name())
    }
    pub fn of_field_arg(field: Field<'_>, arg: Arg<'_>) -> Self {
        Self::new(&[field.containing_def().name(), field.name(), arg.name()]).in_file(arg.source_name())
    }
    pub fn of_directive(directive: Directive<'_>) -> Self {
        Self::new(&[&format!("@{}", directive.name())]).in_file(directive.source_name())
    }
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
    fn id(&self) -> &'static str;
    fn description(&self) -> &'static str {
        ""
    }

    fn visit_schema(&self, _context: &mut ValidationContext<'_>) {}
    fn visit_directive<'s>(&self, _context: &mut ValidationContext<'s>, _directive: Directive<'s>) {}
    fn visit_directive_arg<'s>(
        &self,
        _context: &mut ValidationContext<'s>,
        _directive: Directive<'s>,
        _arg: Arg<'s>,
    ) {
    }
    /// For every type, before the method for its kind.
    fn visit_type_def<'s>(&self, _context: &mut ValidationContext<'s>, _def: TypeDef<'s>) {}
    fn visit_scalar<'s>(&self, _context: &mut ValidationContext<'s>, _scalar: TypeDef<'s>) {}
    fn visit_enum<'s>(&self, _context: &mut ValidationContext<'s>, _def: TypeDef<'s>) {}
    fn visit_enum_value<'s>(&self, _context: &mut ValidationContext<'s>, _value: EnumValue<'s>) {}
    fn visit_union<'s>(&self, _context: &mut ValidationContext<'s>, _union: TypeDef<'s>) {}
    fn visit_input<'s>(&self, _context: &mut ValidationContext<'s>, _input: TypeDef<'s>) {}
    fn visit_interface<'s>(&self, _context: &mut ValidationContext<'s>, _interface: TypeDef<'s>) {}
    fn visit_object<'s>(&self, _context: &mut ValidationContext<'s>, _object: TypeDef<'s>) {}
    fn visit_field<'s>(&self, _context: &mut ValidationContext<'s>, _field: Field<'s>) {}
    fn visit_field_arg<'s>(&self, _context: &mut ValidationContext<'s>, _field: Field<'s>, _arg: Arg<'s>) {}
}

/// The schema, and the errors found so far.
pub struct ValidationContext<'s> {
    schema: &'s ViaductSchema,
    reverse_schema: OnceCell<Rc<ViaductReverseSchema<'s>>>,
    errors: Vec<SchemaValidationError>,
}
impl<'s> ValidationContext<'s> {
    pub fn new(schema: &'s ViaductSchema) -> Self {
        Self { schema, reverse_schema: OnceCell::new(), errors: vec![] }
    }
    pub fn schema(&self) -> &'s ViaductSchema {
        self.schema
    }
    /// Made when a rule first needs it.
    pub fn reverse_schema(&self) -> Rc<ViaductReverseSchema<'s>> {
        self.reverse_schema.get_or_init(|| Rc::new(ViaductReverseSchema::new(self.schema))).clone()
    }
    pub fn errors(&self) -> &[SchemaValidationError] {
        &self.errors
    }
    pub fn into_errors(self) -> Vec<SchemaValidationError> {
        self.errors
    }
    pub fn report_error(&mut self, code: &'static str, message: impl Into<String>, location: SchemaLocation) {
        self.report(code, message, location, Severity::Error);
    }
    pub fn report(
        &mut self,
        code: &'static str,
        message: impl Into<String>,
        location: SchemaLocation,
        severity: Severity,
    ) {
        self.errors.push(SchemaValidationError { code, message: message.into(), location, severity });
    }

    /// Calls all rules for a part of the schema before it goes on to the next part.
    pub fn walk_schema(&mut self, rules: &[Box<dyn ValidationRule>]) {
        rules.iter().for_each(|rule| rule.visit_schema(self));
        for directive in self.schema.directives() {
            rules.iter().for_each(|rule| rule.visit_directive(self, directive));
            for arg in directive.args() {
                rules.iter().for_each(|rule| rule.visit_directive_arg(self, directive, arg));
            }
        }
        for def in self.schema.types() {
            rules.iter().for_each(|rule| rule.visit_type_def(self, def));
            rules.iter().for_each(|rule| match def.kind() {
                TypeDefKind::Scalar => rule.visit_scalar(self, def),
                TypeDefKind::Enum => rule.visit_enum(self, def),
                TypeDefKind::Union => rule.visit_union(self, def),
                TypeDefKind::Input => rule.visit_input(self, def),
                TypeDefKind::Interface => rule.visit_interface(self, def),
                TypeDefKind::Object => rule.visit_object(self, def),
            });
            for value in def.enum_values() {
                rules.iter().for_each(|rule| rule.visit_enum_value(self, value));
            }
            for field in def.fields() {
                rules.iter().for_each(|rule| rule.visit_field(self, field));
                for arg in field.args() {
                    rules.iter().for_each(|rule| rule.visit_field_arg(self, field, arg));
                }
            }
        }
    }
}

/// Runs rules in phases, each of which walks the whole schema.
pub struct SchemaValidator {
    phases: Vec<Vec<Box<dyn ValidationRule>>>,
}
impl SchemaValidator {
    pub fn new(phases: Vec<Vec<Box<dyn ValidationRule>>>) -> Self {
        Self { phases }
    }
    /// All phases run, also if an earlier one found errors.
    pub fn validate(&self, schema: &ViaductSchema) -> Vec<SchemaValidationError> {
        let mut context = ValidationContext::new(schema);
        self.phases.iter().for_each(|rules| context.walk_schema(rules));
        context.into_errors()
    }
    pub fn rules(&self) -> impl Iterator<Item = &dyn ValidationRule> {
        self.phases.iter().flatten().map(|rule| &**rule)
    }
}
