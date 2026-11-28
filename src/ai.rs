use crate::model::Question;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AiProvider {
    #[default]
    OpenAI,
    Anthropic,
    Gemini,
    Ollama,
}

impl AiProvider {
    pub const ALL: &'static [AiProvider] = &[
        AiProvider::OpenAI,
        AiProvider::Anthropic,
        AiProvider::Gemini,
        AiProvider::Ollama,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::OpenAI => "OpenAI",
            Self::Anthropic => "Anthropic Claude",
            Self::Gemini => "Google Gemini",
            Self::Ollama => "Ollama (Local)",
        }
    }

    pub fn default_model(self) -> &'static str {
        match self {
            Self::OpenAI => "gpt-4o-mini",
            Self::Anthropic => "claude-sonnet-4-20250514",
            Self::Gemini => "gemini-2.5-flash",
            Self::Ollama => "llama3.2",
        }
    }

    pub fn default_endpoint(self) -> &'static str {
        match self {
            Self::OpenAI => "https://api.openai.com/v1/chat/completions",
            Self::Anthropic => "https://api.anthropic.com/v1/messages",
            Self::Gemini => "https://generativelanguage.googleapis.com/v1beta/models",
            Self::Ollama => "http://localhost:11434/v1/chat/completions",
        }
    }

    pub fn env_var_name(self) -> &'static str {
        match self {
            Self::OpenAI => "OPENAI_API_KEY",
            Self::Anthropic => "ANTHROPIC_API_KEY",
            Self::Gemini => "GEMINI_API_KEY",
            Self::Ollama => "OLLAMA_API_KEY",
        }
    }

    pub fn requires_key(self) -> bool {
        !matches!(self, Self::Ollama)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AiConfig {
    pub provider: AiProvider,
    pub model: String,
    pub api_key: String,
    pub custom_endpoint: String,
}

impl Default for AiConfig {
    fn default() -> Self {
        let mut cfg = Self {
            provider: AiProvider::OpenAI,
            model: AiProvider::OpenAI.default_model().to_string(),
            api_key: String::new(),
            custom_endpoint: String::new(),
        };
        cfg.hydrate_from_env();
        cfg
    }
}

impl AiConfig {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn hydrate_from_env(&mut self) {
        if let Ok(k) = std::env::var("ANTHROPIC_API_KEY")
            && !k.trim().is_empty()
        {
            self.provider = AiProvider::Anthropic;
            self.model = AiProvider::Anthropic.default_model().to_string();
            self.api_key = k;
            return;
        }
        if let Ok(k) = std::env::var("OPENAI_API_KEY")
            && !k.trim().is_empty()
        {
            self.provider = AiProvider::OpenAI;
            self.model = AiProvider::OpenAI.default_model().to_string();
            self.api_key = k;
            return;
        }
        if let Ok(k) = std::env::var("GEMINI_API_KEY")
            && !k.trim().is_empty()
        {
            self.provider = AiProvider::Gemini;
            self.model = AiProvider::Gemini.default_model().to_string();
            self.api_key = k;
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn hydrate_from_env(&mut self) {}

    pub fn is_ready(&self) -> bool {
        !self.provider.requires_key() || !self.api_key.trim().is_empty()
    }
}

#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatRole {
    User,
    Assistant,
}

pub fn build_tutor_system_prompt(q: &Question, user_selected: &[usize]) -> String {
    let options_text: String = q
        .options
        .iter()
        .enumerate()
        .map(|(i, o)| format!("{}. {}", (b'A' + i as u8) as char, o))
        .collect::<Vec<_>>()
        .join("\n");

    let selected_text = if user_selected.is_empty() {
        "None yet".to_string()
    } else {
        user_selected
            .iter()
            .filter_map(|&i| {
                q.options
                    .get(i)
                    .map(|o| format!("{}. {}", (b'A' + i as u8) as char, o))
            })
            .collect::<Vec<_>>()
            .join(", ")
    };

    let correct_text = q
        .correct_answers
        .iter()
        .filter_map(|&i| {
            q.options
                .get(i)
                .map(|o| format!("{}. {}", (b'A' + i as u8) as char, o))
        })
        .collect::<Vec<_>>()
        .join(", ");

    format!(
        "You are an expert Kubernetes Security (KCSA / CKS) visual tutor.\n\
         Help the learner deeply understand the Kubernetes architecture and security concept behind this question.\n\
         Be crisp, visual, and practical. Use short Markdown sections, bullet points, and YAML or `kubectl` examples when helpful.\n\
         You may also include a compact ```mermaid flowchart or sequenceDiagram block when it clarifies a flow.\n\n\
         Domain: {domain} > {subdomain}\n\
         Question: {question}\n\
         Options:\n{options}\n\
         Learner's current selection: {selected}\n\
         Correct answer(s): {correct}\n\
         Reference explanation: {explanation}\n\
         Current diagram:\n```mermaid\n{diagram}\n```",
        domain = q.domain,
        subdomain = q.subdomain,
        question = q.question,
        options = options_text,
        selected = selected_text,
        correct = correct_text,
        explanation = q.explanation,
        diagram = q.diagram_mermaid,
    )
}

struct TutorRequestSpec {
    url: String,
    headers: Vec<(&'static str, String)>,
    body: Value,
}

fn build_request_spec(
    cfg: &AiConfig,
    system_prompt: &str,
    history: &[ChatMessage],
) -> Result<TutorRequestSpec, String> {
    if cfg.provider.requires_key() && cfg.api_key.trim().is_empty() {
        return Err(format!(
            "No API key configured for {}. Open AI Settings or set {}.",
            cfg.provider.label(),
            cfg.provider.env_var_name()
        ));
    }

    let model = if cfg.model.trim().is_empty() {
        cfg.provider.default_model().to_string()
    } else {
        cfg.model.trim().to_string()
    };

    match cfg.provider {
        AiProvider::OpenAI | AiProvider::Ollama => {
            let url = if cfg.custom_endpoint.trim().is_empty() {
                cfg.provider.default_endpoint().to_string()
            } else {
                cfg.custom_endpoint.trim().to_string()
            };
            let mut msgs = vec![json!({ "role": "system", "content": system_prompt })];
            for m in history {
                msgs.push(json!({
                    "role": match m.role { ChatRole::User => "user", ChatRole::Assistant => "assistant" },
                    "content": m.content
                }));
            }
            let body = json!({
                "model": model,
                "messages": msgs,
                "temperature": 0.3
            });
            #[allow(unused_mut)]
            let mut headers = vec![("Content-Type", "application/json".to_string())];
            if !cfg.api_key.trim().is_empty() {
                headers.push(("Authorization", format!("Bearer {}", cfg.api_key.trim())));
            }
            Ok(TutorRequestSpec { url, headers, body })
        }
        AiProvider::Anthropic => {
            let url = if cfg.custom_endpoint.trim().is_empty() {
                cfg.provider.default_endpoint().to_string()
            } else {
                cfg.custom_endpoint.trim().to_string()
            };
            let msgs: Vec<Value> = history
                .iter()
                .map(|m| {
                    json!({
                        "role": match m.role { ChatRole::User => "user", ChatRole::Assistant => "assistant" },
                        "content": m.content
                    })
                })
                .collect();
            let body = json!({
                "model": model,
                "max_tokens": 1024,
                "system": system_prompt,
                "messages": msgs
            });
            #[allow(unused_mut)]
            let mut headers = vec![
                ("Content-Type", "application/json".to_string()),
                ("x-api-key", cfg.api_key.trim().to_string()),
                ("anthropic-version", "2023-06-01".to_string()),
            ];
            #[cfg(target_arch = "wasm32")]
            headers.push(("anthropic-dangerous-direct-browser-access", "true".to_string()));
            Ok(TutorRequestSpec { url, headers, body })
        }
        AiProvider::Gemini => {
            let base = if cfg.custom_endpoint.trim().is_empty() {
                cfg.provider.default_endpoint().to_string()
            } else {
                cfg.custom_endpoint.trim().trim_end_matches('/').to_string()
            };
            let url = format!("{base}/{model}:generateContent?key={}", cfg.api_key.trim());
            let contents: Vec<Value> = history
                .iter()
                .map(|m| {
                    json!({
                        "role": match m.role { ChatRole::User => "user", ChatRole::Assistant => "model" },
                        "parts": [{ "text": m.content }]
                    })
                })
                .collect();
            let body = json!({
                "systemInstruction": { "parts": [{ "text": system_prompt }] },
                "contents": contents
            });
            let headers = vec![("Content-Type", "application/json".to_string())];
            Ok(TutorRequestSpec { url, headers, body })
        }
    }
}

fn parse_provider_response(provider: AiProvider, resp: &Value) -> Result<String, String> {
    match provider {
        AiProvider::OpenAI | AiProvider::Ollama => resp["choices"][0]["message"]["content"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| format!("Unexpected OpenAI response: {resp}")),
        AiProvider::Anthropic => resp["content"][0]["text"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| format!("Unexpected Anthropic response: {resp}")),
        AiProvider::Gemini => resp["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| format!("Unexpected Gemini response: {resp}")),
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn send_tutor_request(
    cfg: &AiConfig,
    system_prompt: &str,
    history: &[ChatMessage],
) -> Result<String, String> {
    use std::time::Duration;

    let spec = build_request_spec(cfg, system_prompt, history)?;
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(45)))
        .build()
        .new_agent();

    let mut req = agent.post(&spec.url);
    for (k, v) in &spec.headers {
        req = req.header(*k, v);
    }
    let resp: Value = req
        .send_json(&spec.body)
        .map_err(|e| format!("{} request error: {e}", cfg.provider.label()))?
        .body_mut()
        .read_json()
        .map_err(|e| format!("Invalid {} JSON response: {e}", cfg.provider.label()))?;

    parse_provider_response(cfg.provider, &resp)
}

#[cfg(target_arch = "wasm32")]
pub async fn send_tutor_request_wasm(
    cfg: &AiConfig,
    system_prompt: &str,
    history: &[ChatMessage],
) -> Result<String, String> {
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;

    let spec = build_request_spec(cfg, system_prompt, history)?;
    let window = web_sys::window().ok_or_else(|| "No browser window available".to_string())?;
    let headers = web_sys::Headers::new().map_err(|e| format!("{e:?}"))?;
    for (k, v) in &spec.headers {
        headers.set(k, v).map_err(|e| format!("{e:?}"))?;
    }
    let body_str = serde_json::to_string(&spec.body).map_err(|e| format!("Serialize error: {e}"))?;
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    #[allow(deprecated)]
    init.set_headers(headers.as_ref());
    init.set_body(&JsValue::from_str(&body_str));

    let promise: js_sys::Promise = window.fetch_with_str_and_init(&spec.url, &init);
    let resp: web_sys::Response = JsFuture::from(promise)
        .await
        .map_err(|e| format!("{} fetch failed (check CORS or key): {e:?}", cfg.provider.label()))?
        .dyn_into()
        .map_err(|_| "Unexpected fetch response".to_string())?;
    if !resp.ok() {
        return Err(format!("{} HTTP {}", cfg.provider.label(), resp.status()));
    }
    let text_promise = resp.text().map_err(|e| format!("Read failed: {e:?}"))?;
    let raw = JsFuture::from(text_promise)
        .await
        .map_err(|e| format!("Body failed: {e:?}"))?
        .as_string()
        .ok_or_else(|| "Non-string response body".to_string())?;
    let value: Value =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid JSON response: {e}"))?;
    parse_provider_response(cfg.provider, &value)
}
