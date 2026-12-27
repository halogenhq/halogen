//! The newsroom's assistant without a key: a provider of The Forge's own that answers the questions of
//! `conformance/assistant/script.json` with real tool calls, words its answers in the user's language
//! from what the calls returned, and says that it is a script to any other question. `AI_PROVIDER`
//! replaces it with a model.

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::LazyLock;

use halogen::assistant::{
    BoxTextProvider, ContentPart, FinishReason, Message, Role, Settings, StepEvent, StepRequest, StepResponse,
    StepStream, TextProvider, ToolCall, ToolResult, is_failoverable,
};
use laravel::lang;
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
    discussion: Discussion,
    otherwise: String,
    #[serde(rename = "otherwiseNone")]
    otherwise_none: String,
    // The answer to a failed call, by the code of its error, or else `default`.
    failed: BTreeMap<String, String>,
    declined: String,
    #[serde(rename = "declinedSome")]
    declined_some: String,
}

#[derive(Deserialize)]
struct Question {
    ask: String,
    #[serde(default)]
    roles: Vec<crate::models::Role>,
    steps: Vec<Step>,
}

// The one question that the script answers in a record's discussion, where it has no tools.
#[derive(Deserialize)]
struct Discussion {
    ask: String,
    say: String,
    none: String,
    otherwise: String,
}

#[derive(Deserialize)]
struct Step {
    say: Option<String>,
    // The words in the singular, and the `{n/pointer}` of the number that picks between the two.
    one: Option<String>,
    count: Option<String>,
    #[serde(default)]
    calls: Vec<Call>,
    // The words in place of the step, which the script ends with, once each of its calls is left out.
    none: Option<String>,
}

#[derive(Deserialize)]
struct Call {
    tool: String,
    // The `{n/pointer}` of a number that leaves the call out at 0, as the `count` of an empty list.
    when: Option<String>,
    input: Value,
}

/// The questions of the script that an empty conversation offers `role`: those that the role may do.
pub fn suggestions(role: crate::models::Role) -> Vec<&'static str> {
    SCRIPT
        .questions
        .iter()
        .filter(|question| question.roles.contains(&role))
        .map(|question| question.ask.as_str())
        .collect()
}

/// The screen that the script shows under `title` in the current locale, as `show-screen` takes it.
pub fn screen(title: &str) -> Option<halogen::schema::Screen> {
    SCRIPT
        .questions
        .iter()
        .flat_map(|question| &question.steps)
        .flat_map(|step| &step.calls)
        .filter(|call| call.tool == "show-screen")
        .filter_map(|call| resolved(&call.input, &[]).ok())
        .find(|input| input["title"] == title)
        .and_then(|input| serde_json::from_value(input).ok())
}

/// The provider that `AI_PROVIDER` names, with the script in its place for a step that it refuses as busy, or else the
/// script, as `role` asks it.
pub async fn provider(role: crate::models::Role) -> laravel::Result<BoxTextProvider> {
    let named = laravel::config()
        .section::<Settings>()
        .provider()
        .map_err(laravel::Error::msg)?;
    Ok(match named {
        Some(model) => BoxTextProvider::new(Live {
            model,
            busy: Busy(role),
        }),
        None => BoxTextProvider::new(Scripted(role)),
    })
}

// A model, with `busy` in its place for a step that it refuses before its first event.
struct Live {
    model: BoxTextProvider,
    busy: Busy,
}

impl TextProvider for Live {
    fn stream_step(&self, request: &StepRequest) -> impl Future<Output = laravel::Result<StepStream>> + Send {
        let (model, busy, request) = (self.model.clone(), self.busy, request.clone());
        async move {
            let mut events = match model.stream_step(&request).await {
                Err(error) if is_failoverable(&error) => return busy.stream_step(&request).await,
                events => events?,
            };
            match events.next().await {
                Some(Err(error)) if is_failoverable(&error) => busy.stream_step(&request).await,
                Some(first) => Ok(laravel::stream::iter([first]).chain(events).boxed()),
                None => Ok(events),
            }
        }
    }
}

// The script in the model's place, for a step that the model refused as rate-limited, out of credits, overloaded or
// unreachable, as `is_failoverable` reads it. The turn's first such step opens with a line that says so. A turn whose
// steps the model had begun ends there instead, with a line that asks for the question again in a minute.
#[derive(Debug, Clone, Copy)]
struct Busy(crate::models::Role);

impl TextProvider for Busy {
    fn stream_step(&self, request: &StepRequest) -> impl Future<Output = laravel::Result<StepStream>> + Send {
        let note = lang::get!("The live model is busy, so the demo's script answers this one.");
        let asked = turn_of(&request.messages);
        let events = match scripted_since(&request.messages, &note) {
            Some(scripted) => answer(&scripted, self.0),
            None if asked.len() < request.messages.len() => Ok(finish(
                format!(
                    "{note}\n\n{}",
                    lang::get!(
                        "The model had already started on this question, so ask it again in a minute for its full \
                         answer."
                    )
                ),
                Vec::new(),
            )),
            None => answer(asked, self.0).map(|events| noted(events, &note)),
        };
        async move { Ok(laravel::stream::iter(events?.into_iter().map(Ok)).boxed()) }
    }
}

// The messages up to the last user message, without the steps that the model took since.
fn turn_of(messages: &[Message]) -> &[Message] {
    let asked = messages.iter().rposition(|message| message.role == Role::User);
    &messages[..asked.map_or(0, |asked| asked + 1)]
}

// The turn's messages as the script reads them, once it answers the turn: those before the model's steps that it
// replaced, then its own, whose first opens with `note`. `None` while the model answers the turn.
fn scripted_since(messages: &[Message], note: &str) -> Option<Vec<Message>> {
    let asked = messages.iter().rposition(|message| message.role == Role::User)?;
    let first = messages[asked + 1..]
        .iter()
        .position(|message| message.role == Role::Assistant && words(message).starts_with(note))?;
    Some([&messages[..=asked], &messages[asked + 1 + first..]].concat())
}

// A step's events under `note`, which opens its text.
fn noted(mut events: Vec<StepEvent>, note: &str) -> Vec<StepEvent> {
    for event in &mut events {
        if let StepEvent::Finish(response) = event {
            response.text = if response.text.is_empty() {
                note.to_owned()
            } else {
                format!("{note}\n\n{}", response.text)
            };
        }
    }
    let says_more = events.iter().any(|event| matches!(event, StepEvent::TextDelta { .. }));
    let delta = if says_more {
        format!("{note}\n\n")
    } else {
        note.to_owned()
    };
    events.insert(0, StepEvent::TextDelta { delta });
    events
}

/// The script, as a provider, for a user of the role that it holds.
#[derive(Debug, Clone, Copy)]
pub struct Scripted(crate::models::Role);

impl TextProvider for Scripted {
    fn stream_step(&self, request: &StepRequest) -> impl Future<Output = laravel::Result<StepStream>> + Send {
        let events = if request.tools.is_empty() {
            Ok(finish(discuss(&request.messages), Vec::new()))
        } else {
            answer(&request.messages, self.0)
        };
        async move { Ok(laravel::stream::iter(events?.into_iter().map(Ok)).boxed()) }
    }
}

// What a record's discussion asks, by its question marks.
fn discuss(messages: &[Message]) -> String {
    #[derive(Deserialize)]
    struct Said {
        author: Option<String>,
        text: String,
    }

    let script = &SCRIPT.discussion;
    let text = messages.last().map(words).unwrap_or_default();
    let (question, thread) = text.split_once("\n\n<context>\n").unwrap_or((&text, ""));
    let question = question.trim().to_lowercase();
    let mentioned = [lang::get!("Assistant"), "Assistant".to_owned()]
        .iter()
        .find_map(|name| question.strip_prefix(&format!("@{}", name.to_lowercase())))
        .unwrap_or(&question)
        .trim_start_matches([' ', ',', ':']);
    if mentioned != lang::get!(&script.ask).to_lowercase() && mentioned != script.ask.to_lowercase() {
        return lang::get!(&script.otherwise);
    }
    let asks: Vec<String> = thread
        .lines()
        .filter_map(|line| serde_json::from_str::<Said>(line).ok())
        .filter(|said| said.text.contains('?'))
        .map(|said| {
            let author = said.author.unwrap_or_else(|| lang::get!("Former user"));
            format!("- **{author}**: {}", said.text)
        })
        .collect();
    if asks.is_empty() {
        return lang::get!(&script.none);
    }
    lang::get!(&script.say, messages = asks.join("\n"))
}

// One step of the conversation that `messages` holds: the next step of the question that its last user message asks.
// Any other message gets the questions that `role` may ask.
fn answer(messages: &[Message], role: crate::models::Role) -> laravel::Result<Vec<StepEvent>> {
    let Some(asked) = messages.iter().rposition(|message| message.role == Role::User) else {
        return Ok(finish(String::new(), Vec::new()));
    };
    let since = &messages[asked + 1..];
    let text = words(&messages[asked]);
    let question = text.split("\n\n<context>").next().unwrap_or_default().trim();
    let asked_for = |words: &str| words.trim().to_lowercase() == question.to_lowercase();
    let Some(script) = SCRIPT
        .questions
        .iter()
        .filter(|known| known.roles.contains(&role))
        .find(|known| asked_for(&lang::get!(&known.ask)) || asked_for(&known.ask))
    else {
        let questions: Vec<String> = suggestions(role)
            .into_iter()
            .map(|question| lang::get!(question))
            .collect();
        let words = if questions.is_empty() {
            lang::get!(&SCRIPT.otherwise_none)
        } else {
            let list: Vec<String> = questions.iter().map(|question| format!("- {question}")).collect();
            lang::get!(&SCRIPT.otherwise, questions = list.join("\n"))
        };
        return Ok(finish(words, Vec::new()));
    };
    let results: Vec<&ToolResult> = since.iter().flat_map(tool_results).collect();
    // The error's message is the panel's words for the model, so the answer says what its code means.
    if let Some(failed) = results.iter().find(|result| result.failed && !result.denied) {
        let code = serde_json::from_str::<Value>(&failed.output)
            .ok()
            .and_then(|output| output.get("error").and_then(Value::as_str).map(str::to_owned));
        let words = code
            .and_then(|code| SCRIPT.failed.get(&code))
            .or_else(|| SCRIPT.failed.get("default"))
            .expect("script.schema.json requires the failed answers' default");
        return Ok(finish(lang::get!(words), Vec::new()));
    }
    // The last step's results answer its proposals, which the user may decline all or some of.
    let last: Vec<&ToolResult> = since
        .iter()
        .rfind(|message| message.role == Role::Tool)
        .map(|message| tool_results(message).collect())
        .unwrap_or_default();
    let declined = last.iter().filter(|result| result.denied).count();
    if declined > 0 {
        let words = if declined == last.len() {
            &SCRIPT.declined
        } else {
            &SCRIPT.declined_some
        };
        return Ok(finish(lang::get!(words), Vec::new()));
    }
    let answered = since.iter().filter(|message| message.role == Role::Assistant).count();
    let Some(step) = script.steps.get(answered) else {
        return Ok(finish(String::new(), Vec::new()));
    };
    let outputs: Vec<Value> = results
        .iter()
        .map(|result| serde_json::from_str(&result.output).unwrap_or(Value::Null))
        .collect();
    // Each step numbers its calls from 0 again, as some endpoints do: the panel names the calls itself.
    let calls: Vec<ToolCall> = step
        .calls
        .iter()
        .enumerate()
        .filter(|(_, call)| {
            let count = call.when.as_deref().and_then(|when| looked_up(when, &outputs));
            count.and_then(|count| count.as_u64()) != Some(0)
        })
        .map(|(index, call)| {
            Ok(ToolCall {
                id: format!("call_{index}"),
                name: call.tool.clone(),
                arguments: resolved(&call.input, &outputs)?,
            })
        })
        .collect::<laravel::Result<_>>()?;
    if let Some(none) = step.none.as_ref().filter(|_| calls.is_empty()) {
        return Ok(finish(lang::get!(none), calls));
    }
    let words = match (&step.say, &step.count) {
        (Some(words), Some(count)) => {
            let count = looked_up(count, &outputs)
                .and_then(|count| count.as_u64())
                .unwrap_or_default();
            lang::choice!(count, step.one.as_deref().unwrap_or(words), words)
        }
        (Some(words), None) => lang::get!(words),
        (None, _) => String::new(),
    };
    Ok(finish(filled(&words, &outputs), calls))
}

// The results of a message's tool calls.
fn tool_results(message: &Message) -> impl Iterator<Item = &ToolResult> {
    message.content.iter().filter_map(|part| match part {
        ContentPart::ToolResult(result) => Some(result),
        _ => None,
    })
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

// A call's input with the values of the earlier calls' outputs that it names: a string that is `{n/pointer}` alone
// becomes the value there, and `{ "$each": "{n/pointer}", "key": k, "value": v }` an object of each listed item's `k`
// field to its `v` field.
fn resolved(input: &Value, outputs: &[Value]) -> laravel::Result<Value> {
    match input {
        Value::String(text) if is_reference(text) => looked_up(text, outputs).ok_or_else(|| {
            laravel::Error::msg(format!("the script names {text}, which no earlier call's output holds"))
        }),
        Value::Array(items) => items.iter().map(|item| resolved(item, outputs)).collect(),
        Value::Object(fields) if fields.contains_key("$words") => {
            let words = fields["$words"].as_str().unwrap_or_default();
            Ok(Value::String(lang::get!(words)))
        }
        Value::Object(fields) => match fields.get("$each").and_then(Value::as_str) {
            Some(each) => {
                let field = |name: &str| fields.get(name).and_then(Value::as_str).unwrap_or_default();
                let Some(Value::Array(items)) = looked_up(each, outputs) else {
                    return Err(laravel::Error::msg(format!(
                        "the script takes each of {each}, which no earlier call's output lists"
                    )));
                };
                Ok(items
                    .iter()
                    .map(|item| {
                        let key = match &item[field("key")] {
                            Value::String(key) => key.clone(),
                            key => key.to_string(),
                        };
                        (key, item[field("value")].clone())
                    })
                    .collect())
            }
            None => fields
                .iter()
                .map(|(name, value)| Ok((name.clone(), resolved(value, outputs)?)))
                .collect(),
        },
        other => Ok(other.clone()),
    }
}

// Whether `text` is a `{n/pointer}` alone.
fn is_reference(text: &str) -> bool {
    text.strip_prefix('{')
        .and_then(|text| text.strip_suffix('}'))
        .and_then(|name| name.split_once('/'))
        .is_some_and(|(call, pointer)| {
            !call.is_empty() && call.bytes().all(|byte| byte.is_ascii_digit()) && !pointer.contains(['{', '}'])
        })
}

// The value of a `{n/pointer}`, whose `*` takes each item of a list.
fn looked_up(name: &str, outputs: &[Value]) -> Option<Value> {
    let (call, pointer) = name.strip_prefix('{')?.strip_suffix('}')?.split_once('/')?;
    let output = outputs.get(call.parse::<usize>().ok()?)?;
    walked(output, &pointer.split('/').collect::<Vec<_>>())
}

fn walked(value: &Value, tokens: &[&str]) -> Option<Value> {
    let Some((token, rest)) = tokens.split_first() else {
        return Some(value.clone());
    };
    match (value, *token) {
        (Value::Array(items), "*") => items.iter().map(|item| walked(item, rest)).collect(),
        (Value::Array(items), index) => walked(items.get(index.parse::<usize>().ok()?)?, rest),
        (Value::Object(fields), name) => walked(fields.get(name)?, rest),
        _ => None,
    }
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
        ..StepResponse::default()
    }));
    events
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::models::Role as Staff;

    fn text_of(events: &[StepEvent]) -> String {
        events
            .iter()
            .filter_map(|event| match event {
                StepEvent::TextDelta { delta } => Some(delta.as_str()),
                _ => None,
            })
            .collect()
    }

    #[laravel::test(app = crate::testing::create)]
    fn a_question_that_the_script_knows_gets_its_first_step(_app: laravel::Application) {
        let events = answer(
            &[Message::user(
                "  approve the pending comments that aren't spam \n\n<context>\nToday</context>",
            )],
            Staff::Moderator,
        )
        .unwrap();
        let Some(StepEvent::Finish(response)) = events.last() else {
            panic!("the step ends with its response");
        };
        assert_eq!(response.finish_reason, FinishReason::ToolCalls);
        assert_eq!(response.tool_calls[0].id, "call_0");
        assert_eq!(response.tool_calls[0].name, "list-records");
    }

    #[laravel::test(app = crate::testing::create)]
    fn another_question_hears_that_the_assistant_runs_a_script_and_the_questions_that_the_role_may_ask(
        _app: laravel::Application,
    ) {
        let poem = [Message::user("Write me a poem")];
        let moderator = text_of(&answer(&poem, Staff::Moderator).unwrap());
        assert!(moderator.starts_with("This assistant runs a script"));
        assert!(moderator.ends_with(
            ":\n\n- Approve the pending comments that aren't spam\n- Delete the spam comments\n- Clear the \
             comment queue"
        ));
        assert!(!moderator.contains("Publish the ready ones"));
        let viewer = text_of(&answer(&poem, Staff::Viewer).unwrap());
        assert!(viewer.ends_with(":\n\n- Delete the spam comments"), "{viewer}");
    }

    // A step's results, with the outputs and the user's declines that `results` gives each call.
    fn results(results: &[(Value, bool)]) -> Message {
        Message {
            role: Role::Tool,
            content: results
                .iter()
                .enumerate()
                .map(|(index, (output, denied))| {
                    ContentPart::ToolResult(ToolResult {
                        id: format!("call_{index}"),
                        name: "run-action".to_owned(),
                        output: output.to_string(),
                        failed: false,
                        denied: *denied,
                    })
                })
                .collect(),
            replay_blocks: Vec::new(),
        }
    }

    #[laravel::test(app = crate::testing::create)]
    fn a_declined_proposal_ends_the_script_with_what_ran_and_what_the_user_declined(_app: laravel::Application) {
        let cleared = |declined: [bool; 2]| {
            let step = results(&[(json!({}), declined[0]), (json!({}), declined[1])]);
            text_of(&answer(&[Message::user("Clear the comment queue"), step], Staff::Moderator).unwrap())
        };
        assert_eq!(cleared([true, true]), "Nothing ran, since you declined it.");
        assert_eq!(
            cleared([false, true]),
            "I ran what you approved, and nothing that you declined."
        );
    }

    #[laravel::test(app = crate::testing::create)]
    fn the_closing_words_take_the_plural_form_of_their_count(_app: laravel::Application) {
        let answered = Message {
            role: Role::Assistant,
            content: Vec::new(),
            replay_blocks: Vec::new(),
        };
        let published = |count: u64| {
            let messages = [
                Message::user("Publish the ready ones"),
                answered.clone(),
                results(&[(json!({ "count": count, "records": [] }), false)]),
                answered.clone(),
                results(&[(json!({}), false)]),
            ];
            text_of(&answer(&messages, Staff::Editor).unwrap())
        };
        assert_eq!(published(1), "Published the post that was ready.");
        assert_eq!(published(3), "Published the 3 posts that were ready.");
    }

    // The script asks for no write of a list that came back empty.
    #[laravel::test(app = crate::testing::create)]
    fn a_step_leaves_out_the_calls_of_an_empty_list_and_says_so(_app: laravel::Application) {
        let after = |question: &str, role, counts: &[u64]| {
            let read: Vec<_> = counts
                .iter()
                .map(|count| (json!({ "count": count, "records": [] }), false))
                .collect();
            let asked = Message {
                role: Role::Assistant,
                content: Vec::new(),
                replay_blocks: Vec::new(),
            };
            answer(&[Message::user(question), asked, results(&read)], role).unwrap()
        };
        let nothing = after("Publish the ready ones", Staff::Editor, &[0]);
        assert_eq!(text_of(&nothing), "There is nothing ready to publish.");
        let Some(StepEvent::Finish(response)) = nothing.last() else {
            panic!("the step ends with its response");
        };
        assert!(response.tool_calls.is_empty());
        let spam = after("Clear the comment queue", Staff::Moderator, &[0, 2]);
        let Some(StepEvent::Finish(response)) = spam.last() else {
            panic!("the step ends with its response");
        };
        assert_eq!(response.tool_calls.len(), 1);
        assert_eq!(response.tool_calls[0].arguments["selection"]["tab"], "spam");
    }

    #[laravel::test(app = crate::testing::create)]
    fn a_refused_call_ends_the_script_with_what_its_code_means_and_not_its_message(_app: laravel::Application) {
        let refused = |error: Value| {
            let messages = [
                Message::user("Approve the pending comments that aren't spam"),
                Message {
                    role: Role::Tool,
                    content: vec![ContentPart::ToolResult(ToolResult {
                        id: "call_0".to_owned(),
                        name: "list-records".to_owned(),
                        output: error.to_string(),
                        failed: true,
                        denied: false,
                    })],
                    replay_blocks: Vec::new(),
                },
            ];
            text_of(&answer(&messages, Staff::Moderator).unwrap())
        };
        assert_eq!(
            refused(json!({ "error": "forbidden", "message": "The user may not do this: it takes `mfa`." })),
            "I couldn't do that: you may not."
        );
        assert_eq!(
            refused(json!({ "error": "failed", "message": "The call failed on the server." })),
            "I couldn't do that."
        );
        assert_eq!(refused(json!("not JSON of an error")), "I couldn't do that.");
    }

    #[laravel::test(app = crate::testing::create)]
    fn a_question_that_the_role_may_not_ask_hears_the_questions_that_it_may(_app: laravel::Application) {
        let asked = [Message::user("Publish the ready ones")];
        let moderator = text_of(&answer(&asked, Staff::Moderator).unwrap());
        assert!(moderator.starts_with("This assistant runs a script"), "{moderator}");
        assert!(!moderator.contains("Publish the ready ones"), "{moderator}");
    }

    #[test]
    fn the_words_take_a_value_from_a_call_s_output() {
        let outputs = [json!({ "count": 2, "records": [{ "title": "Rust in production" }] })];
        assert_eq!(
            filled("Published the {0/count} posts, first {0/records/0/title}.", &outputs),
            "Published the 2 posts, first Rust in production."
        );
    }

    #[test]
    fn a_call_takes_the_keys_and_the_versions_of_an_earlier_list() {
        let outputs = [json!({ "records": [{ "key": "4", "version": 7 }, { "key": "12", "version": 3 }] })];
        let input = json!({
            "action": "publish-selected",
            "keys": "{0/records/*/key}",
            "versions": { "$each": "{0/records}", "key": "key", "value": "version" },
        });
        assert_eq!(
            resolved(&input, &outputs).unwrap(),
            json!({ "action": "publish-selected", "keys": ["4", "12"], "versions": { "4": 7, "12": 3 } })
        );
        assert!(resolved(&json!({ "keys": "{1/records/*/key}" }), &outputs).is_err());
    }
}
