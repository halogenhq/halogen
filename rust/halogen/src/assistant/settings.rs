use std::fmt;

use ammonia::url::Url;
use laravel::ai::ProviderTarget;
use laravel::config::Section;
use laravel::config::ai::{Anthropic, OpenAi, OpenAiCompatible};

/// The provider that the environment names, under the names that Laravel's AI SDK reads. Unset, the
/// assistant is off, even where a key is present, so an application that has a key for its own use
/// never sends the panel's data by accident.
///
/// ```text
/// AI_PROVIDER=anthropic
/// ANTHROPIC_API_KEY=sk-ant-...
/// ```
///
/// | `AI_PROVIDER` | Reads | Model unless set |
/// |---|---|---|
/// | `anthropic` | `ANTHROPIC_API_KEY`, `ANTHROPIC_MODEL`, `ANTHROPIC_BASE_URL` | `claude-sonnet-5-5` |
/// | `openai` | `OPENAI_API_KEY`, `OPENAI_MODEL`, `OPENAI_BASE_URL` | `gpt-6.2-sol` |
/// | `ollama` | `OLLAMA_URL`, `OLLAMA_MODEL`, `OLLAMA_API_KEY` | None: the host names one |
#[derive(Clone, Section)]
pub struct Settings {
    /// The provider: `anthropic`, `openai` or `ollama`.
    #[env("AI_PROVIDER")]
    pub provider: Option<String>,
    /// Anthropic's key.
    #[env("ANTHROPIC_API_KEY")]
    pub anthropic_api_key: Option<String>,
    /// Anthropic's model, in place of `claude-sonnet-5-5`.
    #[env("ANTHROPIC_MODEL")]
    pub anthropic_model: Option<String>,
    /// Anthropic's URL, such as a gateway's.
    #[env("ANTHROPIC_BASE_URL")]
    pub anthropic_base_url: Option<String>,
    /// OpenAI's key.
    #[env("OPENAI_API_KEY")]
    pub openai_api_key: Option<String>,
    /// OpenAI's model, in place of `gpt-6.2-sol`.
    #[env("OPENAI_MODEL")]
    pub openai_model: Option<String>,
    /// OpenAI's URL, such as a gateway's.
    #[env("OPENAI_BASE_URL")]
    pub openai_base_url: Option<String>,
    /// Ollama's URL, `http://localhost:11434/v1` unless set.
    #[env("OLLAMA_URL")]
    pub ollama_url: Option<String>,
    /// Ollama's model, which the host names.
    #[env("OLLAMA_MODEL")]
    pub ollama_model: Option<String>,
    /// The key of an Ollama server behind one.
    #[env("OLLAMA_API_KEY")]
    pub ollama_api_key: Option<String>,
}

impl Settings {
    /// The provider that `AI_PROVIDER` names, `None` when it's unset, or the problem that keeps it from
    /// serving.
    pub fn provider(&self) -> Result<Option<ProviderTarget>, String> {
        let set = |value: &Option<String>| value.clone().filter(|value| !value.trim().is_empty());
        let Some(provider) = set(&self.provider) else {
            return Ok(None);
        };
        let provider = match provider.trim() {
            "anthropic" => {
                let key =
                    set(&self.anthropic_api_key).ok_or("AI_PROVIDER is anthropic, and ANTHROPIC_API_KEY isn't set")?;
                let mut anthropic = Anthropic::with_api_key(key);
                if let Some(model) = set(&self.anthropic_model) {
                    anthropic = anthropic.default_model(model);
                }
                if let Some(url) = set(&self.anthropic_base_url) {
                    anthropic = anthropic.base_url(url);
                }
                ProviderTarget::from(anthropic)
            }
            "openai" => {
                let key = set(&self.openai_api_key).ok_or("AI_PROVIDER is openai, and OPENAI_API_KEY isn't set")?;
                let mut openai = OpenAi::with_api_key(key);
                if let Some(model) = set(&self.openai_model) {
                    openai = openai.default_model(model);
                }
                if let Some(url) = set(&self.openai_base_url) {
                    openai = openai.base_url(url);
                }
                ProviderTarget::from(openai)
            }
            "ollama" => {
                let model = set(&self.ollama_model).ok_or("AI_PROVIDER is ollama, and OLLAMA_MODEL isn't set")?;
                let url = set(&self.ollama_url).unwrap_or_else(|| "http://localhost:11434/v1".to_owned());
                let mut ollama = OpenAiCompatible::new(url).default_model(model);
                if let Some(key) = set(&self.ollama_api_key) {
                    ollama = ollama.api_key(key);
                }
                ProviderTarget::from(ollama)
            }
            other => {
                return Err(format!(
                    "AI_PROVIDER is `{other}`, which is none of anthropic, openai and ollama: name another endpoint \
                     in code with `Assistant::provider(OpenAiCompatible::new(url))`"
                ));
            }
        };
        Ok(Some(provider))
    }
}

impl fmt::Debug for Settings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Settings")
            .field("provider", &self.provider)
            .field("anthropic_model", &self.anthropic_model)
            .field("anthropic_base_url", &shown_url(&self.anthropic_base_url))
            .field("openai_model", &self.openai_model)
            .field("openai_base_url", &shown_url(&self.openai_base_url))
            .field("ollama_url", &shown_url(&self.ollama_url))
            .field("ollama_model", &self.ollama_model)
            .finish_non_exhaustive()
    }
}

// A URL as `Debug` shows it, without the credentials that a gateway's user, query or fragment may hold.
fn shown_url(url: &Option<String>) -> Option<String> {
    let url = url.as_deref()?;
    Some(match Url::parse(url) {
        Ok(mut url) => {
            // Only a URL that can't have them refuses a user and a password, and it has neither.
            let _ = url.set_username("");
            let _ = url.set_password(None);
            url.set_query(None);
            url.set_fragment(None);
            url.to_string()
        }
        Err(_) => "[an address that doesn't parse]".to_owned(),
    })
}
