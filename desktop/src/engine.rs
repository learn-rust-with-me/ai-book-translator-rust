use serde::{Deserialize, Serialize};
use std::path::Path;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Engine {
    #[default]
    Workspace,
    Ollama,
    Openai,
    Gemini,
    Claude,
}
impl Engine {
    pub const ALL: [Self; 5] = [
        Self::Workspace,
        Self::Ollama,
        Self::Openai,
        Self::Gemini,
        Self::Claude,
    ];
    pub fn cli(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Ollama => "ollama",
            Self::Openai => "openai",
            Self::Gemini => "gemini",
            Self::Claude => "claude",
        }
    }
    pub fn key(self) -> Option<&'static str> {
        match self {
            Self::Openai => Some("OPENAI_API_KEY"),
            Self::Gemini => Some("GEMINI_API_KEY"),
            Self::Claude => Some("ANTHROPIC_API_KEY"),
            _ => None,
        }
    }
}
impl std::fmt::Display for Engine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Workspace => "ChatGPT Workspace / MCP",
            Self::Ollama => "Ollama / Local",
            Self::Openai => "OpenAI API",
            Self::Gemini => "Gemini API",
            Self::Claude => "Claude API",
        })
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub engine: Engine,
    pub model: String,
    pub local_url: String,
    pub max_chunks: String,
    #[serde(default)]
    pub max_requests: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            engine: Engine::Workspace,
            model: String::new(),
            local_url: "http://127.0.0.1:11434".into(),
            max_chunks: "5".into(),
            max_requests: String::new(),
        }
    }
}
impl Settings {
    pub fn load(root: &Path) -> Self {
        std::fs::read(root.join("engine-settings.json"))
            .ok()
            .and_then(|v| serde_json::from_slice(&v).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, root: &Path) -> Result<(), String> {
        let b = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(root.join("engine-settings.json"), b).map_err(|e| e.to_string())
    }
}
