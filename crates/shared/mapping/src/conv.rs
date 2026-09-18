// Draft only. Source core/shared/mapping/src/main/kotlin/viaduct/mapping/graphql/Conv.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait Conv<From, To> {
    fn invoke(&self, from: From) -> To;
    fn invert(&self, to: To) -> From;
    fn inverse(&self) -> Conv<To, From>;
    fn and_then<NewTo>(&self, other: Conv<To, NewTo>) -> Conv<From, NewTo> { AndThen::new(self, other) }
    fn and_then<NewTo>(&self, forward: Box<dyn Fn(To) -> NewTo>, inverse: Box<dyn Fn(NewTo) -> To>) -> Conv<From, NewTo> { AndThen::new(self, Conv::new(forward, inverse)) }
    fn compose<NewFrom>(&self, other: Conv<NewFrom, From>) -> Conv<NewFrom, To> { todo!("translate BinaryExpression at Kotlin line 27") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Conv_AndThen<LFrom, LTo, RTo> {
    left: Conv<LFrom, LTo>,
    right: Conv<LTo, RTo>,
}

impl<LFrom, LTo, RTo> Conv_AndThen<LFrom, LTo, RTo> {
    pub fn new(left: Conv<LFrom, LTo>, right: Conv<LTo, RTo>) -> Self {
        Self { left, right }
    }

    pub fn invoke(&self, from: LFrom) -> RTo { right(left(from)) }

    pub fn invert(&self, to: RTo) -> LFrom { self.left.invert(self.right.invert(to)) }

    pub fn inverse(&self) -> Conv<RTo, LFrom> { AndThen::new(self.right.inverse(), self.left.inverse()) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Conv_Impl<From, To> {
    forward: Box<dyn Fn(From) -> To>,
    inverse: Box<dyn Fn(To) -> From>,
    name: Option<String>,
}

impl<From, To> Conv_Impl<From, To> {
    pub fn new(forward: Box<dyn Fn(From) -> To>, inverse: Box<dyn Fn(To) -> From>, name: Option<String>) -> Self {
        Self { forward, inverse, name }
    }

    pub fn invoke(&self, from: From) -> To { forward(from) }

    pub fn invert(&self, to: To) -> From { inverse(to) }

    pub fn inverse(&self) -> Conv<To, From> { Impl::new(self.inverse, self.forward, self.name) }

    pub fn to_string(&self) -> String { self.name.unwrap_or_else(|| todo!("translate SuperExpression at Kotlin line 51").to_string()) }
}

pub struct Conv_Identity {

}

impl Conv_Identity {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, from: Option<KotlinAny>) -> Option<KotlinAny> { from }

    pub fn invert(&self, to: Option<KotlinAny>) -> Option<KotlinAny> { to }

    pub fn inverse(&self) -> Conv<Option<KotlinAny>, Option<KotlinAny>> { self }

    pub fn to_string(&self) -> String { "Conv.identity".to_owned() }
}

pub struct Conv_Companion {

}

impl Conv_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke<From, To>(&self, forward: Box<dyn Fn(From) -> To>, inverse: Box<dyn Fn(To) -> From>, name: Option<String>) -> Conv<From, To> { Impl::new(forward, inverse, name) }

    pub fn identity<T>(&self) -> Conv<T, T> { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 78") }
}
