use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a record's View and edit pages, and a page with a discussion, tell its Discussion button: where
/// the discussion answers, and the newest message, which a new message changes. In a panel that
/// broadcasts, the prop is live on the context's channel, which carries the IDs of the messages alone.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Discussion {
    /// The discussion's URL: `{panel}/{resource}/{key}/discussion`, or `{panel}/{page}/discussion`.
    pub url: String,
    /// The ID of the newest message that the user may read, a ULID, which orders the messages: none
    /// before the first message.
    pub latest: Option<String>,
    /// Whether the user may post and reply: the policy's `discuss`, which defaults to `view`.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub can_post: bool,
    /// How often the open sheet asks for new messages, in seconds, in a panel that doesn't broadcast:
    /// none when the prop is live.
    pub polling_interval: Option<u32>,
}

/// A user as a discussion shows them, its messages' authors and the people that the mention picker
/// offers: what the panel shows of them, never their email address.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiscussionUser {
    /// The ID that the session stores.
    pub id: Value,
    /// The user's name.
    pub name: String,
    /// The URL of the user's avatar, when they have one.
    pub avatar_url: Option<String>,
}

/// The JSON body of a message, `POST {record}/discussion`, or of its edit,
/// `PATCH {record}/discussion/{message}`, which keeps the message's place in its thread and sends
/// no `parent_id`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiscussionMessageWrite {
    /// The message, as Markdown.
    pub body: String,
    /// The ID of the message that it replies to, or none for a message of its own.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub parent_id: Option<Option<String>>,
    /// The keys of the users whom the message mentions.
    pub mentions: Vec<Value>,
    /// Whether the message asks the assistant, which answers in its thread. A new message alone asks.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub asks_assistant: bool,
}

/// A message of a discussion, as a reader sees it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiscussionMessage {
    /// The message's ID, a ULID.
    pub id: String,
    /// The message that this one replies to, which is never a reply itself.
    pub parent_id: Option<String>,
    /// Who wrote it, or who asked for an answer of the assistant's: none once their account is gone.
    pub author: Option<DiscussionUser>,
    /// On an answer of the assistant's alone.
    pub answer: Option<DiscussionAnswer>,
    /// Whether the reader wrote it, or asked for the answer.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub is_own: bool,
    /// The Markdown as written, which only a reader who may edit the message receives, for its editor.
    /// Every reader receives that of an answer.
    pub body: Option<String>,
    /// The Markdown rendered on the server and sanitized with the rich editor's allow-list, without raw
    /// HTML: empty once the message is deleted, and for an answer.
    pub body_html: String,
    /// When it was posted, in RFC 3339.
    pub created_at: String,
    /// When its author last edited it, in RFC 3339.
    pub edited_at: Option<String>,
    /// Whether it was deleted, which leaves its place among its replies.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub deleted: bool,
    /// Whether the reader may edit it: its author. Nobody edits an answer.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub can_edit: bool,
    /// Whether the reader may delete it: its author, or a moderator. For a running answer, that stops it.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub can_delete: bool,
}

/// What makes a message an answer of the assistant's, whose author is the user who asked. The page renders
/// its Markdown from the message's body by the assistant's rules, where an image is text and only an
/// address of the panel is a link.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiscussionAnswer {
    /// Where the answer is.
    pub status: DiscussionAnswerStatus,
    /// What it was made of, once it completed.
    pub read: Option<DiscussionAnswerRead>,
}

/// Where an answer in a discussion is: every reader sees that one is running, and only the user who asked
/// sees that theirs failed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DiscussionAnswerStatus {
    /// The assistant is writing it.
    #[default]
    Running,
    /// It came.
    Completed,
    /// It never came.
    Failed,
}

/// What the model read for an answer in a discussion, as it was then: a field that is renamed or named
/// later changes no earlier answer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiscussionAnswerRead {
    /// The labels of the record's fields, in the language of the user who asked.
    pub fields: Vec<String>,
    /// How many messages of the discussion, the question included.
    pub messages: u64,
}

/// The assistant in a discussion, for a reader who may ask it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiscussionAssistant {
    /// Whether it answers in the discussion at the moment. It takes the next question once it is done.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub is_answering: bool,
    /// The labels of the record's fields that it reads beside the messages, which every reader of the
    /// discussion sees.
    pub reads: Vec<String>,
}

/// A page of a discussion, which `GET {context}/discussion` answers: its messages, oldest first, up to
/// the newest, or up to the message before which the request asked.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiscussionThread {
    /// The page's messages, oldest first.
    pub messages: Vec<DiscussionMessage>,
    /// The cursor of the page of older messages, the ID of the oldest of this one: none when there are
    /// no older messages.
    pub before: Option<String>,
    /// How many messages of the others, the assistant's answers among them, came after the one that the
    /// request said the reader saw last.
    pub unread: u64,
    /// Whether the reader may post and reply.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub can_post: bool,
    /// What the assistant would read: none for a reader who may not ask it, and where the resource names no
    /// fields for it.
    pub assistant: Option<DiscussionAssistant>,
}

/// What a post or an edit answers: the message as its author sees it, and the users whom it
/// mentioned and who weren't notified, since they may not read the discussion, or don't exist, by the
/// IDs that the request sent.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiscussionPosted {
    /// The message.
    pub message: DiscussionMessage,
    /// The mentioned users who weren't notified.
    pub unnotified: Vec<Value>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn a_message_round_trips_without_what_it_lacks() {
        let message = round_trip(DiscussionMessage {
            id: "01K7XRWX0E4CMFRGZ8F5T0XFJN".into(),
            author: Some(DiscussionUser {
                id: json!(7),
                name: "Minh Nguyen".into(),
                avatar_url: None,
            }),
            body_html: "<p>Cut the intro?</p>".into(),
            created_at: "2026-12-08T10:00:00Z".into(),
            ..DiscussionMessage::default()
        });
        assert_eq!(
            message,
            json!({
                "id": "01K7XRWX0E4CMFRGZ8F5T0XFJN",
                "author": { "id": 7, "name": "Minh Nguyen" },
                "bodyHtml": "<p>Cut the intro?</p>",
                "createdAt": "2026-12-08T10:00:00Z",
            })
        );
    }

    #[test]
    fn an_answer_round_trips_with_what_it_read() {
        let answer = round_trip(DiscussionMessage {
            id: "01K7XRWX0E4CMFRGZ8F5T0XFJP".into(),
            answer: Some(DiscussionAnswer {
                status: DiscussionAnswerStatus::Completed,
                read: Some(DiscussionAnswerRead {
                    fields: vec!["Title".into()],
                    messages: 3,
                }),
            }),
            body: Some("**Minh** did.".into()),
            created_at: "2026-12-08T10:00:00Z".into(),
            ..DiscussionMessage::default()
        });
        assert_eq!(
            answer,
            json!({
                "id": "01K7XRWX0E4CMFRGZ8F5T0XFJP",
                "answer": { "status": "completed", "read": { "fields": ["Title"], "messages": 3 } },
                "body": "**Minh** did.",
                "bodyHtml": "",
                "createdAt": "2026-12-08T10:00:00Z",
            })
        );
    }

    #[test]
    fn a_discussion_without_messages_names_its_url_alone() {
        let discussion = round_trip(Discussion {
            url: "/admin/posts/1/discussion".into(),
            ..Discussion::default()
        });
        assert_eq!(discussion, json!({ "url": "/admin/posts/1/discussion" }));
    }
}
