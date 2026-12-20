//! Walks a schema and lets rules report what is wrong with it.
//!
//! A [`SchemaValidator`] runs lists of [`ValidationRule`]s over a `CortenQLSchema` and returns the
//! [`SchemaValidationError`]s they report through the [`ValidationContext`]. The submodules hold the rules,
//! and [`default_schema_validator`] puts the standard set together.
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

use crate::schema::cortenql_reverse_schema::CortenQLReverseSchema;
use crate::schema::cortenql_schema::{
    Arg, CortenQLSchema, Definition, Directive, EnumValue, Field, TypeDef, TypeDefKind,
};

/// How serious a [`SchemaValidationError`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    /// A broken rule. This is what [`ValidationContext::report_error`] uses.
    Error,
    /// A lesser finding, which a rule chooses through [`ValidationContext::report`].
    Warning,
}

/// Something a [`ValidationRule`] found wrong with a schema.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaValidationError {
    /// A stable identifier of the kind of problem, chosen by the rule.
    pub code: &'static str,
    /// What is wrong, for people.
    pub message: String,
    /// The part of the schema the problem is in.
    pub location: SchemaLocation,
    /// Whether this is an error or a warning.
    pub severity: Severity,
}

/// A part of the schema, such as `Type.field`, and the file it is in.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct SchemaLocation {
    /// The names that lead to the part, such as `["Type", "field", "arg"]`. A directive is `@name`.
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
    /// The location `@name`, in the file of the directive definition.
    pub fn of_directive(directive: Directive<'_>) -> Self {
        Self::new(&[&format!("@{}", directive.name())]).in_file(directive.source_name())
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
    /// A stable name for the rule.
    fn id(&self) -> &'static str;
    /// What the rule checks, for listings of rules. Empty by default.
    fn description(&self) -> &'static str {
        ""
    }

    /// Called once per walk, before any part of the schema.
    fn visit_schema(&self, _context: &mut ValidationContext<'_>) {}
    /// Called for every directive definition.
    fn visit_directive<'s>(&self, _context: &mut ValidationContext<'s>, _directive: Directive<'s>) {}
    /// Called for every argument of a directive definition, after the directive itself.
    fn visit_directive_arg<'s>(&self, _context: &mut ValidationContext<'s>, _directive: Directive<'s>, _arg: Arg<'s>) {}
    /// For every type, before the method for its kind.
    fn visit_type_def<'s>(&self, _context: &mut ValidationContext<'s>, _def: TypeDef<'s>) {}
    /// Called for every scalar type.
    fn visit_scalar<'s>(&self, _context: &mut ValidationContext<'s>, _scalar: TypeDef<'s>) {}
    /// Called for every enum type.
    fn visit_enum<'s>(&self, _context: &mut ValidationContext<'s>, _def: TypeDef<'s>) {}
    /// Called for every value of an enum, after the enum itself.
    fn visit_enum_value<'s>(&self, _context: &mut ValidationContext<'s>, _value: EnumValue<'s>) {}
    /// Called for every union type.
    fn visit_union<'s>(&self, _context: &mut ValidationContext<'s>, _union: TypeDef<'s>) {}
    /// Called for every input object type.
    fn visit_input<'s>(&self, _context: &mut ValidationContext<'s>, _input: TypeDef<'s>) {}
    /// Called for every interface type.
    fn visit_interface<'s>(&self, _context: &mut ValidationContext<'s>, _interface: TypeDef<'s>) {}
    /// Called for every object type.
    fn visit_object<'s>(&self, _context: &mut ValidationContext<'s>, _object: TypeDef<'s>) {}
    /// Called for every field of an object, interface or input, after the type itself.
    fn visit_field<'s>(&self, _context: &mut ValidationContext<'s>, _field: Field<'s>) {}
    /// Called for every argument of a field, after the field itself.
    fn visit_field_arg<'s>(&self, _context: &mut ValidationContext<'s>, _field: Field<'s>, _arg: Arg<'s>) {}
}

/// The schema, and the errors found so far.
pub struct ValidationContext<'s> {
    schema: &'s CortenQLSchema,
    reverse_schema: OnceCell<Rc<CortenQLReverseSchema<'s>>>,
    errors: Vec<SchemaValidationError>,
}
impl<'s> ValidationContext<'s> {
    /// A context for `schema` without errors.
    pub fn new(schema: &'s CortenQLSchema) -> Self {
        Self { schema, reverse_schema: OnceCell::new(), errors: vec![] }
    }
    /// The schema being validated.
    pub fn schema(&self) -> &'s CortenQLSchema {
        self.schema
    }
    /// Made when a rule first needs it.
    pub fn reverse_schema(&self) -> Rc<CortenQLReverseSchema<'s>> {
        self.reverse_schema.get_or_init(|| Rc::new(CortenQLReverseSchema::new(self.schema))).clone()
    }
    /// The errors and warnings reported so far, in the order they were reported.
    pub fn errors(&self) -> &[SchemaValidationError] {
        &self.errors
    }
    /// Consumes the context and returns what was reported.
    pub fn into_errors(self) -> Vec<SchemaValidationError> {
        self.errors
    }
    /// Reports a problem with severity `Error`.
    pub fn report_error(&mut self, code: &'static str, message: impl Into<String>, location: SchemaLocation) {
        self.report(code, message, location, Severity::Error);
    }
    /// Reports a problem. Nothing is deduplicated.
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
    /// A validator with the given phases, run in order. Each phase is a list of rules.
    pub fn new(phases: Vec<Vec<Box<dyn ValidationRule>>>) -> Self {
        Self { phases }
    }
    /// The errors and warnings of all rules, in the order they were reported.
    ///
    /// All phases run, also if an earlier one found errors.
    pub fn validate(&self, schema: &CortenQLSchema) -> Vec<SchemaValidationError> {
        let mut context = ValidationContext::new(schema);
        self.phases.iter().for_each(|rules| context.walk_schema(rules));
        context.into_errors()
    }
    /// Every rule of every phase, in order.
    pub fn rules(&self) -> impl Iterator<Item = &dyn ValidationRule> {
        self.phases.iter().flatten().map(|rule| &**rule)
    }
}
