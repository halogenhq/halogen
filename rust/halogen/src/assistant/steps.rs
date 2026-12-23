use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::provider::{ContentPart, Message, Role, ToolResult};
use crate::schema::{SharedContext, SharedContextLabel, UndoneRun};

/// The words that take an emptied result's place, which the model reads as a reason to call again.
const EMPTIED: &str = "{\"error\":\"emptied\",\"message\":\"This result belongs to an earlier answer and was \
                       emptied. Call the tool again to read it.\"}";

/// What a message's row keeps for the provider: its turns, and for an answer that waits, the calls
/// that it proposed, frozen. The browser never reads it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Steps {
    /// The user's words with what goes with them, or the answer's turns: what the model wrote, and the
    /// results of its calls.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) messages: Vec<Message>,
    /// The results of the step's calls that ran: while the step runs, so that the browser reads what a call showed
    /// as its output comes, and while it waits, until the answers to its proposals complete them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) results: Vec<ToolResult>,
    /// The calls that the answer proposed, which wait for the user until they answer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) proposals: Vec<Frozen>,
    /// What the user's message shares, and how the conversation names it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) shared: Vec<SharedContext>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) labels: Vec<SharedContextLabel>,
    /// Why the run failed, in the user's words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) error: Option<String>,
    /// The steps and the calls of the answer's run so far.
    #[serde(default)]
    pub(crate) steps: u32,
    #[serde(default)]
    pub(crate) calls: u32,
    /// Whether a later run emptied its results.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) emptied: bool,
    /// The provider's own ID of each call that the panel names otherwise, by the panel's name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) provider_ids: BTreeMap<String, String>,
    /// What the user's undos did with the calls of the answer to this message.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) undone: BTreeMap<String, UndoneRun>,
    /// The undone calls that this message told the model of.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) told: Vec<String>,
}

/// A call that waits for the user, as it will run once they approve: its arguments, with the
/// records that a selection matched in place of the selection, so that a record that comes to match
/// it since isn't touched.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Frozen {
    /// The approval's ID, a ULID.
    pub(crate) id: String,
    pub(crate) tool_call_id: String,
    pub(crate) tool: String,
    pub(crate) arguments: Map<String, Value>,
    /// When it lapses, in RFC 3339.
    pub(crate) expires_at: String,
    /// What the user answered, once they did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) approved: Option<bool>,
}

impl Steps {
    pub(crate) fn read(steps: &Value) -> Self {
        serde_json::from_value(steps.clone()).unwrap_or_default()
    }

    pub(crate) fn value(&self) -> Value {
        serde_json::to_value(self).unwrap_or_default()
    }

    /// Empties the results of the calls, which a later answer no longer needs: those that went back to
    /// the model, and those of a step that a stop cut short. Each keeps whether it failed, which a call's
    /// screen asks. Says whether it emptied any.
    pub(crate) fn empty(&mut self) -> bool {
        if self.emptied {
            return false;
        }
        self.emptied = true;
        let sent = self.messages.iter_mut().flat_map(|message| &mut message.content);
        let sent = sent.filter_map(|part| match part {
            ContentPart::ToolResult(result) => Some(result),
            _ => None,
        });
        for result in sent.chain(&mut self.results) {
            EMPTIED.clone_into(&mut result.output);
        }
        true
    }

    /// The proposals that wait for the user.
    pub(crate) fn waiting(&self) -> impl Iterator<Item = &Frozen> {
        self.proposals.iter().filter(|frozen| frozen.approved.is_none())
    }

    /// Drops what the provider asked back within one run, once the run has ended.
    pub(crate) fn settle(&mut self) {
        for message in &mut self.messages {
            message.replay_blocks.clear();
        }
    }

    /// The turns as the provider reads them: each call and its result under the provider's own ID.
    pub(crate) fn sent(&self) -> Vec<Message> {
        let provider_id = |id: &mut String| {
            if let Some(sent) = self.provider_ids.get(id.as_str()) {
                sent.clone_into(id);
            }
        };
        let mut messages = self.messages.clone();
        for part in messages.iter_mut().flat_map(|message| &mut message.content) {
            match part {
                ContentPart::ToolCall(call) => provider_id(&mut call.id),
                ContentPart::ToolResult(result) => provider_id(&mut result.id),
                ContentPart::Text { .. } => {}
            }
        }
        messages
    }
}

/// The conversation as a step sends it: the turns of `rows`, oldest first, from a user's message,
/// with a result for each call that has none, as a provider requires.
pub(crate) fn history(rows: impl IntoIterator<Item = Vec<Message>>) -> Vec<Message> {
    let mut messages: Vec<Message> = Vec::new();
    for turns in rows {
        for message in turns {
            if messages.is_empty() && message.role != Role::User {
                continue;
            }
            answer_open_calls(&mut messages, message.role == Role::Tool);
            messages.push(message);
        }
    }
    answer_open_calls(&mut messages, false);
    messages
}

// A call that a stopped or failed run left without a result gets one, before a message that isn't its results.
fn answer_open_calls(messages: &mut Vec<Message>, next_is_results: bool) {
    if next_is_results {
        return;
    }
    let Some(last) = messages.last() else {
        return;
    };
    if last.role != Role::Assistant {
        return;
    }
    let results: Vec<ContentPart> = last
        .tool_calls()
        .map(|call| {
            ContentPart::ToolResult(ToolResult {
                id: call.id.clone(),
                name: call.name.clone(),
                output: "{\"error\":\"unfinished\",\"message\":\"The answer ended before this call ran.\"}".to_owned(),
                failed: true,
                denied: false,
            })
        })
        .collect();
    if !results.is_empty() {
        messages.push(Message {
            role: Role::Tool,
            content: results,
            replay_blocks: Vec::new(),
        });
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::assistant::provider::ToolCall;

    fn calling(id: &str) -> Message {
        Message {
            role: Role::Assistant,
            content: vec![ContentPart::ToolCall(ToolCall {
                id: id.to_owned(),
                name: "list-records".to_owned(),
                arguments: json!({ "resource": "posts" }),
            })],
            replay_blocks: Vec::new(),
        }
    }

    #[test]
    fn the_history_starts_at_a_user_s_message_and_answers_each_open_call() {
        let older = [calling("call-0")];
        let asked = [Message::user("What waits?")];
        let stopped = [calling("call-1")];
        let again = [Message::user("And now?")];
        let history = history([older.to_vec(), asked.to_vec(), stopped.to_vec(), again.to_vec()]);
        let roles: Vec<Role> = history.iter().map(|message| message.role).collect();
        assert_eq!(roles, [Role::User, Role::Assistant, Role::Tool, Role::User]);
        let result = history[2].tool_results().next().unwrap();
        assert_eq!(result.id, "call-1");
        assert!(result.failed);
    }

    #[test]
    fn the_provider_reads_its_own_ids_where_the_panel_names_the_calls() {
        let mut stopped = calling("call-1-0");
        stopped.content.push(ContentPart::ToolCall(ToolCall {
            id: "call-1-1".to_owned(),
            name: "list-records".to_owned(),
            arguments: json!({}),
        }));
        let steps = Steps {
            messages: vec![stopped],
            provider_ids: BTreeMap::from([("call-1-0".to_owned(), String::new())]),
            ..Steps::default()
        };
        let history = history([vec![Message::user("What waits?")], steps.sent()]);
        let called: Vec<&str> = history[1].tool_calls().map(|call| call.id.as_str()).collect();
        let answered: Vec<&str> = history[2].tool_results().map(|result| result.id.as_str()).collect();
        assert_eq!(called, ["", "call-1-1"]);
        assert_eq!(answered, ["", "call-1-1"]);
        assert_eq!(steps.messages[0].tool_calls().next().unwrap().id, "call-1-0");
    }

    #[test]
    fn an_emptied_answer_keeps_its_calls_and_loses_what_they_read() {
        let mut steps = Steps {
            messages: vec![
                calling("call-1"),
                Message {
                    role: Role::Tool,
                    content: vec![ContentPart::ToolResult(ToolResult {
                        id: "call-1".to_owned(),
                        name: "list-records".to_owned(),
                        output: "{\"records\":[]}".to_owned(),
                        failed: false,
                        denied: false,
                    })],
                    replay_blocks: Vec::new(),
                },
            ],
            // A step that a stop cut short, whose result never went back to the model.
            results: vec![ToolResult {
                id: "call-2".to_owned(),
                name: "get-record".to_owned(),
                output: "{\"title\":\"Rust in production\"}".to_owned(),
                failed: false,
                denied: false,
            }],
            ..Steps::default()
        };
        assert!(steps.empty());
        assert!(!steps.empty());
        assert_eq!(steps.messages[0].tool_calls().count(), 1);
        let result = steps.messages[1].tool_results().next().unwrap();
        assert_eq!(result.output, EMPTIED);
        assert_eq!(steps.results[0].output, EMPTIED);
        assert!(!steps.results[0].failed);
    }
}
