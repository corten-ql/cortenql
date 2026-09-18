// Ported from core/tenant/validation/src/main/kotlin/viaduct/tenant/validation/IValidator.kt
use std::error::Error;

pub type ErrorMessage = String;

/// Interface for all validators. Validators return error messages, which the
/// caller collects and reports together, instead of failing on the first one.
pub trait IValidator {
    /// Returns one message per validation error, or an empty list.
    ///
    /// `Err` is the counterpart of a Kotlin validator throwing, for example when
    /// building a scoped schema fails.
    fn validate(&self) -> Result<Vec<ErrorMessage>, Box<dyn Error + Send + Sync>>;

    fn validate_and_report_errors(&self) -> Option<ErrorMessage> {
        let name = simple_name(std::any::type_name::<Self>());
        match self.validate() {
            Err(ex) => Some(format!(
                "Running {name} failed with exception: {ex}. Stack trace: {}",
                cause_chain(ex.as_ref())
            )),
            Ok(errors) if errors.is_empty() => None,
            Ok(errors) => {
                let lines: Vec<String> = errors.iter().map(|e| format!(" - {e}")).collect();
                Some(format!(
                    "{name} validation failed with errors: \n{}",
                    lines.join("\n")
                ))
            }
        }
    }
}

fn simple_name(type_name: &str) -> &str {
    let base = type_name.split('<').next().unwrap_or(type_name);
    base.rsplit("::").next().unwrap_or(base)
}

/// Rust errors carry no stack trace, so the causes are reported in its place.
fn cause_chain(error: &(dyn Error + 'static)) -> String {
    let mut out = error.to_string();
    let mut current = error.source();
    while let Some(cause) = current {
        out.push_str("\nCaused by: ");
        out.push_str(&cause.to_string());
        current = cause.source();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed(Result<Vec<ErrorMessage>, &'static str>);
    impl IValidator for Fixed {
        fn validate(&self) -> Result<Vec<ErrorMessage>, Box<dyn Error + Send + Sync>> {
            self.0.clone().map_err(Into::into)
        }
    }

    #[test]
    fn reports_nothing_when_valid() {
        assert_eq!(None, Fixed(Ok(vec![])).validate_and_report_errors());
    }

    #[test]
    fn joins_all_errors_and_names_the_validator_through_dynamic_dispatch() {
        let v: Box<dyn IValidator> = Box::new(Fixed(Ok(vec!["a".into(), "b".into()])));
        assert_eq!(
            Some("Fixed validation failed with errors: \n - a\n - b".to_owned()),
            v.validate_and_report_errors()
        );
    }

    #[test]
    fn a_failing_validator_is_reported_instead_of_propagated() {
        let m = Fixed(Err("boom")).validate_and_report_errors().unwrap();
        assert!(m.starts_with("Running Fixed failed with exception: boom."), "{m}");
    }
}
