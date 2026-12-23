mod config;

use secret_string::SecretString;
use serde::{Deserialize, Serialize};
use std::{error::Error, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    role: Role,
    content: String,
}

#[derive(Debug, Serialize)]
pub struct ChatRequest {
    model: String,
    messages: Vec<Message>,
}

#[derive(Debug, Deserialize)]
pub struct Choice {
    index: usize,
    message: Message,
    finish_reason: Option<String>,
}
#[derive(Debug, Deserialize)]
pub struct ChatResponse {
    id: String,
    choices: Vec<Choice>,
}

pub trait LlmProvider {
    async fn chat(&self, messages: &[Message]) -> Result<Message, Box<dyn Error>>;
}

#[derive(Debug)]
pub struct OpenAiCompatClient {
    http: reqwest::Client,
    base_url: String,
    api_key: SecretString<String>,
    model: String,
}

impl LlmProvider for OpenAiCompatClient {
    async fn chat(&self, messages: &[Message]) -> Result<Message, Box<dyn Error>> {
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        let req_body = ChatRequest {
            model: self.model.clone(),
            messages: Vec::from(messages),
        };
        let response = self
            .http
            .post(&url)
            .bearer_auth(self.api_key.value())
            .json(&req_body)
            .send()
            .await?;
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(format!("API error {status}: {body}").into());
        }
        let data: ChatResponse = response.json().await?;
        let Some(first) = data.choices.into_iter().next() else {
            return Err(format!(
                "API returned no choices (model={}, response_id={})",
                self.model, data.id
            )
            .into());
        };
        Ok(first.message)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let model_config_path = Path::new("src/models.json");
    let model_config = config::load_models_config(model_config_path)?;
    let provider = model_config
        .providers
        .get("deepseek")
        .ok_or("missing deepseek provider")?;

    let openai_client = OpenAiCompatClient {
        api_key: provider.resolve_api_key()?,
        model: "deepseek-v4-flash".to_string(),
        base_url: provider.base_url.clone(),
        http: reqwest::Client::new(),
    };

    let msgs = vec![
        Message {
            role: Role::System,
            content: "You are a Evil Physicist.".to_string(),
        },
        Message {
            role: Role::User,
            content: "Hi, can you teach me general relativity?".to_string(),
        },
    ];

    let reply = openai_client.chat(&msgs).await?;
    println!("{}", reply.content);
    Ok(())
}
