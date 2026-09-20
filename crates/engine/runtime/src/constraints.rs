//! Conditions under which a selection is executed. They tell early that a selection can be skipped.
use std::sync::Arc;

use apollo_compiler::ast::{Directive, Value};
use apollo_compiler::{Name, Node};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::JsonMap;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};
use vd_shared_utils::masked_set::MaskedSet;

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
    pub variables: Option<&'a JsonMap>,
    /// The object types that the parent object may have.
    pub parent_types: Option<&'a MaskedSet<Name>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraints {
    Unconstrained,
    Drop,
    Conditions {
        directives: Vec<ConditionalDirective>,
        /// The object types the selection applies to. `None` means all.
        possible_types: Option<MaskedSet<Name>>,
    },
    And(Arc<(Constraints, Constraints)>),
}

impl Constraints {
    /// Directives other than `@skip` and `@include` are ignored.
    pub fn new(directives: &[Node<Directive>], possible_types: Option<MaskedSet<Name>>) -> Result<Self, Throwable> {
        if possible_types.is_none() && !directives.iter().any(|directive| is_conditional_directive(directive)) {
            return Ok(Self::Unconstrained);
        }
        Self::Conditions { directives: Vec::new(), possible_types }.with_directives(directives)
    }

    pub fn solve(&self, ctx: Ctx<'_>) -> Resolution {
        match self {
            Self::Unconstrained => Resolution::Collect,
            Self::Drop => Resolution::Drop,
            Self::Conditions { directives, possible_types } => {
                let by_type = solve_types(possible_types.as_ref(), ctx.parent_types);
                directives.iter().fold(by_type, |result, directive| result.and(directive.solve(ctx.variables)))
            }
            Self::And(both) => both.0.solve(ctx).and(both.1.solve(ctx)),
        }
    }

    /// Also requires one of these types.
    pub fn narrow_types(&self, types: &MaskedSet<Name>) -> Self {
        match self {
            Self::Unconstrained => Self::Conditions { directives: Vec::new(), possible_types: Some(types.clone()) },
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
            Self::And(both) => both.0.narrow_types(types).and(both.1.narrow_types(types)),
        }
    }

    /// Also requires an implementation of this type.
    pub fn narrow_to_impls(&self, type_name: &str, schema: &EngineSchema) -> Result<Self, Throwable> {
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
            Self::And(both) => both.0.clear_types().and(both.1.clear_types()),
        }
    }

    /// Fails if the condition of the directive is neither a boolean nor a variable.
    pub fn with_directive(&self, directive: &Directive) -> Result<Self, Throwable> {
        let (directives, possible_types) = match self {
            Self::Drop => return Ok(Self::Drop),
            Self::And(both) => return Ok(both.0.with_directive(directive)?.and(both.1.with_directive(directive)?)),
            Self::Unconstrained => (&[][..], &None),
            Self::Conditions { directives, possible_types } => (&directives[..], possible_types),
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
        let mut directives = directives.to_vec();
        directives.push(added);
        Ok(Self::Conditions { directives, possible_types: possible_types.clone() })
    }

    pub fn with_directives(&self, directives: &[Node<Directive>]) -> Result<Self, Throwable> {
        directives.iter().try_fold(self.clone(), |constraints, directive| constraints.with_directive(directive))
    }

    /// Both constraints apply.
    pub fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Drop, _) | (_, Self::Drop) => Self::Drop,
            (Self::Unconstrained, other) | (other, Self::Unconstrained) => other,
            both => Self::And(Arc::new(both)),
        }
    }
}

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

/// The variable that a `@skip` or `@include` depends on, if any.
pub fn conditional_directive_variable_name(directive: &Directive) -> Result<Option<Name>, Throwable> {
    let directive = ConditionalDirective::from_directive(directive)?;
    Ok(directive.and_then(|directive| directive.variable_name().cloned()))
}

/// A `@skip` or `@include`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionalDirective {
    condition: Condition,
    is_skip: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
enum Condition {
    Literal(bool),
    Variable(Name),
}

impl ConditionalDirective {
    fn from_directive(directive: &Directive) -> Result<Option<Self>, Throwable> {
        if !is_conditional_directive(directive) {
            return Ok(None);
        }
        let condition = match directive.specified_argument_by_name("if").map(|value| &**value) {
            Some(Value::Boolean(value)) => Condition::Literal(*value),
            Some(Value::Variable(name)) => Condition::Variable(name.clone()),
            _ => {
                let message = "`ifValue` must be either a BooleanValue or VariableReference";
                return Err(IllegalArgumentException(message.into()).into());
            }
        };
        Ok(Some(Self { condition, is_skip: directive.name == "skip" }))
    }

    fn variable_name(&self) -> Option<&Name> {
        match &self.condition {
            Condition::Variable(name) => Some(name),
            Condition::Literal(_) => None,
        }
    }

    fn solve(&self, variables: Option<&JsonMap>) -> Resolution {
        let condition = match &self.condition {
            Condition::Literal(value) => Some(*value),
            Condition::Variable(name) => variables.and_then(|values| values.get(name.as_str())?.as_bool()),
        };
        match condition {
            None => Resolution::Unsolved,
            Some(value) if value == self.is_skip => Resolution::Drop,
            Some(_) => Resolution::Collect,
        }
    }
}
