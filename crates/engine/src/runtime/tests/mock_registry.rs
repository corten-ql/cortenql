//! Kotlin: `MockRequiredSelectionSetRegistry`.
use std::sync::Arc;

use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::selections_parser::parse_selections;
use crate::api::variables_resolver::VariablesResolver;
use crate::runtime::resolvers::dispatcher::RequiredSelectionSetRegistry;

type Variables = Vec<Arc<dyn VariablesResolver>>;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    FieldResolver,
    FieldChecker,
    TypeChecker,
}

#[derive(Default)]
pub struct MockRegistry(Vec<(Kind, String, Arc<RequiredSelectionSet>)>);
impl MockRegistry {
    fn add(mut self, kind: Kind, name: &str, on: &str, selections: &str, variables: Variables) -> Self {
        let selections = parse_selections(on, selections).unwrap();
        let required = RequiredSelectionSet::new(selections, variables, kind != Kind::FieldResolver).unwrap();
        self.0.push((kind, name.into(), Arc::new(required)));
        self
    }
    /// The coordinate is like `Type.field`.
    pub fn field_resolver(self, coordinate: &str, selections: &str, variables: Variables) -> Self {
        self.add(Kind::FieldResolver, coordinate, coordinate.split('.').next().unwrap(), selections, variables)
    }
    pub fn field_resolver_on(self, on: &str, coordinate: &str, selections: &str, variables: Variables) -> Self {
        self.add(Kind::FieldResolver, coordinate, on, selections, variables)
    }
    pub fn field_checker(self, coordinate: &str, selections: &str, variables: Variables) -> Self {
        self.add(Kind::FieldChecker, coordinate, coordinate.split('.').next().unwrap(), selections, variables)
    }
    pub fn field_checker_on(self, on: &str, coordinate: &str, selections: &str, variables: Variables) -> Self {
        self.add(Kind::FieldChecker, coordinate, on, selections, variables)
    }
    pub fn type_checker(self, type_name: &str, selections: &str, variables: Variables) -> Self {
        self.add(Kind::TypeChecker, type_name, type_name, selections, variables)
    }
    fn find(&self, kind: Kind, name: &str) -> Vec<Arc<RequiredSelectionSet>> {
        self.0.iter().filter(|entry| entry.0 == kind && entry.1 == name).map(|entry| entry.2.clone()).collect()
    }
}
impl RequiredSelectionSetRegistry for MockRegistry {
    fn for_field_resolver(&self, type_name: &str, field_name: &str) -> Vec<Arc<RequiredSelectionSet>> {
        self.find(Kind::FieldResolver, &format!("{type_name}.{field_name}"))
    }
    fn for_field_checker(&self, type_name: &str, field_name: &str) -> Vec<Arc<RequiredSelectionSet>> {
        self.find(Kind::FieldChecker, &format!("{type_name}.{field_name}"))
    }
    fn for_type_checker(&self, type_name: &str) -> Vec<Arc<RequiredSelectionSet>> {
        self.find(Kind::TypeChecker, type_name)
    }
}
