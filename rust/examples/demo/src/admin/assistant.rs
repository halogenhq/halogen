//! The newsroom's assistant without a key: a provider of The Forge's own that answers the questions of
//! `conformance/assistant/script.json` with real tool calls, words its answers from what the calls
//! returned, and says that it is a script to any other question. `AI_PROVIDER` replaces it with a model.

use std::future::Future;
use std::sync::LazyLock;

use halogen::assistant::{
    BoxTextProvider, ContentPart, FinishReason, Message, Role, Settings, StepEvent, StepRequest, StepResponse,
    StepStream, TextProvider, ToolCall, ToolResult, Usage,
};
use laravel::stream::StreamExt;
use serde::Deserialize;
use serde_json::Value;

/// The script, which the Go Forge reads too, from its copy.
static SCRIPT: LazyLock<Script> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../../conformance/assistant/script.json"))
        .expect("conformance/assistant/script.json is the script that script.schema.json describes")
});

#[derive(Deserialize)]
struct Script {
    questions: Vec<Question>,
    otherwise: String,
    failed: String,
}

#[derive(Deserialize)]
struct Question {
    ask: String,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    #[serde(default)]
    text: String,
    #[serde(default)]
    calls: Vec<Call>,
}

#[derive(Deserialize)]
struct Call {
    tool: String,
    input: Value,
}

/// The questions that an empty conversation offers: the script's.
pub fn suggestions() -> Vec<String> {
    SCRIPT.questions.iter().map(|question| question.ask.clone()).collect()
}

/// The provider that `AI_PROVIDER` names, or else the script.
pub async fn provider() -> laravel::Result<BoxTextProvider> {
    let named = laravel::config()
        .section::<Settings>()
        .provider()
        .map_err(laravel::Error::msg)?;
    Ok(named.unwrap_or_else(|| BoxTextProvider::new(Scripted)))
}

/// The script, as a provider.
#[derive(Debug, Clone, Copy)]
pub struct Scripted;

impl TextProvider for Scripted {
    fn stream_step(&self, request: &StepRequest) -> impl Future<Output = laravel::Result<StepStream>> + Send {
        let events = answer(&request.messages);
        async move { Ok(laravel::stream::iter(events.into_iter().map(Ok)).boxed()) }
    }
}

// One step of the conversation that `messages` holds: the next step of the question that its last user message asks.
fn answer(messages: &[Message]) -> Vec<StepEvent> {
    let Some(asked) = messages.iter().rposition(|message| message.role == Role::User) else {
        return finish(String::new(), Vec::new());
    };
    let since = &messages[asked + 1..];
    let text = words(&messages[asked]);
    let question = text.split("\n\n<context>").next().unwrap_or_default().trim();
    let Some(script) = SCRIPT
        .questions
        .iter()
        .find(|known| known.ask.trim().eq_ignore_ascii_case(question))
    else {
        let questions = suggestions().join(", ");
        return finish(SCRIPT.otherwise.replace("{questions}", &questions), Vec::new());
    };
    let results: Vec<&ToolResult> = since
        .iter()
        .flat_map(|message| &message.content)
        .filter_map(|part| match part {
            ContentPart::ToolResult(result) => Some(result),
            _ => None,
        })
        .collect();
    if let Some(refused) = results.iter().find(|result| result.failed || result.denied) {
        let output = serde_json::from_str::<Value>(&refused.output).ok();
        let error = output
            .as_ref()
            .and_then(|output| output.get("message"))
            .and_then(Value::as_str)
            .map_or_else(|| refused.output.clone(), str::to_owned);
        return finish(SCRIPT.failed.replace("{error}", &error), Vec::new());
    }
    let answered = since.iter().filter(|message| message.role == Role::Assistant).count();
    let Some(step) = script.steps.get(answered) else {
        return finish(String::new(), Vec::new());
    };
    let outputs: Vec<Value> = results
        .iter()
        .map(|result| serde_json::from_str(&result.output).unwrap_or(Value::Null))
        .collect();
    let asked_count = messages.iter().filter(|message| message.role == Role::User).count();
    let made = since
        .iter()
        .flat_map(|message| &message.content)
        .filter(|part| matches!(part, ContentPart::ToolCall(_)))
        .count();
    let calls = step
        .calls
        .iter()
        .enumerate()
        .map(|(index, call)| ToolCall {
            id: format!("call-{asked_count}-{}", made + index),
            name: call.tool.clone(),
            arguments: call.input.clone(),
        })
        .collect();
    finish(filled(&step.text, &outputs), calls)
}

// The text of a message's text parts.
fn words(message: &Message) -> String {
    message
        .content
        .iter()
        .filter_map(|part| match part {
            ContentPart::Text { text } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

// The words of a step with each `{n/pointer}` in place: the value at the pointer in the n-th call's output.
fn filled(text: &str, outputs: &[Value]) -> String {
    let mut filled = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        let placeholder = &rest[open + 1..open + close];
        let value = placeholder.split_once('/').and_then(|(call, pointer)| {
            let output = outputs.get(call.parse::<usize>().ok()?)?;
            output.pointer(&format!("/{pointer}"))
        });
        filled.push_str(&rest[..open]);
        match value {
            Some(Value::String(text)) => filled.push_str(text),
            Some(value) => filled.push_str(&value.to_string()),
            None => filled.push_str(&rest[open..=open + close]),
        }
        rest = &rest[open + close + 1..];
    }
    filled.push_str(rest);
    filled
}

// A step's events: its words in two deltas, the first half of its words and then a space and the rest, its calls,
// and its end.
fn finish(text: String, calls: Vec<ToolCall>) -> Vec<StepEvent> {
    let mut events = Vec::new();
    let words: Vec<&str> = text.split(' ').collect();
    if !text.is_empty() {
        let half = words.len().div_ceil(2);
        events.push(StepEvent::TextDelta {
            delta: words[..half].join(" "),
        });
        if half < words.len() {
            events.push(StepEvent::TextDelta {
                delta: format!(" {}", words[half..].join(" ")),
            });
        }
    }
    events.extend(calls.iter().cloned().map(StepEvent::ToolCall));
    let finish_reason = if calls.is_empty() {
        FinishReason::Stop
    } else {
        FinishReason::ToolCalls
    };
    events.push(StepEvent::Finish(StepResponse {
        text,
        tool_calls: calls,
        finish_reason,
        usage: Usage::default(),
        replay_blocks: Vec::new(),
    }));
    events
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn text_of(events: &[StepEvent]) -> String {
        events
            .iter()
            .filter_map(|event| match event {
                StepEvent::TextDelta { delta } => Some(delta.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_question_that_the_script_knows_gets_its_first_step() {
        let events = answer(&[Message::user(
            "  approve the pending comments that aren't spam \n\n<context>\nToday</context>",
        )]);
        let Some(StepEvent::Finish(response)) = events.last() else {
            panic!("the step ends with its response");
        };
        assert_eq!(response.finish_reason, FinishReason::ToolCalls);
        assert_eq!(response.tool_calls[0].id, "call-1-0");
        assert_eq!(response.tool_calls[0].name, "list-records");
    }

    #[test]
    fn another_question_hears_that_the_assistant_runs_a_script() {
        let events = answer(&[Message::user("Write me a poem")]);
        assert!(text_of(&events).starts_with("This assistant runs a script"));
        assert!(text_of(&events).contains("What waits for a review?"));
    }

    #[test]
    fn a_refused_call_ends_the_script_with_its_words() {
        let messages = [
            Message::user("Approve the pending comments that aren't spam"),
            Message {
                role: Role::Tool,
                content: vec![ContentPart::ToolResult(ToolResult {
                    id: "call-1-0".to_owned(),
                    name: "list-records".to_owned(),
                    output: json!({ "error": "forbidden", "message": "Only moderators approve comments." }).to_string(),
                    failed: true,
                    denied: false,
                })],
                replay_blocks: Vec::new(),
            },
        ];
        assert_eq!(
            text_of(&answer(&messages)),
            "I couldn't do that: Only moderators approve comments."
        );
    }

    #[test]
    fn the_words_take_a_value_from_a_call_s_output() {
        let outputs = [json!({ "count": 2, "records": [{ "title": "Rust in production" }] })];
        assert_eq!(
            filled("Published the {0/count} posts, first {0/records/0/title}.", &outputs),
            "Published the 2 posts, first Rust in production."
        );
    }
}
