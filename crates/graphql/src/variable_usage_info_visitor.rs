//! Finds the types that variables are used as. Variables can appear in
//! 1. field arguments, as in `{ foo(a: $var) }`,
//! 2. directive arguments, as in `{ foo @dir(a: $var) }`,
//! 3. input object fields within 1 or 2, as in `{ foo(a: { b: $var }) }`,
//! 4. lists within 1 or 2, as in `{ foo(a: [ $var ]) }`.
use apollo_compiler::ast::{Argument, Directive, InputValueDefinition, Type, Value, VariableDefinition};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::{Name, Node, Schema};
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};

use crate::ast_node::AstNode;
use crate::parsed_selections::FragmentDefinitions;
use crate::query_traverser::{traverse_query, FieldEnvironment, QueryVisitor};

/// How a variable is used in one place.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VariableUsageInfo {
    /// The type of the argument or input field where the variable appears.
    pub ty: Type,
    /// Whether that argument or input field has a default value.
    pub has_default_value: bool,
    /// Where the variable appears, for error messages: `field 'foo', argument 'arg'`,
    /// `input field 'Foo.bar'` or `directive 'dir', argument 'arg'`.
    pub context_string: String,
    /// Whether the variable is part of a literal for a scalar, as in `{ foo(json: { b: $var }) }`. The schema says
    /// nothing about the type there, so any variable fits, and `ty` is that of the whole argument or input field.
    pub in_scalar: bool,
}

/// The usages of each variable, by variable name, in the order they are first met.
pub type VariableUsages = IndexMap<Name, IndexSet<VariableUsageInfo>>;

/// All variables used in `node` and the fragments it spreads, with their usages.
/// Selections that are not in a fragment are taken to be on `type_name`.
///
/// Fails with an `IllegalStateException` when `type_name` is not an object, interface or union type, when a
/// field, argument, directive or input field is not in the schema, and with an `IllegalArgumentException`
/// when a directive argument has a list where its type is not a list.
pub fn collect_all_variable_usages<'a>(
    node: impl Into<AstNode<'a>>,
    schema: &'a Schema,
    type_name: &str,
    fragments: &'a FragmentDefinitions,
) -> Result<VariableUsages, Throwable> {
    let is_composite =
        |ty: &apollo_compiler::schema::ExtendedType| ty.is_object() || ty.is_interface() || ty.is_union();
    if !schema.types.get(type_name).is_some_and(is_composite) {
        return Err(IllegalStateException(format!(
            "Expected parameter typeName passed to collectAllVariableUsages to be a composite type, was {type_name}"
        ))
        .into());
    }
    let mut visitor = VariableUsageInfoVisitor { schema, usages: Default::default() };
    traverse_query(schema, node, type_name, fragments, &mut visitor)?;
    Ok(visitor.usages)
}

/// The usages of one variable. See [`collect_all_variable_usages`].
#[cfg(test)]
pub(crate) fn collect_variable_usages<'a>(
    node: impl Into<AstNode<'a>>,
    schema: &'a Schema,
    variable_name: &str,
    type_name: &str,
    fragments: &'a FragmentDefinitions,
) -> Result<IndexSet<VariableUsageInfo>, Throwable> {
    let mut usages = collect_all_variable_usages(node, schema, type_name, fragments)?;
    Ok(usages.swap_remove(variable_name).unwrap_or_default())
}

/// A definition for every variable used in `node`. The types of several usages are combined,
/// which fails if they are incompatible. See [`combine_input_types`]. A usage in a literal for a scalar only
/// counts if there is no other one, because every type fits there. The variable then has the type of the scalar itself,
/// without the lists around it, and can be null.
///
/// The type can be nullable where the argument has a default value, which applies if the variable has no value.
/// The definitions have no default values and no directives, and come in the order the variables are
/// first used.
pub fn collect_variable_definitions<'a>(
    node: impl Into<AstNode<'a>>,
    schema: &'a Schema,
    type_name: &str,
    fragments: &'a FragmentDefinitions,
) -> Result<Vec<VariableDefinition>, Throwable> {
    let usages = collect_all_variable_usages(node, schema, type_name, fragments)?;
    let define = |(name, usages): (Name, IndexSet<VariableUsageInfo>)| {
        let (free, typed): (Vec<_>, Vec<_>) = usages.into_iter().partition(|usage| usage.in_scalar);
        let mut types = if typed.is_empty() { free } else { typed }.into_iter().map(|usage| {
            if usage.in_scalar {
                // `usage.ty` can be a list, which would put the value into one.
                Type::Named(usage.ty.inner_named_type().clone())
            } else if usage.has_default_value {
                // Without a value, the default one applies.
                usage.ty.nullable()
            } else {
                usage.ty
            }
        });
        let first = types.next().expect("a variable is only recorded with a usage");
        let ty = types.try_fold(first, |combined, ty| combine_input_types(&combined, &ty));
        let ty = ty.map_err(|failure| IllegalStateException(format!("The uses of ${name} do not fit: {failure}")))?;
        Ok(VariableDefinition { name, ty: Node::new(ty), default_value: None, directives: Default::default() })
    };
    usages.into_iter().map(define).collect()
}

/// Combines two input types if possible, preferring non-null over nullable. Default values are not considered.
///
/// - `String` and `String!` give `String!`
/// - `[String!]` and `[String]!` give `[String!]!`
///
/// Fails when the two name different types, or when only one is a list: the value of a variable is not put into a list.
pub fn combine_input_types(type1: &Type, type2: &Type) -> Result<Type, Throwable> {
    let combined = match (type1.is_list(), type2.is_list()) {
        (true, true) => combine_input_types(type1.item_type(), type2.item_type())?.list(),
        (true, false) | (false, true) => {
            let message =
                format!("{type1} and {type2} need two variables, because the value of one is not put into a list");
            return Err(IllegalStateException(message).into());
        }
        (false, false) if type1.inner_named_type() == type2.inner_named_type() => type1.clone().nullable(),
        (false, false) => {
            return Err(IllegalStateException(format!("{type1} and {type2} are structurally incompatible")).into())
        }
    };
    Ok(if type1.is_non_null() || type2.is_non_null() { combined.non_null() } else { combined })
}

/// Records a [`VariableUsageInfo`] for every variable in the arguments of the fields and directives that
/// `traverse_query` visits. Directives on operations and fragment definitions are not looked at.
struct VariableUsageInfoVisitor<'a> {
    schema: &'a Schema,
    usages: VariableUsages,
}

impl QueryVisitor for VariableUsageInfoVisitor<'_> {
    fn enter_field(&mut self, env: &FieldEnvironment) -> Result<(), Throwable> {
        let definition = env.field_definition;
        self.arguments(&env.field.arguments, &definition.arguments, &format!("field '{}'", definition.name), false)
    }

    fn leave_field(&mut self, env: &FieldEnvironment) -> Result<(), Throwable> {
        self.directives(&env.field.directives)
    }

    fn leave_inline_fragment(
        &mut self,
        fragment: &Node<apollo_compiler::ast::InlineFragment>,
    ) -> Result<(), Throwable> {
        self.directives(&fragment.directives)
    }

    fn leave_fragment_spread(&mut self, spread: &Node<apollo_compiler::ast::FragmentSpread>) -> Result<(), Throwable> {
        self.directives(&spread.directives)
    }
}

/// The argument or input field that a value is for.
struct Target<'a> {
    /// The definition of the argument or input field.
    definition: &'a InputValueDefinition,
    /// How the target is described in [`VariableUsageInfo::context_string`].
    context: String,
    /// Upstream accepts objects and lists where the schema has a scalar, such as `JSON`,
    /// in field arguments but not in directive arguments.
    strict: bool,
    /// See [`VariableUsageInfo::in_scalar`].
    in_scalar: bool,
}

impl Target<'_> {
    /// The same target, for what is inside of a literal for a scalar.
    fn in_scalar(&self) -> Self {
        Self { context: self.context.clone(), in_scalar: true, ..*self }
    }
}

impl VariableUsageInfoVisitor<'_> {
    /// Records the variables in the arguments of `directives`. Fails for a directive the schema does not define.
    fn directives(&mut self, directives: &[Node<Directive>]) -> Result<(), Throwable> {
        let schema = self.schema;
        directives.iter().try_for_each(|directive| {
            let name = &directive.name;
            let definition = schema
                .directive_definitions
                .get(name)
                .ok_or_else(|| IllegalStateException(format!("Directive {name} not found")))?;
            self.arguments(&directive.arguments, &definition.arguments, &format!("directive '{name}'"), true)
        })
    }

    /// Records the variables in `arguments`, matching each against `definitions`. `owner` describes the field
    /// or directive for messages, and `strict` is passed on to the [`Target`].
    fn arguments(
        &mut self,
        arguments: &[Node<Argument>],
        definitions: &[Node<InputValueDefinition>],
        owner: &str,
        strict: bool,
    ) -> Result<(), Throwable> {
        arguments.iter().try_for_each(|argument| {
            let name = &argument.name;
            let definition = definitions
                .iter()
                .find(|definition| definition.name == *name)
                .ok_or_else(|| IllegalStateException(format!("Argument {name} not found on {owner}")))?;
            let target =
                Target { definition, context: format!("{owner}, argument '{name}'"), strict, in_scalar: false };
            self.value(&argument.value, &target, &definition.ty, false)
        })
    }

    /// `ty` is the type expected for `value`, which is that of the target or of an element in it.
    fn value(&mut self, value: &Value, target: &Target, ty: &Type, in_list: bool) -> Result<(), Throwable> {
        match value {
            Value::Variable(name) => {
                self.usages.entry(name.clone()).or_default().insert(VariableUsageInfo {
                    ty: ty.clone(),
                    has_default_value: !in_list && target.definition.default_value.is_some(),
                    context_string: target.context.clone(),
                    in_scalar: target.in_scalar,
                });
                Ok(())
            }
            Value::List(values) => {
                if target.strict && !ty.is_list() {
                    return Err(IllegalArgumentException(format!(
                        "Expected ArrayValue to have corresponding GraphQLList type, but was {ty}"
                    ))
                    .into());
                }
                if ty.is_list() {
                    return values.iter().try_for_each(|value| self.value(value, target, ty.item_type(), true));
                }
                let target = target.in_scalar();
                values.iter().try_for_each(|value| self.value(value, &target, ty, true))
            }
            Value::Object(fields) => {
                let type_name = ty.inner_named_type();
                let schema = self.schema;
                let Some(input_object) = schema.get_input_object(type_name) else {
                    if target.strict {
                        return Err(IllegalStateException(format!(
                            "Expected ObjectValue to have corresponding input object type, was {ty}"
                        ))
                        .into());
                    }
                    // An object for a scalar. Upstream reports the type of the whole target for what is in it.
                    let target = target.in_scalar();
                    return fields
                        .iter()
                        .try_for_each(|(_, value)| self.value(value, &target, &target.definition.ty, false));
                };
                fields.iter().try_for_each(|(name, value)| {
                    let definition = input_object.fields.get(name).ok_or_else(|| {
                        IllegalStateException(format!("Field '{name}' not found on input type {type_name}"))
                    })?;
                    let context = format!("input field '{type_name}.{name}'");
                    let target = Target { definition, context, strict: target.strict, in_scalar: false };
                    self.value(value, &target, &definition.ty, false)
                })
            }
            _ => Ok(()),
        }
    }
}
