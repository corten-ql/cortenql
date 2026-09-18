// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/constraints/Constraints.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_utils::masked_set::MaskedSet;

// Kotlin line 14
pub trait Constraints {
    fn solve(&self, ctx: Ctx) -> Resolution;
    fn narrow_types(&self, possible_types: MaskedSet<GraphQLObjectType>) -> Constraints;
    fn clear_types(&self) -> Constraints;
    fn narrow_to_impls(&self, type_: GraphQLCompositeType, schema: EngineSchema) -> Constraints { narrow_types(schema.rels.possible_object_types(type_)) }
    fn with_directive(&self, directive: Directive) -> Constraints;
    fn with_directives(&self, directives: Vec<Directive>) -> Constraints { directives.todo!("translate CallExpression at Kotlin line 79") }
    fn and(&self, other: Constraints) -> Constraints { todo!("translate WhenExpression at Kotlin line 83") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraints_Resolution {
    Drop,
    Collect,
    Unsolved
}

#[derive(Debug, Clone, PartialEq)]
pub struct Constraints_Ctx {
    pub variables: Option<CoercedVariables>,
    pub parent_types: Option<MaskedSet<GraphQLObjectType>>,
}

impl Constraints_Ctx {
    pub fn new(variables: Option<CoercedVariables>, parent_types: Option<MaskedSet<GraphQLObjectType>>) -> Self {
        Self { variables, parent_types }
    }
}

pub struct Constraints_Ctx_Companion {
    pub empty: Ctx,
}

impl Constraints_Ctx_Companion {
    pub fn new() -> Self {
        Self { empty: Ctx::new(None, None) }
    }
}

pub trait Constraints_IfValue {

}

pub struct Constraints_IfValue_True {

}

impl Constraints_IfValue_True {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct Constraints_IfValue_False {

}

impl Constraints_IfValue_False {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct Constraints_IfValue_Variable {
    pub name: String,
}

impl Constraints_IfValue_Variable {
    pub fn new(name: String) -> Self {
        Self { name }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Constraints_ConditionalDirective {
    pub if_value: IfValue,
    pub is_skip: bool,
    pub variable_name: Option<String>,
}

impl Constraints_ConditionalDirective {
    pub fn new(if_value: IfValue, is_skip: bool) -> Self {
        Self { if_value, is_skip, variable_name: todo!("derive property at Kotlin line 101") }
    }

    pub fn solve(&self, variables: Option<CoercedVariables>) -> Resolution { todo!("translate WhenExpression at Kotlin line 104") }

    fn solve(&self, skip_if_value: bool) -> Resolution { if todo!("translate BinaryExpression at Kotlin line 117") {
        Resolution::collect;
    } else {
        Resolution::drop;
    } }
}

pub struct Constraints_ConditionalDirective_Companion {

}

impl Constraints_ConditionalDirective_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_directive(&self, dir: Directive) -> Option<ConditionalDirective> { todo!("translate WhenExpression at Kotlin line 125") }
}

pub struct Constraints_Companion {
    pub unconstrained: Constraints,
    pub drop: Constraints,
}

impl Constraints_Companion {
    pub fn new() -> Self {
        Self { unconstrained: todo!("translate ObjectLiteralExpression at Kotlin line 147"), drop: todo!("translate ObjectLiteralExpression at Kotlin line 157") }
    }

    pub fn is_conditional_directive(&self, directive: Directive) -> bool { directive.name == SkipDirective::name || directive.name == IncludeDirective::name }

    pub fn conditional_directive_variable_name(&self, directive: Directive) -> Option<String> { todo!("translate SafeQualifiedExpression at Kotlin line 171") }

    pub fn invoke(&self, directives: Vec<Directive>, possible_types: Vec<GraphQLObjectType>) -> Constraints { Constraints::new(directives, MaskedSet::new(possible_types)) }

    pub fn invoke(&self, directives: Vec<Directive>, possible_types: Option<MaskedSet<GraphQLObjectType>>) -> Constraints {
        let cds = directives.map_not_null(todo!("translate CallableReferenceExpression at Kotlin line 308"));
        return if cds.is_empty() && possible_types == None {
            self.unconstrained;
        } else {
            Impl::new(vec![], possible_types)::with_directives(directives);
        };
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Constraints_Companion_Impl {
    pub directives: Vec<ConditionalDirective>,
    pub possible_types: Option<MaskedSet<GraphQLObjectType>>,
}

impl Constraints_Companion_Impl {
    pub fn new(directives: Vec<ConditionalDirective>, possible_types: Option<MaskedSet<GraphQLObjectType>>) -> Self {
        Self { directives, possible_types }
    }

    pub fn solve(&self, ctx: Ctx) -> Resolution {
        let type_resolution = solve_types(ctx);
        let resolutions = self.directives.todo!("translate CallExpression at Kotlin line 189");
        return if todo!("translate BinaryExpression at Kotlin line 193") {
            Resolution::drop;
        } else { if todo!("translate BinaryExpression at Kotlin line 195") {
            Resolution::unsolved;
        } else {
            Resolution::collect;
        } };
    }

    fn solve_types(&self, ctx: Ctx) -> Resolution {
        if self.possible_types == None { return Resolution::collect };
        if ctx.parent_types == None { return Resolution::collect };
        if ctx.parent_types.is_empty() { return Resolution::collect };
        let type_matches = ctx.parent_types.intersect(self.possible_types).len();
        return todo!("translate WhenExpression at Kotlin line 218");
    }

    pub fn narrow_types(&self, possible_types: MaskedSet<GraphQLObjectType>) -> Constraints { if self.possible_types == None {
        copy(possible_types);
    } else {
        let new_possible_types = self.possible_types.intersect(possible_types);
        if new_possible_types.is_empty() {
            Drop;
        } else { if new_possible_types == self.possible_types {
            self;
        } else {
            copy(new_possible_types);
        } };
    } }

    pub fn clear_types(&self) -> Constraints { if self.possible_types == None { self } else { copy(None) } }

    pub fn with_directive(&self, directive: Directive) -> Constraints {
        let cd = ConditionalDirective::from_directive(directive).unwrap_or_else(|| return self);
        if cd.solve(None) == Resolution::drop {
            return Drop;
        };
        todo!("translate SafeQualifiedExpression at Kotlin line 261");
        return copy(self.directives + cd);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Constraints_Companion_AndConstraints {
    pub left: Constraints,
    pub right: Constraints,
}

impl Constraints_Companion_AndConstraints {
    pub fn new(left: Constraints, right: Constraints) -> Self {
        Self { left, right }
    }

    pub fn solve(&self, ctx: Ctx) -> Resolution {
        let left_resolution = self.left.solve(ctx);
        if left_resolution == Resolution::drop { return Resolution::drop };
        let right_resolution = self.right.solve(ctx);
        if right_resolution == Resolution::drop { return Resolution::drop };
        return if left_resolution == Resolution::unsolved || right_resolution == Resolution::unsolved {
            Resolution::unsolved;
        } else {
            Resolution::collect;
        };
    }

    pub fn narrow_types(&self, possible_types: MaskedSet<GraphQLObjectType>) -> Constraints { self.left.narrow_types(possible_types).and(self.right.narrow_types(possible_types)) }

    pub fn clear_types(&self) -> Constraints { self.left.clear_types().and(self.right.clear_types()) }

    pub fn with_directive(&self, directive: Directive) -> Constraints { self.left.with_directive(directive).and(self.right.with_directive(directive)) }
}
