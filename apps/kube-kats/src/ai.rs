// The built-in tutor that calls provider APIs with the user's own key only
// runs in the desktop build; the web build hands questions off to the user's
// AI app instead (see `HandoffApp`), so much of this module is unused there.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

pub use crate::handoff::HandoffApp;
use crate::model::Question;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AiProvider {
    #[default]
    OpenAI,
    Anthropic,
    Gemini,
    Grok,
    /// OpenCode Console (pay-as-you-go credits on an opencode.ai account).
    OpenCode,
    /// OpenCode Go (subscription plan on an opencode.ai account).
    OpenCodeGo,
    Ollama,
}

impl AiProvider {
    pub const ALL: &'static [AiProvider] = &[
        AiProvider::OpenAI,
        AiProvider::Anthropic,
        AiProvider::Gemini,
        AiProvider::Grok,
        AiProvider::OpenCode,
        AiProvider::OpenCodeGo,
        AiProvider::Ollama,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::OpenAI => "OpenAI",
            Self::Anthropic => "Anthropic Claude",
            Self::Gemini => "Google Gemini",
            Self::Grok => "xAI Grok",
            Self::OpenCode => "OpenCode Console",
            Self::OpenCodeGo => "OpenCode Go",
            Self::Ollama => "Ollama (Local)",
        }
    }

    /// Curated model presets shown in AI Settings as `(model id, display name)`.
    /// The first entry is the default. IDs are checked against models.dev;
    /// the model field still accepts any ID the provider supports.
    pub fn models(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::OpenAI => &[
                ("gpt-6.1-terra", "GPT-6.1 Terra"),
                ("gpt-6.2-sol", "GPT-6.2 Sol"),
                ("gpt-6-luna", "GPT-6 Luna"),
                ("gpt-6.2-astra", "GPT-6.2 Astra"),
            ],
            Self::Anthropic => &[
                ("claude-sonnet-5-5", "Claude Sonnet 5.5"),
                ("claude-haiku-5-5", "Claude Haiku 5.5"),
                ("claude-opus-5-5", "Claude Opus 5.5"),
                ("claude-fable-5-2", "Claude Fable 5.2"),
            ],
            Self::Gemini => &[
                ("gemini-3.8-flash", "Gemini 3.8 Flash"),
                ("gemini-3.5-flash-lite", "Gemini 3.5 Flash Lite"),
                ("gemini-4-neon", "Gemini 4 Neon"),
            ],
            Self::Grok => &[
                ("grok-4.7", "Grok 4.7"),
                ("grok-4.6", "Grok 4.6"),
                ("grok-4.3", "Grok 4.3"),
            ],
            // OpenCode translates every text model onto the OpenAI chat API.
            // Its free models only work inside OpenCode itself, so they're omitted.
            Self::OpenCode => &[
                ("claude-sonnet-5-5", "Claude Sonnet 5.5"),
                ("claude-haiku-5-5", "Claude Haiku 5.5"),
                ("gpt-6.2-sol", "GPT-6.2 Sol"),
                ("gemini-3.8-flash", "Gemini 3.8 Flash"),
                ("grok-4.7", "Grok 4.7"),
            ],
            Self::OpenCodeGo => &[
                ("claude-haiku-5-5", "Claude Haiku 5.5"),
                ("kimi-k3", "Kimi K3"),
                ("gpt-6-luna", "GPT-6 Luna"),
                ("grok-4.7", "Grok 4.7"),
                ("glm-5.3", "GLM-5.3"),
            ],
            Self::Ollama => &[
                ("llama3.2", "Llama 3.2"),
                ("qwen3", "Qwen 3"),
                ("gpt-oss", "gpt-oss"),
            ],
        }
    }

    pub fn default_model(self) -> &'static str {
        self.models()[0].0
    }

    /// Previous hard-coded defaults. A saved config still pointing at one of
    /// these is upgraded to the current default on load.
    fn legacy_default_models(self) -> &'static [&'static str] {
        match self {
            Self::OpenAI => &["gpt-4o-mini"],
            Self::Anthropic => &["claude-sonnet-4-20250514"],
            Self::Gemini => &["gemini-2.5-flash"],
            Self::Grok | Self::OpenCode | Self::OpenCodeGo | Self::Ollama => &[],
        }
    }

    pub fn default_endpoint(self) -> &'static str {
        match self {
            Self::OpenAI => "https://api.openai.com/v1/chat/completions",
            Self::Anthropic => "https://api.anthropic.com/v1/messages",
            Self::Gemini => "https://generativelanguage.googleapis.com/v1beta/models",
            Self::Grok => "https://api.x.ai/v1/chat/completions",
            Self::OpenCode => "https://opencode.ai/inference/openai/v1/chat/completions",
            Self::OpenCodeGo => "https://opencode.ai/inference/go/openai/v1/chat/completions",
            Self::Ollama => "http://localhost:11434/v1/chat/completions",
        }
    }

    pub fn env_var_name(self) -> &'static str {
        match self {
            Self::OpenAI => "OPENAI_API_KEY",
            Self::Anthropic => "ANTHROPIC_API_KEY",
            Self::Gemini => "GEMINI_API_KEY",
            Self::Grok => "XAI_API_KEY",
            Self::OpenCode | Self::OpenCodeGo => "OPENCODE_API_KEY",
            Self::Ollama => "OLLAMA_API_KEY",
        }
    }

    /// Where the user signs in to create or copy an API key.
    pub fn key_url(self) -> &'static str {
        match self {
            Self::OpenAI => "https://platform.openai.com/api-keys",
            Self::Anthropic => "https://console.anthropic.com/settings/keys",
            Self::Gemini => "https://aistudio.google.com/apikey",
            Self::Grok => "https://console.x.ai/",
            Self::OpenCode | Self::OpenCodeGo => "https://opencode.ai/console",
            Self::Ollama => "https://ollama.com/download",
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
    /// The AI app the web build opens questions in.
    #[serde(default)]
    pub handoff_app: HandoffApp,
}

impl Default for AiConfig {
    fn default() -> Self {
        let mut cfg = Self {
            provider: AiProvider::OpenAI,
            model: AiProvider::OpenAI.default_model().to_string(),
            api_key: String::new(),
            custom_endpoint: String::new(),
            handoff_app: HandoffApp::default(),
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
            return;
        }
        if let Ok(k) = std::env::var("XAI_API_KEY")
            && !k.trim().is_empty()
        {
            self.provider = AiProvider::Grok;
            self.model = AiProvider::Grok.default_model().to_string();
            self.api_key = k;
            return;
        }
        if let Ok(k) = std::env::var("OPENCODE_API_KEY")
            && !k.trim().is_empty()
        {
            self.provider = AiProvider::OpenCode;
            self.model = AiProvider::OpenCode.default_model().to_string();
            self.api_key = k;
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn hydrate_from_env(&mut self) {}

    /// Upgrade a saved model that is one of the old built-in defaults.
    pub fn migrate_legacy_model(&mut self) {
        let model = self.model.trim();
        if self.provider.legacy_default_models().contains(&model) {
            self.model = self.provider.default_model().to_string();
        }
    }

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
    let options_text = (0..q.options.len())
        .filter_map(|i| lettered(q, i))
        .collect::<Vec<_>>()
        .join("\n");
    let selected_text = if user_selected.is_empty() {
        "None yet".to_string()
    } else {
        user_selected
            .iter()
            .filter_map(|&i| lettered(q, i))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let correct_text = q
        .correct_answers
        .iter()
        .filter_map(|&i| lettered(q, i))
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

pub(crate) fn lettered(q: &Question, i: usize) -> Option<String> {
    q.options
        .get(i)
        .map(|o| format!("{}. {}", (b'A' + i as u8) as char, o))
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
        AiProvider::OpenAI
        | AiProvider::Grok
        | AiProvider::OpenCode
        | AiProvider::OpenCodeGo
        | AiProvider::Ollama => {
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
            if matches!(cfg.provider, AiProvider::OpenCodeGo) {
                // Go asks clients to send a stable per-conversation session ID
                // for routing and prompt caching. The system prompt is fixed for
                // a question's chat, so its hash serves as one.
                headers.push(("x-opencode-session", session_id(system_prompt)));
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
            let headers = vec![
                ("Content-Type", "application/json".to_string()),
                ("x-api-key", cfg.api_key.trim().to_string()),
                ("anthropic-version", "2023-06-01".to_string()),
            ];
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

fn session_id(system_prompt: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    system_prompt.hash(&mut h);
    format!("kcsa-{:016x}", h.finish())
}

/// Open a provider's sign-in / key page in the user's browser.
#[cfg(target_arch = "wasm32")]
pub fn open_external_url(url: &str) {
    if let Some(w) = web_sys::window() {
        let _ = w.open_with_url_and_target(url, "_blank");
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn open_external_url(url: &str) {
    use std::process::Command;
    #[cfg(target_os = "macos")]
    let r = Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let r = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let r = Command::new("xdg-open").arg(url).spawn();
    let _ = r;
}

fn parse_provider_response(provider: AiProvider, resp: &Value) -> Result<String, String> {
    match provider {
        AiProvider::OpenAI
        | AiProvider::Grok
        | AiProvider::OpenCode
        | AiProvider::OpenCodeGo
        | AiProvider::Ollama => resp["choices"][0]["message"]
            ["content"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| format!("Unexpected {} response: {resp}", provider.label())),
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
