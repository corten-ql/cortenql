// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/mapping/JsonDomainTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::execution_context_mocks::MockExecutionContext;
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::type_::Type;
use crate::tests::api_test_schema::ApiTestSchema;
use crate::input::Input;
use crate::object::Object;
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_mapping::ir::IR;
use vd_shared_mapping::tests::domain_validator::DomainValidator;

// Kotlin line 26
pub struct JsonDomainTest {
    schema: Inferred,
    internal: Inferred,
    execution_context: Inferred,
    domain: Inferred,
    validator: Inferred,
    is_introspection_type: bool,
    object_types: Inferred,
    input_object_types: Inferred,
}

impl JsonDomainTest {
    pub fn new() -> Self {
        Self { schema: ApiTestSchema::schema, internal: MockInternalContext::create(self.schema, "viaduct.api.testschema".to_owned()), execution_context: MockExecutionContext::new(self.internal), domain: JsonDomain::new(self.execution_context), validator: DomainValidator::new(self.domain, self.schema.schema, random_source), is_introspection_type: todo!("derive property at Kotlin line 34"), object_types: self.schema.schema.all_types_as_list.todo!("translate CallExpression at Kotlin line 37"), input_object_types: self.schema.schema.all_types_as_list.todo!("translate CallExpression at Kotlin line 39") }
    }

    pub fn json_domain_roundtrips_arbitrary_ir(&self) {
        self.validator.check_all();
    }

    pub fn json_domain_for_type_can_parse_values_for_object_types_without___typename_keys(&self) { todo!("translate CallExpression at Kotlin line 48") }

    pub fn json_domain_for_type_can_parse_values_for_input_object_types_without___typename_keys(&self) { todo!("translate CallExpression at Kotlin line 60") }

    pub fn json_domain_for_selection_set_converts_simple_aliased_values(&self) {
        let domain = JsonDomain::for_selection_set(self.execution_context, mk_selection_set(self.schema, O1::reflection, "myId: id, myStringField:stringField".to_owned()));
        assert_eq!(IR::value::Object::new(O1::reflection::name, todo!("translate BinaryExpression at Kotlin line 81")), domain.conv(todo!("translate StringTemplateExpression at Kotlin line 82")));
    }

    pub fn json_domain_can_parse_values_with_a___typename_key(&self) { todo!("translate CallExpression at Kotlin line 88") }

    pub fn json_domain_throws_tenant_usage_exception_when___typename_is_a_non_object_ish_type(&self) { todo!("translate CallExpression at Kotlin line 98") }

    pub fn json_domain_throws_tenant_usage_exception_when___typename_is_missing(&self) {
        let result = todo!("translate CallExpression at Kotlin line 117");
        let exception = result.exception_or_null();
        todo!("translate CallExpression at Kotlin line 119");
        todo!("translate CallExpression at Kotlin line 122");
    }
}
