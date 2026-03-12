use crate::error::AppResult;
use crate::summary::{build_deterministic_summary, SummaryInput};

pub trait SummaryProvider: Send + Sync {
    fn label(&self) -> &'static str;
    fn summarize_workspace(&self, input: &SummaryInput) -> AppResult<String>;
}

#[derive(Default)]
pub struct StubSummaryProvider;

impl SummaryProvider for StubSummaryProvider {
    fn label(&self) -> &'static str {
        "deterministic-stub"
    }

    fn summarize_workspace(&self, input: &SummaryInput) -> AppResult<String> {
        Ok(build_deterministic_summary(input))
    }
}
