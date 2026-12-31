use std::{collections::HashMap, fmt, sync::Arc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SummarizationStrategy {
  #[default]
  Default,
  Iterative,
}

impl SummarizationStrategy {
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Default => "default",
      Self::Iterative => "iterative",
    }
  }
}

#[derive(Clone, Debug)]
pub struct SummarizationRequest {
  pub solution_id: usize,
  pub traces: Vec<Vec<HashMap<Arc<str>, Arc<str>>>>,
  pub name_attribute: &'static str,
  pub time_attribute: &'static str,
  pub strategy: SummarizationStrategy,
  pub exclude_full_trace_view: bool,
}

impl SummarizationRequest {
  pub fn new(solution_id: usize, traces: Vec<Vec<HashMap<Arc<str>, Arc<str>>>>) -> Self {
    Self {
      solution_id,
      traces,
      name_attribute: "name",
      time_attribute: "time",
      strategy: SummarizationStrategy::default(),
      exclude_full_trace_view: false,
    }
  }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogsSummarizerError {
  pub message: String,
}

impl LogsSummarizerError {
  pub fn new(message: impl Into<String>) -> Self {
    Self { message: message.into() }
  }
}

impl fmt::Display for LogsSummarizerError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(&self.message)
  }
}

impl std::error::Error for LogsSummarizerError {}

pub trait LogsSummarizerImpl: Send + Sync {
  fn summarize(&self, request: &SummarizationRequest) -> Result<String, LogsSummarizerError>;
}

crate::define_api!(LogsSummarizerImpl as LogsSummarizer);

#[cfg(test)]
mod tests {
  use super::*;
  use crate::utils::user_data::user_data::{UserData, UserDataImpl};
  use std::sync::Arc;

  struct TestSummarizer;

  impl LogsSummarizerImpl for TestSummarizer {
    fn summarize(&self, _: &SummarizationRequest) -> Result<String, LogsSummarizerError> {
      Ok("summary".to_owned())
    }
  }

  #[test]
  fn logs_summarizer_can_be_retrieved_from_api_registry() {
    let summarizer = LogsSummarizerApi(Arc::new(TestSummarizer));
    let mut apis = UserDataImpl::default();
    apis.put_concrete(LOGS_SUMMARIZER_API_KEY.key(), summarizer);

    let summarizer = apis.concrete(LOGS_SUMMARIZER_API_KEY.key()).unwrap();
    let request = SummarizationRequest::new(1, vec![vec![HashMap::new()]]);

    assert_eq!(summarizer.0.summarize(&request).unwrap(), "summary");
    assert_eq!(request.name_attribute, "name");
    assert_eq!(request.time_attribute, "time");
    assert_eq!(request.strategy, SummarizationStrategy::Default);
    assert!(!request.exclude_full_trace_view);
  }

  #[test]
  fn logs_summarizer_error_displays_its_message() {
    let error = LogsSummarizerError::new("summarization failed");

    assert_eq!(error.to_string(), "summarization failed");
  }
}
