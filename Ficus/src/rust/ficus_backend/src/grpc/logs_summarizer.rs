use ficus::{
  pipelines::{
    apis::logs_summarizer::{LOGS_SUMMARIZER_API_KEY, LogsSummarizerApi, LogsSummarizerError, LogsSummarizerImpl, SummarizationRequest},
    context::LogMessageHandler,
  },
  utils::user_data::user_data::{UserData, UserDataImpl},
};
use std::{env, sync::Arc, time::Duration};

const LOGS_SUMMARIZER_TIMEOUT: Duration = Duration::from_secs(30 * 60);
const LOGS_SUMMARIZER_ENV: &str = "LOGS_SUMMARIZER_URL";

pub struct HttpLogsSummarizer {
  endpoint: String,
  client: ureq::Agent,
}

impl HttpLogsSummarizer {
  pub fn new(base_url: impl AsRef<str>) -> Self {
    Self {
      endpoint: format!("{}/summarize", base_url.as_ref().trim_end_matches('/')),
      client: ureq::AgentBuilder::new().timeout(LOGS_SUMMARIZER_TIMEOUT).redirects(0).build(),
    }
  }
}

impl LogsSummarizerImpl for HttpLogsSummarizer {
  fn summarize(&self, request: &SummarizationRequest) -> Result<String, LogsSummarizerError> {
    let payload = serde_json::json!({
      "solutionId": request.solution_id,
      "traces": &request.traces,
      "nameAttribute": &request.name_attribute,
      "timeAttribute": &request.time_attribute,
      "strategy": request.strategy.as_str(),
      "excludeFullTraceView": request.exclude_full_trace_view,
    });

    let payload = serde_json::to_string(&payload)
      .map_err(|error| LogsSummarizerError::new(format!("Could not serialize summarization request: {error}")))?;

    match self
      .client
      .post(&self.endpoint)
      .set("Content-Type", "application/json")
      .send_string(&payload)
    {
      Ok(response) => response
        .into_string()
        .map_err(|error| LogsSummarizerError::new(format!("Could not read summarizer response: {error}"))),

      Err(error) => Err(LogsSummarizerError::new(format!(
        "Error while sending a summarization request: {error}"
      ))),
    }
  }
}

pub fn create_pipeline_apis(log_message_handler: Arc<dyn LogMessageHandler>) -> UserDataImpl {
  let base_url = match env::var(LOGS_SUMMARIZER_ENV) {
    Ok(base_url) => base_url,
    Err(err) => {
      log_message_handler
        .handle(&format!("Warning: failed to get env var {LOGS_SUMMARIZER_ENV} with {err}"))
        .ok();

      return UserDataImpl::default();
    }
  };

  let summarizer = Arc::new(HttpLogsSummarizer::new(base_url));

  let mut apis = UserDataImpl::default();
  apis.put_concrete(LOGS_SUMMARIZER_API_KEY.key(), LogsSummarizerApi::new(summarizer));
  apis
}
