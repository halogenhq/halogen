use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use laravel::stream::BoxStream;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A model behind an API, which writes one step of an answer: [`Anthropic`](super::Anthropic),
/// [`OpenAi`](super::OpenAi), [`OpenAiCompatible`](super::OpenAiCompatible), or a host's own.
///
/// A step is one call of the model. The assistant runs its tools between steps and holds the
/// conversation, so a provider keeps no state.
pub trait TextProvider: Send + Sync + 'static {
    /// Sends `request` and streams what the model writes, ending with [`StepEvent::Finish`]. It fails
    /// before its first event when the provider refuses the request, and after it when the stream
    /// breaks. An error never shows the provider's key.
    fn stream_step(&self, request: &StepRequest) -> impl Future<Output = laravel::Result<StepStream>> + Send;
}

/// What a step writes, in order.
pub type StepStream = BoxStream<'static, laravel::Result<StepEvent>>;

/// A provider whose type a host chooses at run time, such as a tenant's own key with its own wire.
#[derive(Clone)]
pub struct BoxTextProvider(Arc<dyn ErasedProvider>);

impl BoxTextProvider {
    /// Boxes `provider`.
    pub fn new(provider: impl TextProvider) -> Self {
        Self(Arc::new(provider))
    }
}

impl fmt::Debug for BoxTextProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BoxTextProvider")
    }
}

impl TextProvider for BoxTextProvider {
    fn stream_step(&self, request: &StepRequest) -> impl Future<Output = laravel::Result<StepStream>> + Send {
        let (provider, request) = (Arc::clone(&self.0), request.clone());
        async move { provider.stream_step(&request).await }
    }
}

trait ErasedProvider: Send + Sync {
    fn stream_step<'a>(
        &'a self,
        request: &'a StepRequest,
    ) -> Pin<Box<dyn Future<Output = laravel::Result<StepStream>> + Send + 'a>>;
}

impl<P: TextProvider> ErasedProvider for P {
    fn stream_step<'a>(
        &'a self,
        request: &'a StepRequest,
    ) -> Pin<Box<dyn Future<Output = laravel::Result<StepStream>> + Send + 'a>> {
        Box::pin(TextProvider::stream_step(self, request))
    }
}

/// One step of a model: what it reads and what it may call.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct StepRequest {
    /// The model, or `None` for the provider's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Words for the model before the messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// The conversation so far, the steps of the run included.
    pub messages: Vec<Message>,
    /// The tools that the model may call.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<ToolDefinition>,
    /// The most tokens that the step writes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
}

/// A message of the conversation that a step reads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Message {
    /// Whose it is.
    pub role: Role,
    /// Its parts, in order.
    pub content: Vec<ContentPart>,
    /// An assistant message's blocks of the provider's own, which go back as they came within a run:
    /// Anthropic's thinking blocks and the Responses API's reasoning items.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replay_blocks: Vec<ReplayBlock>,
}

impl Message {
    /// A message of `role`, without blocks of the provider's own.
    pub const fn new(role: Role, content: Vec<ContentPart>) -> Self {
        Self {
            role,
            content,
            replay_blocks: Vec::new(),
        }
    }

    /// A user's message of text.
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: vec![ContentPart::Text { text: text.into() }],
            replay_blocks: Vec::new(),
        }
    }

    pub(crate) fn text(&self) -> String {
        self.content
            .iter()
            .filter_map(|part| match part {
                ContentPart::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    pub(crate) fn tool_calls(&self) -> impl Iterator<Item = &ToolCall> {
        self.content.iter().filter_map(|part| match part {
            ContentPart::ToolCall(call) => Some(call),
            _ => None,
        })
    }

    pub(crate) fn tool_results(&self) -> impl Iterator<Item = &ToolResult> {
        self.content.iter().filter_map(|part| match part {
            ContentPart::ToolResult(result) => Some(result),
            _ => None,
        })
    }
}

/// Whose a message is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Role {
    /// The user's.
    User,
    /// A step's answer.
    Assistant,
    /// The results of a step's tool calls.
    Tool,
}

/// A part of a message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum ContentPart {
    /// Text.
    Text {
        /// The text.
        text: String,
    },
    /// A tool call of a step.
    ToolCall(ToolCall),
    /// The result of a tool call, for the next step.
    ToolResult(ToolResult),
}

/// A tool call, once its arguments are whole.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct ToolCall {
    /// The call's ID, which its result names.
    pub id: String,
    /// The tool's name.
    pub name: String,
    /// The call's arguments.
    pub arguments: Value,
}

impl ToolCall {
    /// A call of the tool `name`.
    pub fn new(id: impl Into<String>, name: impl Into<String>, arguments: Value) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            arguments,
        }
    }
}

/// What a tool call gave the model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct ToolResult {
    /// The call's ID.
    pub id: String,
    /// The tool's name.
    pub name: String,
    /// What the model reads.
    pub output: String,
    /// Whether the call failed, which a wire tells the model where it can.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub failed: bool,
    /// Whether the user declined the call, which a wire tells the model as a failure.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub denied: bool,
}

impl ToolResult {
    /// What the call `id` of the tool `name` gave, once it succeeded.
    pub fn new(id: impl Into<String>, name: impl Into<String>, output: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            output: output.into(),
            failed: false,
            denied: false,
        }
    }
}

/// A tool that a step may call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ToolDefinition {
    /// A function of the panel's, with its arguments' JSON Schema.
    Function {
        /// Its name.
        name: String,
        /// What it does, for the model.
        description: String,
        /// The JSON Schema of its arguments.
        parameters: Value,
    },
}

/// A block of the provider's own that an assistant message carries back within a run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
#[non_exhaustive]
pub struct ReplayBlock {
    /// The block, as the provider wrote it.
    pub data: Value,
}

impl ReplayBlock {
    /// Wraps a block of the provider's.
    pub fn new(data: Value) -> Self {
        Self { data }
    }
}

/// What a step writes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum StepEvent {
    /// A piece of the answer's text, a refusal's included.
    TextDelta {
        /// The piece.
        delta: String,
    },
    /// A tool call, once its arguments are whole.
    ToolCall(ToolCall),
    /// The step's tokens so far, each time the provider counts them.
    Usage(Usage),
    /// The step's end, with all that it wrote.
    Finish(StepResponse),
}

/// All that a step wrote.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StepResponse {
    /// Its text.
    pub text: String,
    /// Its tool calls, in order.
    pub tool_calls: Vec<ToolCall>,
    /// Why it ended.
    pub finish_reason: FinishReason,
    /// Its tokens.
    pub usage: Usage,
    /// Its blocks of the provider's own, for its message within the run.
    pub replay_blocks: Vec<ReplayBlock>,
}

impl StepResponse {
    /// A step that ended for `finish_reason` and wrote nothing.
    pub fn new(finish_reason: FinishReason) -> Self {
        Self {
            finish_reason,
            ..Self::default()
        }
    }

    /// Sets the [`text`](Self::text).
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    /// Sets the [`tool_calls`](Self::tool_calls).
    pub fn tool_calls(mut self, calls: Vec<ToolCall>) -> Self {
        self.tool_calls = calls;
        self
    }

    /// Sets the [`usage`](Self::usage).
    pub fn usage(mut self, usage: Usage) -> Self {
        self.usage = usage;
        self
    }

    /// Sets the [`replay_blocks`](Self::replay_blocks).
    pub fn replay_blocks(mut self, blocks: Vec<ReplayBlock>) -> Self {
        self.replay_blocks = blocks;
        self
    }
}

/// Why a step ended.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum FinishReason {
    /// The answer is whole.
    #[default]
    Stop,
    /// The model waits for its tool calls' results.
    ToolCalls,
    /// The step wrote its most tokens.
    Length,
    /// The model refused, or the provider's filter stopped it.
    ContentFilter,
    /// A reason that the wire doesn't name.
    Unknown,
}

/// Tokens as the provider counts them. A count that the provider doesn't give, or gives as zero, is
/// `None`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usage {
    /// Every token that the step read, those of a prompt cache included.
    pub input_tokens: u64,
    /// Every token that the step wrote, its reasoning included.
    pub output_tokens: u64,
    /// Input tokens read from a prompt cache.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_read_input_tokens: Option<u64>,
    /// Input tokens written to a prompt cache.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_write_input_tokens: Option<u64>,
    /// Output tokens of reasoning.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_tokens: Option<u64>,
}

impl Usage {
    /// The tokens that a step read and wrote, of a provider that counts nothing else.
    pub const fn new(input_tokens: u64, output_tokens: u64) -> Self {
        Self {
            input_tokens,
            output_tokens,
            cache_read_input_tokens: None,
            cache_write_input_tokens: None,
            reasoning_tokens: None,
        }
    }
}

/// A step that a provider failed, with the provider's own message and never its key.
#[derive(Debug)]
pub(crate) struct ProviderError {
    pub(crate) status: Option<u16>,
    message: String,
    // The wait that the provider asked for before the request goes again.
    pub(crate) retry_after: Option<std::time::Duration>,
    // The provider couldn't be reached.
    pub(crate) lost: bool,
}

impl ProviderError {
    pub(crate) fn new(status: Option<u16>, message: String) -> Self {
        Self {
            status,
            message,
            retry_after: None,
            lost: false,
        }
    }

    pub(crate) fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ProviderError {}
