// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/timer/Timer.kt
use std::time::Instant;

use vd_shared_errors::throwable::Throwable;

/// Records how long nested tasks take.
#[derive(Debug, Default)]
pub struct Timer {
    timings: Vec<String>,
    context: Vec<String>,
}

impl Timer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs `block` and records its duration. The block gets the timer back so it can time
    /// nested tasks, which are reported as `outer > inner`.
    pub fn time<T>(&mut self, task_name: &str, block: impl FnOnce(&mut Self) -> T) -> T {
        self.context.push(task_name.to_owned());
        let start = Instant::now();
        let result = block(self);
        let elapsed = start.elapsed().as_millis();
        self.timings.push(format!("{}: {elapsed}", self.context.join(" > ")));
        self.context.pop();
        result
    }

    /// Always fails. The error message is the report.
    pub fn report_via_exception(&self) -> Result<(), Throwable> {
        Err(Throwable::message(format!("Timings (ms):\n{}", self.timings.join("\n"))))
    }
}

#[cfg(test)]
mod tests {
    use super::Timer;

    #[test]
    fn reports_nested_tasks_in_completion_order() {
        let mut timer = Timer::new();
        let result = timer.time("outer", |t| t.time("inner", |_| 1) + 1);
        assert_eq!(2, result);
        let report = timer.report_via_exception().unwrap_err().to_string();
        let names: Vec<&str> = report.lines().skip(1).map(|l| l.split(": ").next().unwrap()).collect();
        assert_eq!(vec!["outer > inner", "outer"], names);
        assert!(report.contains("Timings (ms):"));
    }
}
