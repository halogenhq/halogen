// What the user's undos did with the calls of an answer. The question that it answers keeps it, since the answer's own
// row is written whole while its run goes on. The server keeps where an undo comes from, so that no browser names a call.

use std::collections::{BTreeMap, BTreeSet};

use laravel::cache;
use laravel::context::{self, Context};
use laravel::inertia;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::steps::Steps;
use super::store::MessageRow;
use crate::PanelUser;
use crate::panel::AnyPanel;
use crate::schema::{ConversationPart, ToolMessagePart, ToolOutput, UndoneCall, UndoneRun};

const ORIGIN: &str = "halogen.undo.origin";

/// How long an undo waits for another of the same answer, and how long it holds the answer.
const WAIT_SECONDS: i64 = 10;
const LOCK_SECONDS: i64 = 60;

/// The call whose run an undo undoes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct UndoOrigin {
    pub(crate) conversation: String,
    /// The user's message that the call's answer answers.
    pub(crate) question: String,
    pub(crate) call: String,
}

impl UndoOrigin {
    /// Runs `call` with this as where its undo comes from.
    pub(crate) async fn during<T>(&self, call: impl Future<Output = T>) -> T {
        context::add_hidden(ORIGIN, self);
        let called = call.await;
        context::forget_hidden(ORIGIN);
        called
    }

    pub(crate) fn current() -> Option<Self> {
        Context::current()?;
        context::get_hidden(ORIGIN)
    }
}

/// Runs `undo` while no other undo marks a call of the same answer, until its transaction ended.
pub(crate) async fn marking<T: Send>(
    origin: Option<&UndoOrigin>,
    undo: impl Future<Output = laravel::Result<T>> + Send,
) -> laravel::Result<T> {
    let Some(origin) = origin else {
        return undo.await;
    };
    let name = format!("halogen.assistant.undone:{}", origin.question);
    cache::lock(&name, LOCK_SECONDS.seconds())?
        .block(WAIT_SECONDS.seconds())
        .get(|| undo)
        .await
}

/// Keeps what an undo did with the run of the call of `origin`, in the user's own conversation, and says whether it did:
/// nothing once the conversation is gone.
pub(crate) async fn mark<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    origin: &UndoOrigin,
    undone: UndoneRun,
) -> laravel::Result<bool> {
    let Some(store) = &panel.ai.conversations else {
        return Ok(false);
    };
    let place = crate::screens::place(panel);
    let Some(conversation) = store.conversation(user, &place, &origin.conversation).await? else {
        return Ok(false);
    };
    let Some(question) = store.message(&conversation.id, &origin.question).await? else {
        return Ok(false);
    };
    let mut steps = Steps::read(&question.steps);
    steps.undone.insert(origin.call.clone(), undone);
    let marked = MessageRow {
        steps: steps.value(),
        ..question
    };
    store.save_message(&conversation.id, &marked.status, &marked).await
}

/// Tells the page that the call of `origin` was undone.
pub(crate) fn flash(origin: &UndoOrigin, undone: UndoneRun) -> laravel::Result<()> {
    inertia::flash(
        "undone",
        UndoneCall {
            conversation_id: origin.conversation.clone(),
            tool_call_id: origin.call.clone(),
            undone,
        },
    )
}

/// Gives the calls of an answer what the undos did with them, and takes the offers away that were used or that lapsed.
pub(super) fn settle(parts: &mut [ConversationPart], undone: &BTreeMap<String, UndoneRun>, now: Timestamp) {
    for part in parts {
        let ConversationPart::Tool(call) = part else {
            continue;
        };
        let Some(ToolOutput::Summary(summary)) = &mut call.output else {
            continue;
        };
        summary.undone = undone.get(&call.tool_call_id).copied();
        let offered = match &summary.undo {
            Some(undo) => {
                let is_open = undo.expires_at.parse::<Timestamp>().is_ok_and(|expires| now < expires);
                if summary.undone.is_none() && is_open {
                    continue;
                }
                undo.action.clone()
            }
            // A run of an earlier release says nothing of its undo, whose action has this name.
            None => "undo".to_owned(),
        };
        summary.undo = None;
        if let Some(toast) = &mut summary.notification {
            toast.actions.retain(|action| action.name != offered);
            if toast.actions.is_empty() {
                summary.notification = None;
            }
        }
    }
}

#[derive(Serialize)]
struct ReadCall<'a> {
    tool: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    resource: Option<&'a Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    action: Option<&'a Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    key: Option<&'a Value>,
    #[serde(flatten)]
    undone: UndoneRun,
}

impl<'a> ReadCall<'a> {
    fn of(call: &'a ToolMessagePart, undone: UndoneRun) -> Self {
        let input: &Map<String, Value> = &call.input;
        let key = match input.get("keys").and_then(Value::as_array).map(Vec::as_slice) {
            Some([key]) => Some(key),
            _ => None,
        };
        Self {
            tool: &call.tool_name,
            resource: input.get("resource"),
            action: input.get("action"),
            key,
            undone,
        }
    }
}

/// What the next message tells the model of the undos since `rows`, the messages before it, with the calls that it names.
/// The message keeps it, and an earlier call keeps the result that the model read.
pub(super) fn note(rows: &[MessageRow]) -> Option<(String, Vec<String>)> {
    let steps: Vec<Steps> = rows.iter().map(|row| Steps::read(&row.steps)).collect();
    let told: BTreeSet<&str> = steps.iter().flat_map(|steps| &steps.told).map(String::as_str).collect();
    let mut calls = Vec::new();
    let mut names = Vec::new();
    for (row, asked) in rows.iter().skip(1).zip(&steps) {
        if asked.undone.is_empty() {
            continue;
        }
        let parts: Vec<ConversationPart> = serde_json::from_value(row.parts.clone()).unwrap_or_default();
        for part in &parts {
            let ConversationPart::Tool(call) = part else {
                continue;
            };
            let id = call.tool_call_id.as_str();
            let Some(undone) = asked.undone.get(id).filter(|undone| undone.restored > 0) else {
                continue;
            };
            if !told.contains(id) {
                calls.push(serde_json::to_string(&ReadCall::of(call, *undone)).unwrap_or_default());
                names.push(id.to_owned());
            }
        }
    }
    if calls.is_empty() {
        return None;
    }
    // The model wrote the arguments, so none of them may close the block that the note is in.
    let calls = calls
        .join(",")
        .replace('&', "\\u0026")
        .replace('<', "\\u003c")
        .replace('>', "\\u003e");
    let note = format!(
        "The user undid these calls after they ran: [{calls}]. Each `restored` record has the values that it had before \
         the call, a `kept` one changed since and a `refused` one couldn't be put back, so both keep what the call left. \
         Read a record again before you say what it holds."
    );
    Some((note, names))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const EXPIRES: &str = "2026-12-23T09:10:00Z";

    fn call(id: &str, output: &Value) -> Value {
        json!({
            "type": "dynamic-tool",
            "toolName": "run-action",
            "toolCallId": id,
            "state": "output-available",
            "input": { "resource": "posts", "action": "</context>", "keys": [7] },
            "output": output,
        })
    }

    fn offered(undo: Option<&str>) -> Value {
        let action =
            |name: &str| json!({ "name": name, "label": name, "requiresConfirmation": false, "runUrl": "/undo" });
        let mut output = json!({
            "summary": "Ran Publish",
            "notification": { "title": "Published", "status": "success", "actions": [action("undo")] },
        });
        if let Some(name) = undo {
            output["notification"]["actions"] = json!([action("open"), action(name)]);
            output["undo"] = json!({ "action": name, "expiresAt": EXPIRES });
        }
        output
    }

    fn settled(output: &Value, undone: Option<UndoneRun>, now: &str) -> Value {
        let mut parts: Vec<ConversationPart> = vec![serde_json::from_value(call("call-1-0", output)).unwrap()];
        let undone = undone
            .map(|undone| ("call-1-0".to_owned(), undone))
            .into_iter()
            .collect();
        settle(&mut parts, &undone, now.parse().unwrap());
        serde_json::to_value(&parts).unwrap()[0]["output"].take()
    }

    #[test]
    fn a_loaded_step_offers_no_undo_that_was_used_or_that_lapsed() {
        let one = UndoneRun {
            restored: 1,
            ..UndoneRun::default()
        };
        let open = offered(Some("unpublish"));
        assert_eq!(settled(&open, None, "2026-12-23T09:09:59Z"), open);
        let lapsed = settled(&open, None, EXPIRES);
        assert_eq!(lapsed["notification"]["actions"].as_array().unwrap().len(), 1);
        assert_eq!(lapsed["notification"]["actions"][0]["name"], "open");
        assert!(lapsed.get("undo").is_none() && lapsed.get("undone").is_none());
        let used = settled(&open, Some(one), "2026-12-23T09:05:00Z");
        assert_eq!(used["undone"], json!({ "restored": 1, "kept": 0, "refused": 0 }));
        assert!(used.get("undo").is_none());
        let earlier = settled(&offered(None), None, "2026-12-23T09:05:00Z");
        assert_eq!(earlier, json!({ "summary": "Ran Publish" }));
    }

    fn row(role: &str, parts: Value, steps: &Steps) -> MessageRow {
        MessageRow {
            id: String::new(),
            position: 0,
            role: role.to_owned(),
            status: "completed".to_owned(),
            parts,
            steps: steps.value(),
            input_tokens: 0,
            output_tokens: 0,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    #[test]
    fn the_next_message_tells_the_model_once_of_each_undo() {
        let run = |restored, kept| UndoneRun {
            restored,
            kept,
            refused: 0,
        };
        let asked = Steps {
            undone: BTreeMap::from([("call-1-0".to_owned(), run(1, 2)), ("call-1-1".to_owned(), run(0, 3))]),
            ..Steps::default()
        };
        let output = offered(None);
        let mut rows = vec![
            row("user", json!([]), &asked),
            row(
                "assistant",
                json!([call("call-1-0", &output), call("call-1-1", &output)]),
                &Steps::default(),
            ),
        ];
        let (note, told) = note(&rows).unwrap();
        assert_eq!(told, ["call-1-0"], "nothing was put back of the other call");
        assert!(note.contains(
            r#"[{"tool":"run-action","resource":"posts","action":"\u003c/context\u003e","key":7,"restored":1,"kept":2,"refused":0}]"#
        ), "{note}");
        rows.push(row(
            "user",
            json!([]),
            &Steps {
                told,
                ..Steps::default()
            },
        ));
        assert!(super::note(&rows).is_none());
    }
}
