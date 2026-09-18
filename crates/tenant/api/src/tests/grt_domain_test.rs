// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/mapping/GRTDomainTest.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use crate::key_mapping::KeyMapping;
use crate::object_base::ObjectBase;
use crate::object_base_test_helpers::put_with_alias;
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::tests::execution_context_mocks::execution_context;
use crate::tests::api_test_schema::ApiTestSchema;
use crate::grt::GRT;
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::tests::extensions::engine_objects_are_equivalent;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_mapping::ir::IR;
use vd_shared_mapping::tests::domain_validator::DomainValidator;

// Kotlin line 29
pub struct GRTDomainTest {
    schema: Inferred,
    internal_context: Inferred,
    execution_context: Inferred,
    domain: Inferred,
    validator: Inferred,
}

impl GRTDomainTest {
    pub fn new() -> Self {
        Self { schema: ApiTestSchema::schema, internal_context: MockInternalContext::create(self.schema, "viaduct.api.testschema".to_owned()), execution_context: self.internal_context.execution_context, domain: GRTDomain::new(self.execution_context), validator: DomainValidator::new(self.domain, self.schema.schema, todo!("translate CallableReferenceExpression at Kotlin line 36"), random_source) }
    }

    pub fn grt_domain_roundtrips_arbitrary_ir(&self) {
        self.validator.check_all();
    }

    pub fn grt_domain_roundtrips_output_objects(&self) {
        self.validator.assert!(Scalars::Builder::new(self.execution_context)::boolean(true)::byte(Byte::max_value)::short(Short::max_value)::int(Int::max_value)::float(Double::max_value)::json("{}".to_owned())::string("str".to_owned())::id("ID".to_owned())::date(LocalDate::max)::date_time(Instant::max)::time(OffsetTime::max)::build());
    }

    pub fn grt_domain_roundtrips_input_objects(&self) {
        self.validator.assert!(Input1::Builder::new(self.execution_context)::string_field("str".to_owned())::int_field(Int::max_value)::non_null_string_field("str2".to_owned())::list_field(vec![E1::a, E1::b])::nested_list_field(vec![vec![E1::a], vec![E1::b, E1::b]])::input_field(Input2::Builder::new(self.execution_context)::string_field("str".to_owned())::id1("id".to_owned())::id2(GlobalID::new(TestUser::reflection, "1".to_owned()))::build())::build());
    }

    pub fn grt_domain_for_selection_set_converts_simple_aliases(&self) {
        let domain = GRTDomain::for_selection_set(self.execution_context, mk_selection_set(self.schema, O1::reflection, "x:stringField".to_owned()));
        assert_eq!(IR::value::Object::new(O1::reflection::name, todo!("translate BinaryExpression at Kotlin line 100")), domain.conv(O1::Builder::new(self.execution_context)::put_with_alias("stringField".to_owned(), "x".to_owned(), "VALUE".to_owned())::build()));
    }

    pub fn grt_domain_for_selection_set_converts_simple_aliases_with_key_mapping(&self) {
        let domain = GRTDomain::for_selection_set(self.execution_context, mk_selection_set(self.schema, O1::reflection, "x:stringField".to_owned()), KeyMapping::field_name_to_selection);
        assert_eq!(IR::value::Object::new(O1::reflection::name, todo!("translate BinaryExpression at Kotlin line 125")), domain.conv(O1::Builder::new(self.execution_context)::string_field("VALUE".to_owned())::build()));
    }

    pub fn grt_domain_throws_tenant_usage_exception_for_unsupported_grt_type(&self) {
        let unsupported_grt = todo!("translate ObjectLiteralExpression at Kotlin line 138");
        let untyped_domain = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 140");
        let result = todo!("translate CallExpression at Kotlin line 141");
        let exception = result.exception_or_null();
        todo!("translate CallExpression at Kotlin line 143");
        todo!("translate CallExpression at Kotlin line 146");
    }

    pub fn grtd_omain_for_type_converts_simple_values(&self) {
        let domain = GRTDomain::for_type(self.execution_context);
        assert_eq!(IR::value::Object::new(O1::reflection::name, todo!("translate BinaryExpression at Kotlin line 157")), domain.conv(O1::Builder::new(self.execution_context)::string_field("VALUE".to_owned())::build()));
    }
}

// Kotlin line 168
fn grts_equal(expected: Option<KotlinAny>, actual: Option<KotlinAny>) -> bool { todo!("translate WhenExpression at Kotlin line 172") }
