//! Makes a smaller schema out of a schema.
use cortenql_errors::throwable::{IllegalStateException, Throwable};

use crate::schema::cortenql_schema::{
    Arg, CortenQLSchema, Definition, Directive, EnumValue, ExtensionData, Field, FieldData, SchemaData, TypeData,
    TypeDef,
};
use crate::schema::invariants::{check_cortenql_schema_invariants, SchemaInvariantOptions, Violations};

/// Says what to keep. Everything is kept by default. Applied directives cannot be removed.
pub trait SchemaFilter {
    /// Fields and union members of a removed type are removed too.
    fn include_type(&self, _def: TypeDef<'_>) -> bool {
        true
    }
    /// For fields of objects, interfaces and inputs.
    fn include_field(&self, _field: Field<'_>) -> bool {
        true
    }
    /// Without an argument, its field stays.
    fn include_field_arg(&self, _arg: Arg<'_>) -> bool {
        true
    }
    /// For values of enums.
    fn include_enum_value(&self, _value: EnumValue<'_>) -> bool {
        true
    }
    /// For directive definitions. A removed directive must not be applied to anything that stays.
    fn include_directive(&self, _directive: Directive<'_>) -> bool {
        true
    }
    /// Whether an object or interface still names an interface that it implements.
    fn include_super(&self, _record: TypeDef<'_>, _super_interface: TypeDef<'_>) -> bool {
        true
    }
}

impl CortenQLSchema {
    /// Fails if something that stays refers to something that does not, such as an argument to its
    /// type, or if the result does not satisfy the invariants.
    pub fn filter(&self, filter: &dyn SchemaFilter, options: SchemaInvariantOptions) -> Result<Self, Throwable> {
        let types = self.types().filter(|def| filter.include_type(*def));
        let types = types.map(|def| (def.name().to_owned(), filter_type(filter, def))).collect();
        let directives = self.directives().filter(|directive| filter.include_directive(*directive));
        let directives = directives.map(|it| (it.name().to_owned(), it.data().clone())).collect();
        let root =
            |def: Option<TypeDef<'_>>| def.filter(|def| filter.include_type(*def)).map(|def| def.name().to_owned());
        let schema = Self::new(SchemaData {
            types,
            directives,
            query_type: root(self.query_type()),
            mutation_type: root(self.mutation_type()),
            subscription_type: root(self.subscription_type()),
        })?;
        let mut violations = Violations::default();
        check_cortenql_schema_invariants(&schema, &mut violations, options);
        if violations.is_empty() {
            return Ok(schema);
        }
        let mut message = "FilteredSchema failed the following invariant checks:\n".to_owned();
        violations.to_multiline_string(&mut message);
        Err(IllegalStateException::new(message).into())
    }
}

/// The data of `def` with only the members that the filter and the kept types allow.
fn filter_type(filter: &dyn SchemaFilter, def: TypeDef<'_>) -> TypeData {
    let names = |defs: &mut dyn Iterator<Item = TypeDef<'_>>| defs.map(|def| def.name().to_owned()).collect();
    let extensions = def.extensions().map(|extension| {
        let mut supers = extension.supers().filter(|it| filter.include_super(def, *it) && filter.include_type(*it));
        let mut members = extension.union_members().filter(|it| filter.include_type(*it));
        let fields = extension.fields().filter(|it| filter.include_field(*it) && filter.include_type(it.base_type()));
        let values = extension.enum_values().filter(|it| filter.include_enum_value(*it));
        ExtensionData {
            applied_directives: extension.applied_directives().to_vec(),
            source_name: extension.source_name().map(Into::into),
            supers: names(&mut supers),
            fields: fields.map(|field| filter_args(filter, field)).collect(),
            enum_values: values.map(|value| value.data().clone()).collect(),
            union_members: names(&mut members),
        }
    });
    TypeData {
        name: def.name().into(),
        kind: def.kind(),
        description: def.description().map(Into::into),
        extensions: extensions.collect(),
    }
}
/// The data of `field` with only the arguments the filter keeps.
fn filter_args(filter: &dyn SchemaFilter, field: Field<'_>) -> FieldData {
    let args = field.args().filter(|arg| filter.include_field_arg(*arg));
    FieldData { args: args.map(|arg| arg.data().clone()).collect(), ..field.data().clone() }
}
