//! One step of the model as the run and its stored steps hold it, in the shape that both implementations share.
//! [`super::providers`] hands it to Laravel's AI SDK in the SDK's own types.

use laravel::stream::BoxStream;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a step writes, in order.
pub type StepStream = BoxStream<'static, laravel::Result<StepEvent>>;

/// One step of a model: what it reads and what it may call.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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
    /// A user's message of text.
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: vec![ContentPart::Text { text: text.into() }],
            replay_blocks: Vec::new(),
        }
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
pub struct ToolCall {
    /// The call's ID, which its result names.
    pub id: String,
    /// The tool's name.
    pub name: String,
    /// The call's arguments.
    pub arguments: Value,
}

/// What a tool call gave the model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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

/// A tool that a step may call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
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
pub enum StepEvent {
    /// A piece of the answer's text, a refusal's included.
    TextDelta {
        /// The piece.
        delta: String,
    },
    /// A tool call, once its arguments are whole.
    ToolCall(ToolCall),
    /// The step's end, with all that it wrote.
    Finish(StepResponse),
}

/// All that a step wrote.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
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

/// Why a step ended.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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
