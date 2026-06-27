use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIProvider {
    pub name: String,
    pub api_base: String,
    pub api_key: String,
    pub model: String,
    pub provider_type: ProviderType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProviderType {
    OpenAI,
    Anthropic,
    Gemini,
    Ollama,
    AppleIntelligence,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIConfig {
    pub default_provider: String,
    pub providers: HashMap<String, AIProvider>,
}

impl Default for AIConfig {
    fn default() -> Self {
        let mut providers = HashMap::new();
        providers.insert(
            "ollama".to_string(),
            AIProvider {
                name: "Ollama (Local)".to_string(),
                api_base: "http://localhost:11434".to_string(),
                api_key: String::new(),
                model: "llama3.2".to_string(),
                provider_type: ProviderType::Ollama,
            },
        );
        providers.insert(
            "openai".to_string(),
            AIProvider {
                name: "OpenAI".to_string(),
                api_base: "https://api.openai.com".to_string(),
                api_key: String::new(),
                model: "gpt-4o".to_string(),
                provider_type: ProviderType::OpenAI,
            },
        );
        providers.insert(
            "anthropic".to_string(),
            AIProvider {
                name: "Anthropic".to_string(),
                api_base: "https://api.anthropic.com".to_string(),
                api_key: String::new(),
                model: "claude-sonnet-4-20250514".to_string(),
                provider_type: ProviderType::Anthropic,
            },
        );

        Self {
            default_provider: "ollama".to_string(),
            providers,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AICompletionRequest {
    pub messages: Vec<AIChatMessage>,
    pub temperature: f32,
    pub max_tokens: u32,
    pub stream: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AICompletionResponse {
    pub content: String,
    pub model: String,
    pub usage: Option<AIUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

pub struct AIEngine {
    config: AIConfig,
}

impl AIEngine {
    pub fn new(config: AIConfig) -> Self {
        Self { config }
    }

    pub fn get_provider(&self, name: Option<&str>) -> Result<&AIProvider> {
        let name = name.unwrap_or(&self.config.default_provider);
        self.config
            .providers
            .get(name)
            .context(format!("AI provider '{name}' not found"))
    }

    pub fn list_providers(&self) -> Vec<&str> {
        self.config.providers.keys().map(|s| s.as_str()).collect()
    }

    fn generate_ollama(&self, provider: &AIProvider, request: &AICompletionRequest) -> Result<String> {
        let url = format!("{}/api/chat", provider.api_base);

        let body = serde_json::json!({
            "model": provider.model,
            "messages": request.messages.iter().map(|m| {
                serde_json::json!({
                    "role": m.role,
                    "content": m.content
                })
            }).collect::<Vec<_>>(),
            "stream": false,
            "options": {
                "temperature": request.temperature,
            }
        });

        let response = ureq::post(&url)
            .header("Content-Type", "application/json")
            .send_json(&body)
            .context("Ollama request failed")?;

        let result: serde_json::Value = response.into_body().read_json()?;
        Ok(result["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string())
    }

    fn generate_openai(&self, provider: &AIProvider, request: &AICompletionRequest) -> Result<String> {
        let url = format!("{}/v1/chat/completions", provider.api_base);

        let body = serde_json::json!({
            "model": provider.model,
            "messages": request.messages,
            "temperature": request.temperature,
            "max_tokens": request.max_tokens,
        });

        let response = ureq::post(&url)
            .header("Content-Type", "application/json")
            .header("Authorization", &format!("Bearer {}", provider.api_key))
            .send_json(&body)
            .context("OpenAI request failed")?;

        let result: serde_json::Value = response.into_body().read_json()?;
        Ok(result["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string())
    }

    fn generate_anthropic(&self, provider: &AIProvider, request: &AICompletionRequest) -> Result<String> {
        let url = format!("{}/v1/messages", provider.api_base);

        let system = request
            .messages
            .iter()
            .find(|m| m.role == "system")
            .map(|m| m.content.as_str())
            .unwrap_or("");

        let messages: Vec<serde_json::Value> = request
            .messages
            .iter()
            .filter(|m| m.role != "system")
            .map(|m| {
                serde_json::json!({
                    "role": m.role,
                    "content": m.content
                })
            })
            .collect();

        let mut body = serde_json::json!({
            "model": provider.model,
            "messages": messages,
            "max_tokens": request.max_tokens,
        });

        if !system.is_empty() {
            body["system"] = serde_json::json!(system);
        }

        let response = ureq::post(&url)
            .header("Content-Type", "application/json")
            .header("x-api-key", &provider.api_key)
            .header("anthropic-version", "2023-06-01")
            .send_json(&body)
            .context("Anthropic request failed")?;

        let result: serde_json::Value = response.into_body().read_json()?;
        Ok(result["content"][0]["text"]
            .as_str()
            .unwrap_or("")
            .to_string())
    }

    pub fn generate(
        &self,
        provider_name: Option<&str>,
        request: &AICompletionRequest,
    ) -> Result<AICompletionResponse> {
        let provider = self.get_provider(provider_name)?;

        let content = match provider.provider_type {
            ProviderType::Ollama => self.generate_ollama(provider, request)?,
            ProviderType::OpenAI => self.generate_openai(provider, request)?,
            ProviderType::Anthropic => self.generate_anthropic(provider, request)?,
            ProviderType::Gemini => {
                anyhow::bail!("Gemini not yet implemented");
            }
            ProviderType::AppleIntelligence => {
                anyhow::bail!("Apple Intelligence not yet implemented");
            }
        };

        Ok(AICompletionResponse {
            content,
            model: provider.model.clone(),
            usage: None,
        })
    }

    pub fn summarize(&self, text: &str, provider_name: Option<&str>) -> Result<String> {
        let request = AICompletionRequest {
            messages: vec![
                AIChatMessage {
                    role: "system".to_string(),
                    content: "Summarize the following text concisely in 2-3 sentences.".to_string(),
                },
                AIChatMessage {
                    role: "user".to_string(),
                    content: text.to_string(),
                },
            ],
            temperature: 0.3,
            max_tokens: 500,
            stream: false,
        };

        let response = self.generate(provider_name, &request)?;
        Ok(response.content)
    }

    pub fn generate_blocks(
        &self,
        prompt: &str,
        provider_name: Option<&str>,
    ) -> Result<String> {
        let request = AICompletionRequest {
            messages: vec![
                AIChatMessage {
                    role: "system".to_string(),
                    content: "You are a writing assistant. Generate content in markdown format using headings, lists, and paragraphs.".to_string(),
                },
                AIChatMessage {
                    role: "user".to_string(),
                    content: prompt.to_string(),
                },
            ],
            temperature: 0.7,
            max_tokens: 2000,
            stream: false,
        };

        let response = self.generate(provider_name, &request)?;
        Ok(response.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = AIConfig::default();
        assert!(config.providers.contains_key("ollama"));
        assert!(config.providers.contains_key("openai"));
        assert!(config.providers.contains_key("anthropic"));
        assert_eq!(config.default_provider, "ollama");
    }

    #[test]
    fn test_get_provider() {
        let engine = AIEngine::new(AIConfig::default());
        let provider = engine.get_provider(Some("openai")).unwrap();
        assert_eq!(provider.model, "gpt-4o");
    }

    #[test]
    fn test_list_providers() {
        let engine = AIEngine::new(AIConfig::default());
        let providers = engine.list_providers();
        assert!(providers.contains(&"ollama"));
        assert!(providers.contains(&"openai"));
    }
}
