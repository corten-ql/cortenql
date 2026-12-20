//! Finds the definitions that refer to a definition.
use apollo_compiler::collections::{IndexMap, IndexSet};
use cortenql_errors::throwable::IllegalArgumentException;

use crate::schema::cortenql_schema::{Arg, ArgOwner, CortenQLSchema, Def, Definition, Field, TypeDef, TypeDefKind};

/// A result whose error is an `IllegalArgumentException`.
type Checked<T> = Result<T, IllegalArgumentException>;

/// An index from each definition of a schema to the definitions that refer to it.
///
/// These count as references: the base type of a field or an argument, the interfaces of a type, the
/// members of a union, and applied directives. A type does not refer to what only its fields refer to.
pub struct CortenQLReverseSchema<'s> {
    schema: &'s CortenQLSchema,
    index: IndexMap<Def<'s>, IndexSet<Def<'s>>>,
}

impl<'s> CortenQLReverseSchema<'s> {
    /// Indexes every reference in `schema`. This walks the whole schema once.
    pub fn new(schema: &'s CortenQLSchema) -> Self {
        let mut this = Self { schema, index: IndexMap::default() };
        for def in schema.types() {
            this.add_directives(def);
            for field in def.fields() {
                this.add(field.base_type(), field);
                this.add_directives(field);
                field.args().for_each(|arg| this.add_arg(arg));
            }
            def.supers().for_each(|parent| this.add(parent, def));
            if def.kind() == TypeDefKind::Union {
                def.possible_object_types().into_iter().for_each(|member| this.add(member, def));
            }
            def.enum_values().for_each(|value| this.add_directives(value));
        }
        schema.directives().flat_map(|directive| directive.args()).for_each(|arg| this.add_arg(arg));
        this
    }
    /// Records that `source` refers to `target`.
    fn add(&mut self, target: impl Into<Def<'s>>, source: impl Into<Def<'s>>) {
        self.index.entry(target.into()).or_default().insert(source.into());
    }
    /// Records the references of an argument: its base type and its applied directives.
    fn add_arg(&mut self, arg: Arg<'s>) {
        self.add(arg.base_type(), arg);
        self.add_directives(arg);
    }
    /// Records that `source` refers to each directive applied to it.
    fn add_directives(&mut self, source: impl Definition<'s> + Into<Def<'s>>) {
        for applied in source.applied_directives() {
            let directive = self.schema.get_directive(&applied.name).expect("references are checked");
            self.add(directive, source);
        }
    }

    /// The schema this index was built from.
    pub fn schema(&self) -> &'s CortenQLSchema {
        self.schema
    }
    /// All definitions that directly refer to the target. Fails if it is in another schema, like the
    /// other methods here.
    pub fn inbound_defs(&self, target: impl Into<Def<'s>>) -> Checked<Vec<Def<'s>>> {
        let target = target.into();
        if !target.schema().is_same(self.schema) {
            let what = target.describe();
            let message = format!("Target {what} does not belong to this reverse schema's schema");
            return Err(IllegalArgumentException::new(message));
        }
        Ok(self.index.get(&target).into_iter().flatten().copied().collect())
    }
    /// The definitions that refer to `target` and that `select` accepts.
    fn inbound<T>(&self, target: impl Into<Def<'s>>, select: impl Fn(Def<'s>) -> Option<T>) -> Checked<Vec<T>> {
        Ok(self.inbound_defs(target)?.into_iter().filter_map(select).collect())
    }
    /// The fields whose base type is the target, or that apply the target directive.
    pub fn inbound_fields(&self, target: impl Into<Def<'s>>) -> Checked<Vec<Field<'s>>> {
        self.inbound(target, |def| if let Def::Field(field) = def { Some(field) } else { None })
    }
    /// The arguments of fields whose base type is the target, or that apply the target directive.
    pub fn inbound_field_args(&self, target: impl Into<Def<'s>>) -> Checked<Vec<Arg<'s>>> {
        self.inbound(target, |def| match def {
            Def::Arg(arg) if matches!(arg.owner(), ArgOwner::Field(_)) => Some(arg),
            _ => None,
        })
    }
    /// The arguments of directive definitions whose base type is the target, or that apply the target
    /// directive.
    pub fn inbound_directive_args(&self, target: impl Into<Def<'s>>) -> Checked<Vec<Arg<'s>>> {
        self.inbound(target, |def| match def {
            Def::Arg(arg) if matches!(arg.owner(), ArgOwner::Directive(_)) => Some(arg),
            _ => None,
        })
    }
    /// The types that refer to the target: by implementing it, by having it as a union member, or by applying
    /// the target directive.
    pub fn inbound_type_defs(&self, target: impl Into<Def<'s>>) -> Checked<Vec<TypeDef<'s>>> {
        self.inbound(target, |def| if let Def::Type(def) = def { Some(def) } else { None })
    }
    /// The types and directives with a part that directly refers to the target, each once.
    pub fn referencing_top_level_defs(&self, target: impl Into<Def<'s>>) -> Checked<Vec<Def<'s>>> {
        let all: IndexSet<_> = self.inbound_defs(target)?.into_iter().map(Def::top_level).collect();
        Ok(all.into_iter().collect())
    }
}
