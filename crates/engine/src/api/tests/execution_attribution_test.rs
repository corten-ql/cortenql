use crate::api::execution_attribution::{AttributionType, ExecutionAttribution};
use crate::api::options::{ResolveRootFieldReferenceOptions, ResolveSelectionSetOptions};

#[test]
fn default_is_empty() {
    let default = ExecutionAttribution::default();
    assert_eq!((None, None, None), (default.attribution_type(), default.name(), default.to_tag_string()));
    assert_eq!(default, ExecutionAttribution::from_operation(None));
    assert_eq!(default, ResolveRootFieldReferenceOptions::default().attribution);
    assert_eq!(default, ResolveSelectionSetOptions::mutation().attribution);
}
#[test]
fn types_names_and_tags() {
    for (attribution, expected_type, tag) in [
        (ExecutionAttribution::from_operation(Some("foo")), AttributionType::Operation, "OPERATION:foo"),
        (ExecutionAttribution::from_resolver("foo"), AttributionType::Resolver, "RESOLVER:foo"),
        (ExecutionAttribution::from_policy_check("foo"), AttributionType::PolicyCheck, "POLICY_CHECK:foo"),
        (
            ExecutionAttribution::from_variables_resolver("foo"),
            AttributionType::VariablesResolver,
            "VARIABLES_RESOLVER:foo",
        ),
    ] {
        assert_eq!(Some(expected_type), attribution.attribution_type());
        assert_eq!(Some("foo"), attribution.name());
        assert_eq!(Some(tag), attribution.to_tag_string());
    }
}
