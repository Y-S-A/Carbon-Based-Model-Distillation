use secret_string::SecretString;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct ModelConfig {
    pub id: String,
    pub name: String,
    pub reasoning: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderConfig {
    pub base_url: String,
    pub api: String,
    // Kept private so callers must use resolve_api_key() instead of reading the raw "$ENV_VAR" placeholder.
    api_key: String,
    pub models: Vec<ModelConfig>,
}

impl ProviderConfig {
    pub fn resolve_api_key(&self) -> Result<SecretString<String>, Box<dyn std::error::Error>> {
        let key = if let Some(var_name) = self.api_key.strip_prefix("$") {
            SecretString::new(std::env::var(var_name)?)
        } else {
            SecretString::new(self.api_key.clone())
        };
        if key.value().trim().is_empty() {
            Err("API key is empty".into())
        } else {
            Ok(key)
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ModelsConfig {
    pub providers: HashMap<String, ProviderConfig>,
}

pub fn load_models_config(path: &Path) -> Result<ModelsConfig, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&content)?)
}
