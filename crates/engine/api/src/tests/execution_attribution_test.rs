// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/ExecutionAttributionTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct ExecutionAttributionTest {

}

impl ExecutionAttributionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn default_should_have_null_type_and_name(&self) {
        assert_eq!(None, ExecutionAttribution::default::type_);
        assert_eq!(None, ExecutionAttribution::default::name);
    }

    pub fn from_operation_with_name_should_create_operation_attribution(&self) {
        let result = ExecutionAttribution::from_operation("myOperation".to_owned());
        assert_eq!(ExecutionAttribution::type_::operation, result.type_);
        assert_eq!("myOperation".to_owned(), result.name);
    }

    pub fn from_operation_with_null_name_should_return_default(&self) {
        let result = ExecutionAttribution::from_operation(None);
        assert_same(ExecutionAttribution::default, result);
    }

    pub fn from_resolver_should_create_resolver_attribution(&self) {
        let result = ExecutionAttribution::from_resolver("myResolver".to_owned());
        assert_eq!(ExecutionAttribution::type_::resolver, result.type_);
        assert_eq!("myResolver".to_owned(), result.name);
    }

    pub fn from_policy_check_should_create_policy_check_attribution(&self) {
        let result = ExecutionAttribution::from_policy_check("myPolicyCheck".to_owned());
        assert_eq!(ExecutionAttribution::type_::policy_check, result.type_);
        assert_eq!("myPolicyCheck".to_owned(), result.name);
    }

    pub fn from_variables_resolver_should_create_variables_resolver_attribution(&self) {
        let result = ExecutionAttribution::from_variables_resolver("myVariablesResolver".to_owned());
        assert_eq!(ExecutionAttribution::type_::variables_resolver, result.type_);
        assert_eq!("myVariablesResolver".to_owned(), result.name);
    }

    pub fn root_field_reference_options_default_to_default_attribution(&self) {
        assert_same(ExecutionAttribution::default, ResolveRootFieldReferenceOptions::default::attribution);
    }

    pub fn root_field_reference_options_preserve_explicit_attribution(&self) {
        let attribution = ExecutionAttribution::from_resolver("myResolver".to_owned());
        assert_same(attribution, ResolveRootFieldReferenceOptions::new(attribution)::attribution);
    }

    pub fn to_tag_string_should_work_with_all_attribution_types(&self) {
        ExecutionAttribution::type_::values()::todo!("translate CallExpression at Kotlin line 73");
    }

    pub fn to_tag_string_returns_the_same_instance_on_every_call(&self) {
        let attribution = ExecutionAttribution::from_resolver("myResolver".to_owned());
        assert_same(attribution.to_tag_string(), attribution.to_tag_string());
        assert_eq!(None, ExecutionAttribution::default::to_tag_string());
    }
}
