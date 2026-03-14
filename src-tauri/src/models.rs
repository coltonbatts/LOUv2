use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::config::ConfigStore;
use crate::error::{AppError, AppResult};
use crate::summary::{SummaryInput, build_deterministic_summary, build_model_prompt};
use crate::tools::ToolRegistry;
use crate::types::OperatorMode;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalApiFlavor {
    ChatCompletions,
    Responses,
}

impl Default for LocalApiFlavor {
    fn default() -> Self {
        Self::ChatCompletions
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LocalModelConfig {
    pub enabled: bool,
    pub base_url: String,
    pub model_id: Option<String>,
    pub timeout_ms: u64,
    pub allow_deterministic_fallback: bool,
    pub api_flavor: LocalApiFlavor,
    pub temperature: f32,
    pub top_p: f32,
    pub top_k: u32,
}

impl Default for LocalModelConfig {
    fn default() -> Self {
        Self::liquidai_preset()
    }
}

impl LocalModelConfig {
    pub fn liquidai_preset() -> Self {
        Self {
            enabled: true,
            base_url: "http://localhost:1234/v1".to_string(),
            model_id: Some("LiquidAI/LFM2.5-1.2B-Thinking-MLX-4bit".to_string()),
            timeout_ms: 15_000,
            allow_deterministic_fallback: true,
            api_flavor: LocalApiFlavor::ChatCompletions,
            temperature: 0.1,
            top_p: 0.1,
            top_k: 50,
        }
    }

    pub fn llama_cpp_preset() -> Self {
        Self {
            enabled: true,
            base_url: "http://localhost:1234/v1".to_string(),
            model_id: None,
            timeout_ms: 15_000,
            allow_deterministic_fallback: true,
            api_flavor: LocalApiFlavor::ChatCompletions,
            temperature: 0.0,
            top_p: 1.0,
            top_k: 0,
        }
    }

    pub fn normalize(&mut self) {
        self.base_url = self.base_url.trim().trim_end_matches('/').to_string();

        if self.base_url.is_empty() {
            self.base_url = LocalModelConfig::default().base_url;
        }

        self.model_id = self
            .model_id
            .as_ref()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        if self.timeout_ms == 0 {
            self.timeout_ms = LocalModelConfig::default().timeout_ms;
        }

        if !self.temperature.is_finite() || self.temperature < 0.0 {
            self.temperature = LocalModelConfig::default().temperature;
        }

        if !self.top_p.is_finite() || self.top_p <= 0.0 || self.top_p > 1.0 {
            self.top_p = LocalModelConfig::default().top_p;
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SummarySource {
    Deterministic,
    LocalModel,
    FallbackAfterError,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalModelInfo {
    pub id: String,
    pub owned_by: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalProviderStatus {
    pub enabled: bool,
    pub healthy: bool,
    pub base_url: String,
    pub configured_model_id: Option<String>,
    pub selected_model_id: Option<String>,
    pub timeout_ms: u64,
    pub allow_deterministic_fallback: bool,
    pub api_flavor: LocalApiFlavor,
    pub config_path: String,
    pub provider_label: String,
    pub available_models: Vec<LocalModelInfo>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GeneratedSummary {
    pub provider_label: String,
    pub source: SummarySource,
    pub content: String,
    pub model_id: Option<String>,
    pub fallback_reason: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GeneratedText {
    pub provider_label: String,
    pub content: String,
    pub model_id: Option<String>,
}

#[async_trait]
trait LocalModelTransport: Send + Sync {
    fn label(&self) -> &'static str;
    async fn list_models(&self, config: &LocalModelConfig) -> AppResult<Vec<LocalModelInfo>>;
    async fn generate_text(
        &self,
        config: &LocalModelConfig,
        model_id: &str,
        system_prompt: &str,
        prompt: &str,
        max_output_tokens: u32,
    ) -> AppResult<String>;
}

#[derive(Default)]
pub struct OpenAiCompatibleTransport;

#[async_trait]
impl LocalModelTransport for OpenAiCompatibleTransport {
    fn label(&self) -> &'static str {
        "local-openai-compatible"
    }

    async fn list_models(&self, config: &LocalModelConfig) -> AppResult<Vec<LocalModelInfo>> {
        let client = build_client(config)?;
        let url = join_url(&config.base_url, "/models");
        let response = client.get(url).send().await?;
        let payload = read_json(response).await?;

        let models = payload
            .get("data")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                AppError::ModelProvider("`/models` did not return a data array".to_string())
            })?;

        Ok(models
            .iter()
            .filter_map(|model| {
                let id = model.get("id")?.as_str()?.trim().to_string();
                if id.is_empty() {
                    return None;
                }

                Some(LocalModelInfo {
                    id,
                    owned_by: model
                        .get("owned_by")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned),
                })
            })
            .collect())
    }

    async fn generate_text(
        &self,
        config: &LocalModelConfig,
        model_id: &str,
        system_prompt: &str,
        prompt: &str,
        max_output_tokens: u32,
    ) -> AppResult<String> {
        let client = build_client(config)?;

        match config.api_flavor {
            LocalApiFlavor::ChatCompletions => {
                let mut payload = Map::from_iter([
                    ("model".to_string(), json!(model_id)),
                    ("max_tokens".to_string(), json!(max_output_tokens)),
                    (
                        "messages".to_string(),
                        json!([
                            {
                                "role": "system",
                                "content": system_prompt
                            },
                            {
                                "role": "user",
                                "content": prompt
                            }
                        ]),
                    ),
                ]);
                apply_sampling_settings(&mut payload, config);

                let response = client
                    .post(join_url(&config.base_url, "/chat/completions"))
                    .json(&Value::Object(payload))
                    .send()
                    .await?;
                let payload = read_json(response).await?;
                extract_chat_completion_text(&payload)
            }
            LocalApiFlavor::Responses => {
                let mut payload = Map::from_iter([
                    ("model".to_string(), json!(model_id)),
                    ("max_output_tokens".to_string(), json!(max_output_tokens)),
                    (
                        "input".to_string(),
                        json!([
                            {
                                "role": "system",
                                "content": [
                                    {
                                        "type": "input_text",
                                        "text": system_prompt
                                    }
                                ]
                            },
                            {
                                "role": "user",
                                "content": [
                                    {
                                        "type": "input_text",
                                        "text": prompt
                                    }
                                ]
                            }
                        ]),
                    ),
                ]);
                apply_sampling_settings(&mut payload, config);

                let response = client
                    .post(join_url(&config.base_url, "/responses"))
                    .json(&Value::Object(payload))
                    .send()
                    .await?;
                let payload = read_json(response).await?;
                extract_responses_text(&payload)
            }
        }
    }
}

pub struct ModelManager {
    config_store: ConfigStore,
    transport: Arc<dyn LocalModelTransport>,
}

impl ModelManager {
    pub fn new(config_store: ConfigStore) -> Self {
        Self {
            config_store,
            transport: Arc::new(OpenAiCompatibleTransport),
        }
    }

    pub async fn list_local_models(&self) -> AppResult<Vec<LocalModelInfo>> {
        let config = self.config_store.load()?;
        if !config.enabled {
            return Ok(Vec::new());
        }

        self.transport.list_models(&config).await
    }

    pub fn load_local_config(&self) -> AppResult<LocalModelConfig> {
        self.config_store.load()
    }

    pub fn save_local_config(&self, config: LocalModelConfig) -> AppResult<LocalModelConfig> {
        self.config_store.save(&config)?;
        self.config_store.load()
    }

    pub async fn test_local_provider(&self) -> LocalProviderStatus {
        let config = match self.config_store.load() {
            Ok(config) => config,
            Err(error) => {
                return LocalProviderStatus {
                    enabled: false,
                    healthy: false,
                    base_url: LocalModelConfig::default().base_url,
                    configured_model_id: None,
                    selected_model_id: None,
                    timeout_ms: LocalModelConfig::default().timeout_ms,
                    allow_deterministic_fallback: true,
                    api_flavor: LocalApiFlavor::default(),
                    config_path: self.config_store.path().display().to_string(),
                    provider_label: self.transport.label().to_string(),
                    available_models: Vec::new(),
                    last_error: Some(error.to_string()),
                };
            }
        };

        if !config.enabled {
            return LocalProviderStatus {
                enabled: false,
                healthy: false,
                base_url: config.base_url,
                configured_model_id: config.model_id,
                selected_model_id: None,
                timeout_ms: config.timeout_ms,
                allow_deterministic_fallback: config.allow_deterministic_fallback,
                api_flavor: config.api_flavor,
                config_path: self.config_store.path().display().to_string(),
                provider_label: self.transport.label().to_string(),
                available_models: Vec::new(),
                last_error: None,
            };
        }

        match self.transport.list_models(&config).await {
            Ok(models) => LocalProviderStatus {
                enabled: true,
                healthy: true,
                base_url: config.base_url.clone(),
                configured_model_id: config.model_id.clone(),
                selected_model_id: resolve_model_id(&config, Some(models.as_slice())).ok(),
                timeout_ms: config.timeout_ms,
                allow_deterministic_fallback: config.allow_deterministic_fallback,
                api_flavor: config.api_flavor,
                config_path: self.config_store.path().display().to_string(),
                provider_label: self.transport.label().to_string(),
                available_models: models,
                last_error: None,
            },
            Err(error) => LocalProviderStatus {
                enabled: true,
                healthy: false,
                base_url: config.base_url,
                configured_model_id: config.model_id,
                selected_model_id: None,
                timeout_ms: config.timeout_ms,
                allow_deterministic_fallback: config.allow_deterministic_fallback,
                api_flavor: config.api_flavor,
                config_path: self.config_store.path().display().to_string(),
                provider_label: self.transport.label().to_string(),
                available_models: Vec::new(),
                last_error: Some(error.to_string()),
            },
        }
    }

    pub async fn summarize_workspace(&self, input: &SummaryInput) -> AppResult<GeneratedSummary> {
        let deterministic = build_deterministic_summary(input);
        let config = match self.config_store.load() {
            Ok(config) => config,
            Err(error) => {
                return Ok(GeneratedSummary {
                    provider_label: "deterministic".to_string(),
                    source: SummarySource::FallbackAfterError,
                    content: deterministic,
                    model_id: None,
                    fallback_reason: Some(error.to_string()),
                });
            }
        };

        if !config.enabled {
            return Ok(GeneratedSummary {
                provider_label: "deterministic".to_string(),
                source: SummarySource::Deterministic,
                content: deterministic,
                model_id: None,
                fallback_reason: None,
            });
        }

        let model_id = match resolve_model_id(&config, None) {
            Ok(model_id) => model_id,
            Err(_) => {
                let discovered_models = self.transport.list_models(&config).await?;
                resolve_model_id(&config, Some(discovered_models.as_slice()))?
            }
        };

        let prompt = build_model_prompt(input, &deterministic);
        match self
            .transport
            .generate_text(
                &config,
                &model_id,
                "You summarize local workspace snapshots for a desktop operator. Use only the provided snapshot. Keep the answer compact and concrete.",
                &prompt,
                220,
            )
            .await
            .map(|content| content.trim().to_string())
        {
            Ok(content) if !content.is_empty() => Ok(GeneratedSummary {
                provider_label: self.transport.label().to_string(),
                source: SummarySource::LocalModel,
                content,
                model_id: Some(model_id),
                fallback_reason: None,
            }),
            Ok(_) => self.fallback_after_error(
                deterministic,
                &config,
                "Model returned an empty summary".to_string(),
            ),
            Err(error) => self.fallback_after_error(deterministic, &config, error.to_string()),
        }
    }

    fn fallback_after_error(
        &self,
        deterministic: String,
        config: &LocalModelConfig,
        reason: String,
    ) -> AppResult<GeneratedSummary> {
        if !config.allow_deterministic_fallback {
            return Err(AppError::ModelProvider(reason));
        }

        Ok(GeneratedSummary {
            provider_label: "deterministic".to_string(),
            source: SummarySource::FallbackAfterError,
            content: deterministic,
            model_id: None,
            fallback_reason: Some(reason),
        })
    }

    pub async fn run_operator_packet(&self, rendered_packet: &str, mode: OperatorMode) -> AppResult<GeneratedText> {
        let config = self.config_store.load()?;
        if !config.enabled {
            return Err(AppError::ModelProvider(
                "Local model is disabled in the runtime settings".to_string(),
            ));
        }

        let model_id = match resolve_model_id(&config, None) {
            Ok(model_id) => model_id,
            Err(_) => {
                let discovered_models = self.transport.list_models(&config).await?;
                resolve_model_id(&config, Some(discovered_models.as_slice()))?
            }
        };

        let (system_prompt, user_prompt) = match mode {
            OperatorMode::AnswerQuestion => (
                "You are a local-first desktop operator assistant. Use only the provided context packet. Do not invent file contents, filesystem state, tool results, or facts outside the packet. If the packet is insufficient, say that directly. Keep the answer concise and practical.".to_string(),
                format!(
                    "Use the following context packet to answer the user's workspace question.\nReturn exactly these headings and keep the answer under 220 words:\nAnswer:\nEvidence:\nLimits:\nNext step:\n\nContext packet:\n{}",
                    rendered_packet
                )
            ),
            OperatorMode::GenerateTags => (
                "You are a workspace classification assistant. Use only the provided context packet. Return a comma-separated list of 3-5 descriptive tags relevant to the user's prompt and workspace state. Return exactly the tags, and nothing else (no prefixes, no markdown formatting).".to_string(),
                format!(
                    "Use the following context packet to generate tags for the user's prompt.\n\nContext packet:\n{}",
                    rendered_packet
                )
            ),
            OperatorMode::ChooseToolAction => {
                let schemas = ToolRegistry::get_schemas();
                let tools_json = serde_json::to_string_pretty(&schemas)
                    .unwrap_or_else(|_| "[]".to_string());
                (
                    format!(
                        "You are an autonomous workspace agent. Choose exactly one tool action based on the user's prompt and the provided context packet.\n\nYou must return your answer as a valid JSON object matching the exact schema for the desired tool.\n\nAvailable tools:\n{}\n\nRespond ONLY with valid JSON. Do not wrap it in markdown codeblocks. No explanation.",
                        tools_json
                    ),
                    format!(
                        "Choose the best tool action for the user's prompt.\n\nContext packet:\n{}",
                        rendered_packet
                    )
                )
            }
        };

        let content = self
            .transport
            .generate_text(
                &config,
                &model_id,
                &system_prompt,
                &user_prompt,
                320,
            )
            .await?
            .trim()
            .to_string();

        if content.is_empty() {
            return Err(AppError::ModelProvider(
                "Model returned an empty operator response".to_string(),
            ));
        }

        Ok(GeneratedText {
            provider_label: self.transport.label().to_string(),
            content,
            model_id: Some(model_id),
        })
    }
}

fn build_client(config: &LocalModelConfig) -> AppResult<Client> {
    Client::builder()
        .timeout(Duration::from_millis(config.timeout_ms))
        .build()
        .map_err(AppError::from)
}

async fn read_json(response: reqwest::Response) -> AppResult<Value> {
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        let details = if body.trim().is_empty() {
            status.to_string()
        } else {
            format!("{}: {}", status, body.trim())
        };
        return Err(AppError::ModelProvider(details));
    }

    Ok(response.json::<Value>().await?)
}

fn join_url(base_url: &str, suffix: &str) -> String {
    format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        suffix.trim_start_matches('/')
    )
}

fn apply_sampling_settings(payload: &mut Map<String, Value>, config: &LocalModelConfig) {
    payload.insert("temperature".to_string(), json!(config.temperature));
    payload.insert("top_p".to_string(), json!(config.top_p));

    if config.top_k > 0 {
        payload.insert("top_k".to_string(), json!(config.top_k));
    }
}

fn resolve_model_id(
    config: &LocalModelConfig,
    models: Option<&[LocalModelInfo]>,
) -> AppResult<String> {
    if let Some(model_id) = config.model_id.clone() {
        return Ok(model_id);
    }

    let discovered = models
        .and_then(|models| models.first())
        .map(|model| model.id.clone());

    discovered.ok_or_else(|| {
        AppError::ModelProvider(
            "No model_id configured and the local provider did not return any models".to_string(),
        )
    })
}

fn extract_chat_completion_text(payload: &Value) -> AppResult<String> {
    let content = payload
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"));

    extract_text_value(content).ok_or_else(|| {
        AppError::ModelProvider("Unable to extract text from chat completion response".to_string())
    })
}

fn extract_responses_text(payload: &Value) -> AppResult<String> {
    if let Some(text) = payload.get("output_text").and_then(Value::as_str) {
        return Ok(text.trim().to_string());
    }

    let output = payload
        .get("output")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::ModelProvider("Responses API returned no output".to_string()))?;

    for item in output {
        if let Some(content) = item.get("content").and_then(Value::as_array) {
            for block in content {
                if let Some(text) = block.get("text").and_then(Value::as_str) {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        return Ok(trimmed.to_string());
                    }
                }
            }
        }
    }

    Err(AppError::ModelProvider(
        "Unable to extract text from responses API payload".to_string(),
    ))
}

fn extract_text_value(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::String(text)) => Some(text.trim().to_string()),
        Some(Value::Array(parts)) => {
            let mut segments = Vec::new();
            for part in parts {
                if let Some(text) = part.get("text").and_then(Value::as_str) {
                    if !text.trim().is_empty() {
                        segments.push(text.trim().to_string());
                    }
                }
            }

            if segments.is_empty() {
                None
            } else {
                Some(segments.join("\n"))
            }
        }
        _ => None,
    }
}
