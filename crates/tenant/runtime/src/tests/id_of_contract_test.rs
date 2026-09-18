// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/idof/IdOfContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 10
pub trait IdOfContractTest {
    fn codec(&self) -> Inferred { GlobalIDCodecDefault }
    fn alice_id(&self) -> String { self.codec.serialize("User".to_owned(), "alice@yahoo.com".to_owned()) }
    fn bob_id(&self) -> String { self.codec.serialize("User".to_owned(), "bob@hotmail.com".to_owned()) }
    fn bad_id(&self) -> String { self.codec.serialize("BadType".to_owned(), "123".to_owned()) }
    fn bad_entity_id(&self) -> String { self.codec.serialize("BadEntityType".to_owned(), "123".to_owned()) }
    fn id_of_directive_works_when_a_valid_user_id_is_used(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 78").trim_indent()).todo!("translate CallExpression at Kotlin line 86");
    }
    fn typed_id_resolver_outputs_serialize_and_plain_i_ds_stay_strings(&self) {
        execute("{ userID userIDs nullableUserID plainID }".to_owned()).todo!("translate CallExpression at Kotlin line 98");
    }
    fn id_from_input_type_works(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 111").trim_indent()).todo!("translate CallExpression at Kotlin line 123");
    }
    fn polymorphic_arguments_work(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 138").trim_indent()).todo!("translate CallExpression at Kotlin line 150");
    }
    fn id_of_directive_throws_the_correct_error_message_when_a_syntactically_incorrect_global_id(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 165").trim_indent()).todo!("translate CallExpression at Kotlin line 173");
    }
    fn polymorphic_given_non_entity(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 192").trim_indent()).todo!("translate CallExpression at Kotlin line 204");
    }
    fn polymorphic_given_non_user(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 217").trim_indent()).todo!("translate CallExpression at Kotlin line 229");
    }
}
