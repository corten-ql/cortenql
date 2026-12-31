//! Conditions under which a selection is executed. They tell early that a selection can be skipped.
//!
//! A [`Constraints`] value collects the `@skip` and `@include` directives and the type conditions on the way
//! from the root of a selection set to a selection. Planning (`execution::demand`) and reading selection sets
//! (`select`) attach one to each selection, and solve it with a [`Ctx`] once variables or parent types are known.
use std::sync::Arc;

use apollo_compiler::ast::{Directive, Value};
use apollo_compiler::{Name, Node};
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_graphql::masked_set::MaskedSet;
use serde_json::Value as JsonValue;

use crate::api::engine_schema::EngineSchema;
use crate::api::JsonMap;

/// The answer of [`Constraints::solve`]: whether a selection is executed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    /// The selection is never executed, for example because of `@skip(if: true)`.
    Drop,
    /// The selection is always executed.
    Collect,
    /// Not known yet, for example because a variable has no value.
    Unsolved,
}
impl Resolution {
    /// Whether the selection is known to be left out.
    pub fn is_drop(self) -> bool {
        self == Self::Drop
    }
    /// The resolution if both conditions apply.
    fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Drop, _) | (_, Self::Drop) => Self::Drop,
            (Self::Unsolved, _) | (_, Self::Unsolved) => Self::Unsolved,
            _ => Self::Collect,
        }
    }
}

/// What is known when constraints are solved. `None` means unknown.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ctx<'a> {
    /// The values of the variables of the operation.
    pub variables: Option<&'a JsonMap>,
    /// The object types that the parent object may have.
    pub parent_types: Option<&'a MaskedSet<Name>>,
}

/// The conditions on one selection. Values are immutable; the methods return narrowed copies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraints {
    /// No condition: the selection is always executed.
    Unconstrained,
    /// The conditions contradict each other or are false, so the selection is never executed.
    Drop,
    /// All of the directives and the type condition have to be met.
    Conditions {
        /// The `@skip` and `@include` directives found so far.
        directives: Directives,
        /// The object types the selection applies to. `None` means all.
        possible_types: Option<MaskedSet<Name>>,
    },
    /// Both constraints have to be met. Built by `and` when neither side is trivial.
    And(Arc<Both>),
}

/// Two constraints that both have to be met.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Both {
    /// The constraints that were there first.
    pub first: Constraints,
    /// Those that were added.
    pub second: Constraints,
}

/// Different `@skip` and `@include` directives, the last one first.
///
/// Each selection has those of everything around it. They share them, because a query can nest hundreds of conditions
/// around thousands of fields.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Directives {
    /// `None` if there is no directive.
    last: Option<Arc<AddedDirective>>,
}

/// A directive with those that were there before it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct AddedDirective {
    directive: ConditionalDirective,
    before: Directives,
}
impl Directives {
    fn iter(&self) -> impl Iterator<Item = &ConditionalDirective> {
        std::iter::successors(self.last.as_deref(), |added| added.before.last.as_deref()).map(|added| &added.directive)
    }
    /// Also has `directive`, which is not in it yet.
    fn with(&self, directive: ConditionalDirective) -> Self {
        Self { last: Some(Arc::new(AddedDirective { directive, before: self.clone() })) }
    }
}

impl Constraints {
    /// Constraints from the directives of a selection and the types it applies to.
    ///
    /// Directives other than `@skip` and `@include` are ignored. Fails if a condition is neither a boolean
    /// nor a variable.
    #[cfg(test)]
    pub fn new(directives: &[Node<Directive>], possible_types: Option<MaskedSet<Name>>) -> Result<Self, Error> {
        if possible_types.is_none() && !directives.iter().any(|directive| is_conditional_directive(directive)) {
            return Ok(Self::Unconstrained);
        }
        Self::Conditions { directives: Directives::default(), possible_types }.with_directives(directives)
    }

    /// Decides whether the selection is executed, given what is known in `ctx`.
    ///
    /// The type condition is `Collect` if all parent types are possible types, `Drop` if none is, and `Unsolved`
    /// if only some are. Unknown or empty parent types and unknown variables do not drop anything.
    pub fn solve(&self, ctx: Ctx<'_>) -> Resolution {
        match self {
            Self::Unconstrained => Resolution::Collect,
            Self::Drop => Resolution::Drop,
            Self::Conditions { directives, possible_types } => {
                let by_type = solve_types(possible_types.as_ref(), ctx.parent_types);
                directives.iter().fold(by_type, |result, directive| result.and(directive.solve(ctx.variables)))
            }
            Self::And(both) => both.first.solve(ctx).and(both.second.solve(ctx)),
        }
    }

    /// Also requires one of these types. Gives `Drop` if no type is left that meets the earlier type condition.
    pub fn narrow_types(&self, types: &MaskedSet<Name>) -> Self {
        match self {
            Self::Unconstrained => {
                Self::Conditions { directives: Directives::default(), possible_types: Some(types.clone()) }
            }
            Self::Drop => Self::Drop,
            Self::Conditions { directives, possible_types } => {
                let narrowed = match possible_types {
                    None => types.clone(),
                    Some(current) => current.intersect(types),
                };
                if possible_types.is_some() && narrowed.is_empty() {
                    return Self::Drop;
                }
                Self::Conditions { directives: directives.clone(), possible_types: Some(narrowed) }
            }
            Self::And(both) => both.first.narrow_types(types).and(both.second.narrow_types(types)),
        }
    }

    /// Also requires an object type that is, implements or is a member of `type_name`. Fails if the schema does
    /// not know the type.
    pub fn narrow_to_impls(&self, type_name: &str, schema: &EngineSchema) -> Result<Self, Error> {
        Ok(self.narrow_types(schema.rels().possible_object_types(type_name)?))
    }

    /// Forgets the types, but not the directives.
    pub fn clear_types(&self) -> Self {
        match self {
            Self::Unconstrained => Self::Unconstrained,
            Self::Drop => Self::Drop,
            Self::Conditions { directives, .. } => {
                Self::Conditions { directives: directives.clone(), possible_types: None }
            }
            Self::And(both) => both.first.clear_types().and(both.second.clear_types()),
        }
    }

    /// Adds a `@skip` or `@include`; other directives change nothing.
    ///
    /// Gives `Drop` if the directive has a literal condition that is never met, or if the same variable is
    /// already used by a directive of the other kind. Fails if the condition of the directive is neither a
    /// boolean nor a variable.
    pub fn with_directive(&self, directive: &Directive) -> Result<Self, Error> {
        let nothing = Directives::default();
        let (directives, possible_types) = match self {
            Self::Drop => return Ok(Self::Drop),
            Self::And(both) => {
                return Ok(both.first.with_directive(directive)?.and(both.second.with_directive(directive)?))
            }
            Self::Unconstrained => (&nothing, &None),
            Self::Conditions { directives, possible_types } => (directives, possible_types),
        };
        let Some(added) = ConditionalDirective::from_directive(directive)? else { return Ok(self.clone()) };
        // `@skip` and `@include` with the same variable can never both be met.
        let contradicts = |other: &ConditionalDirective| {
            let variable = other.variable_name();
            variable.is_some() && variable == added.variable_name() && other.is_skip != added.is_skip
        };
        if added.solve(None).is_drop() || directives.iter().any(contradicts) {
            return Ok(Self::Drop);
        }
        if directives.iter().any(|other| *other == added) {
            return Ok(self.clone());
        }
        Ok(Self::Conditions { directives: directives.with(added), possible_types: possible_types.clone() })
    }

    /// Adds each directive with `with_directive`. Fails at the first one that is invalid.
    pub fn with_directives(&self, directives: &[Node<Directive>]) -> Result<Self, Error> {
        directives.iter().try_fold(self.clone(), |constraints, directive| constraints.with_directive(directive))
    }

    /// Both constraints apply. `Drop` wins, and `Unconstrained` leaves the other side as it is.
    pub fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Drop, _) | (_, Self::Drop) => Self::Drop,
            (Self::Unconstrained, other) | (other, Self::Unconstrained) => other,
            (first, second) => Self::And(Arc::new(Both { first, second })),
        }
    }
}

/// Compares the types a selection applies to with the types the parent may have. Without either, or with no
/// parent types, nothing is ruled out.
fn solve_types(possible: Option<&MaskedSet<Name>>, parents: Option<&MaskedSet<Name>>) -> Resolution {
    let (Some(possible), Some(parents)) = (possible, parents) else { return Resolution::Collect };
    if parents.is_empty() {
        return Resolution::Collect;
    }
    match parents.intersect(possible).size() {
        0 => Resolution::Drop,
        matches if matches == parents.size() => Resolution::Collect,
        _ => Resolution::Unsolved,
    }
}

/// Whether this is `@skip` or `@include`.
pub fn is_conditional_directive(directive: &Directive) -> bool {
    directive.name == "skip" || directive.name == "include"
}

/// The variable that a `@skip` or `@include` depends on, if any. `None` for other directives and for literal
/// conditions. Fails if the condition is neither a boolean nor a variable.
pub fn conditional_directive_variable_name(directive: &Directive) -> Result<Option<Name>, Error> {
    let directive = ConditionalDirective::from_directive(directive)?;
    Ok(directive.and_then(|directive| directive.variable_name().cloned()))
}

/// A `@skip` or `@include`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionalDirective {
    /// The `if` argument.
    condition: Condition,
    /// `true` for `@skip`, `false` for `@include`.
    is_skip: bool,
}
/// The `if` argument of a conditional directive.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Condition {
    /// A boolean written in the document.
    Literal(bool),
    /// The name of a variable of the operation.
    Variable(Name),
}

impl ConditionalDirective {
    /// Reads a `@skip` or `@include`. `None` for other directives. Fails if `if` is missing, or is neither a
    /// boolean nor a variable.
    fn from_directive(directive: &Directive) -> Result<Option<Self>, Error> {
        if !is_conditional_directive(directive) {
            return Ok(None);
        }
        let condition = match directive.specified_argument_by_name("if").map(|value| &**value) {
            Some(Value::Boolean(value)) => Condition::Literal(*value),
            Some(Value::Variable(name)) => Condition::Variable(name.clone()),
            _ => {
                let message = "`ifValue` must be either a BooleanValue or VariableReference";
                return Err(InvalidArgumentError(message.into()).into());
            }
        };
        Ok(Some(Self { condition, is_skip: directive.name == "skip" }))
    }

    /// The variable in the condition, if it is not a literal.
    fn variable_name(&self) -> Option<&Name> {
        match &self.condition {
            Condition::Variable(name) => Some(name),
            Condition::Literal(_) => None,
        }
    }

    /// `Unsolved` if the condition is a variable that is not in `variables`. A variable that is null counts as
    /// false: the specification skips a selection only if the value is true, and includes it only then.
    fn solve(&self, variables: Option<&JsonMap>) -> Resolution {
        let condition = match &self.condition {
            Condition::Literal(value) => Some(*value),
            Condition::Variable(name) => variables.and_then(|values| match values.get(name.as_str())? {
                JsonValue::Null => Some(false),
                value => value.as_bool(),
            }),
        };
        match condition {
            None => Resolution::Unsolved,
            Some(value) if value == self.is_skip => Resolution::Drop,
            Some(_) => Resolution::Collect,
        }
    }
}
