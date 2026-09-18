// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/common/ConfigTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 19
pub struct ConfigTest {

}

impl ConfigTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn config_plus_validates_entries(&self) { todo!("translate CallExpression at Kotlin line 22") }

    pub fn config_plus_config_overrides_values(&self) {
        let k1 = ConfigKey::new(1, Unvalidated);
        let k2 = ConfigKey::new(2, Unvalidated);
        let c1 = Config::default + (todo!("translate BinaryExpression at Kotlin line 44")) + (todo!("translate BinaryExpression at Kotlin line 44"));
        let c2 = Config::default + (todo!("translate BinaryExpression at Kotlin line 45"));
        let combined = c1 + c2;
        assert_eq!(111, combined[k1]);
        assert_eq!(22, combined[k2]);
    }

    pub fn config_get_with_missing_key_returns_default_value(&self) { todo!("translate CallExpression at Kotlin line 54") }

    pub fn config_get_with_present_key_returns_configured_value(&self) { todo!("translate CallExpression at Kotlin line 63") }

    pub fn weight_validator_rejects_values_outside_of_0_and_1(&self) { todo!("translate CallExpression at Kotlin line 73") }

    pub fn compounding_weight_validator_rejects_invalid_values(&self) { todo!("translate CallExpression at Kotlin line 93") }

    pub fn int_validator_rejects_values_outside_of_range(&self) { todo!("translate CallExpression at Kotlin line 123") }

    pub fn int_range_validator_rejects_values_outside_of_domain(&self) { todo!("translate CallExpression at Kotlin line 144") }

    pub fn unvalidated_accepts_all_values(&self) { todo!("translate CallExpression at Kotlin line 167") }
}
