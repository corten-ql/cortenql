// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/common/Config.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct Config {
    map: HashMap<ConfigKey<KotlinAny>, Option<KotlinAny>>,
}

impl Config {
    pub fn new(map: HashMap<ConfigKey<KotlinAny>, Option<KotlinAny>>) -> Self {
        Self { map }
    }

    pub fn get<T>(&self, key: ConfigKey<T>) -> T { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 21").unwrap_or_else(|| key.default) }

    pub fn plus<T>(&self, pair: (ConfigKey<T>, T)) -> Config { validate_or_throw(pair.first.validate, pair.second).todo!("translate CallExpression at Kotlin line 30") }

    pub fn plus(&self, overrides: Config) -> Config { Config::new(self.map + overrides.map) }
}

pub struct Config_Companion {
    pub default: Inferred,
}

impl Config_Companion {
    pub fn new() -> Self {
        Self { default: Config::new(HashMap::new()) }
    }

    pub fn validate_or_throw<T>(&self, validator: Validator<T>, t: T) {
        todo!("translate SafeQualifiedExpression at Kotlin line 45");
    }
}

// Kotlin line 52
pub struct InvalidConfigValue {
    pub msg: String,
    pub value: Option<KotlinAny>,
}

impl InvalidConfigValue {
    pub fn new(msg: String, value: Option<KotlinAny>) -> Self {
        Self { msg, value }
    }
}

// Kotlin line 57
pub type Validator<T> = Box<dyn Fn(T) -> Option<String>>;

// Kotlin line 60
pub struct WeightValidator {

}

impl WeightValidator {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, x: f64) -> Option<String> { if todo!("translate BinaryExpression at Kotlin line 65") {
        "Value must be between 0.0 and 1.0".to_owned();
    } else {
        None;
    } }
}

// Kotlin line 72
#[derive(Debug, Clone, PartialEq)]
pub struct CompoundingWeight {
    pub weight: f64,
    pub max: i32,
}

impl CompoundingWeight {
    pub fn new(weight: f64, max: i32) -> Self {
        Self { weight, max }
    }
}

pub struct CompoundingWeight_Companion {
    pub never: CompoundingWeight,
    pub once: CompoundingWeight,
    pub always: CompoundingWeight,
}

impl CompoundingWeight_Companion {
    pub fn new() -> Self {
        Self { never: CompoundingWeight::new(0.0, 0), once: CompoundingWeight::new(1.0, 1), always: CompoundingWeight::new(1.0, Int::max_value) }
    }
}

// Kotlin line 98
pub struct CompoundingWeightValidator {

}

impl CompoundingWeightValidator {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, x: CompoundingWeight) -> Option<String> {
        if !(0 ..= Int::max_value).contains(x.max) {
            return "Maximum must be in 0..Int.MAX_VALUE".to_owned();
        };
        return WeightValidator::invoke(x.weight);
    }
}

// Kotlin line 111
pub struct IntValidator {
    pub domain: IntRange,
}

impl IntValidator {
    pub fn new(domain: IntRange) -> Self {
        Self { domain }
    }

    pub fn invoke(&self, x: i32) -> Option<String> { if !self.domain.contains(x) {
        todo!("translate StringTemplateExpression at Kotlin line 119");
    } else {
        None;
    } }
}

// Kotlin line 125
pub struct IntRangeValidator {
    pub domain: IntRange,
}

impl IntRangeValidator {
    pub fn new(domain: IntRange) -> Self {
        Self { domain }
    }

    pub fn invoke(&self, x: IntRange) -> Option<String> { if self.domain.first > x.first || self.domain.last < x.last {
        todo!("translate StringTemplateExpression at Kotlin line 134");
    } else { if x.is_empty() {
        format!("Range must not be empty, got {}", x);
    } else {
        None;
    } } }
}

// Kotlin line 142
pub struct Unvalidated {

}

impl Unvalidated {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, t: KotlinAny) -> Option<String> { None }
}

// Kotlin line 149
pub struct ConfigKey<T> {
    pub default: T,
    pub validate: Validator<T>,
}

impl<T> ConfigKey<T> {
    pub fn new(default: T, validate: Validator<T>) -> Self {
        Self { default, validate }
    }
}
