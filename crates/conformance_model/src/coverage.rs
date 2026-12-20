//! Counts how often the cases of a property exercised each feature, so that a property can prove that its cases
//! were interesting.
//!
//! The reference executor reports a feature when it has a part in the response, not when the document merely
//! contains it. `@skip` on a field of a fragment that never applies does not count.
use std::collections::BTreeMap;
use std::fmt;

/// For each feature, the number of cases that exercised it.
#[derive(Debug, Clone, Default)]
pub struct Coverage {
    cases: usize,
    features: BTreeMap<String, usize>,
}
impl Coverage {
    /// Adds a case with the features that it exercised.
    pub fn add<'a>(&mut self, features: impl IntoIterator<Item = &'a str>) {
        self.cases += 1;
        for feature in features {
            *self.features.entry(feature.to_owned()).or_default() += 1;
        }
    }
    /// The number of cases.
    pub fn cases(&self) -> usize {
        self.cases
    }
    /// The number of cases with the feature.
    pub fn count(&self, feature: &str) -> usize {
        self.features.get(feature).copied().unwrap_or_default()
    }
    /// Lists every feature that fewer cases exercised than required. The requirements are percentages of the cases.
    pub fn check(&self, required: &[(&str, usize)]) -> Result<(), String> {
        let is_missing = |(feature, percent): &&(&str, usize)| self.count(feature) * 100 < percent * self.cases;
        let missing = required.iter().filter(is_missing);
        let missing = missing.map(|(feature, percent)| format!("{feature} {} of {percent}%", self.count(feature)));
        let missing: Vec<_> = missing.collect();
        if self.cases == 0 || !missing.is_empty() {
            return Err(format!("{} cases did not exercise enough of: {}", self.cases, missing.join(", ")));
        }
        Ok(())
    }
}
impl fmt::Display for Coverage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} cases", self.cases)?;
        self.features.iter().try_for_each(|(feature, count)| write!(f, ", {feature} {count}"))
    }
}
