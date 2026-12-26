use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{ActivityChange, Component, IconNodes, KeyBinding, Notification, ScreenView};

/// The panel's assistant, as every page of a user who may open it shares it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssistantPanel {
    /// Where the user's conversations answer, `{panel}/assistant/conversations`, which the URL of
    /// each, of its messages and of its run extend.
    pub conversations_url: String,
    /// Whether the user may share a screen with the team and pin it for them.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub can_share_screens: bool,
    /// The text under the heading of an empty conversation.
    pub description: Option<String>,
    /// The keyboard shortcuts that open the assistant, in one string, each apart by a space, as UI
    /// SDK takes them: `mod+j`.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        with = "crate::components::key_binding::spaced"
    )]
    pub key_bindings: Vec<KeyBinding>,
    /// The page that lists the saved screens, in a panel that keeps them.
    pub screens_url: Option<String>,
    /// The questions to start with, as the user would ask them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suggestions: Vec<String>,
}

/// A page of the user's conversations, the last one used first, `GET
/// {panel}/assistant/conversations`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConversationPage {
    /// The page's conversations.
    pub data: Vec<Conversation>,
    /// What the query's `cursor` takes for the page after this one. Absent on the last.
    pub next_cursor: Option<String>,
}

/// A conversation of the user, in one panel and tenant.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Conversation {
    /// Its ID, a ULID.
    pub id: String,
    /// The first message's words until the user renames it.
    pub title: String,
    /// When its last message was written, in RFC 3339.
    pub last_message_at: String,
    /// The run of its last answer, when it is `running` or `awaitingApproval`.
    pub status: Option<MessageStatus>,
}

/// The state of an answer's run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MessageStatus {
    /// The model works on it.
    #[default]
    Running,
    /// It waits for the user to answer its proposals.
    AwaitingApproval,
    /// It ended.
    Completed,
    /// The user stopped it. What it had written stays.
    Stopped,
    /// The provider or the application failed.
    Failed,
    /// Nothing wrote to it for 30 seconds, as when its server ended.
    Interrupted,
}

/// A conversation with its messages, `GET {panel}/assistant/conversations/{id}`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConversationMessages {
    /// The conversation.
    pub conversation: Conversation,
    /// Its messages, oldest first.
    pub messages: Vec<ConversationMessage>,
}

/// A message of a conversation, a `UIMessage` of the AI SDK.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConversationMessage {
    /// Its ID, a ULID.
    pub id: String,
    /// Who wrote it.
    pub role: MessageRole,
    /// What the panel says of the message beside its parts.
    pub metadata: ConversationMessageMetadata,
    /// What it holds, in order.
    pub parts: Vec<ConversationPart>,
}

/// What the panel says of a message beside its parts.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConversationMessageMetadata {
    /// The conversation that the message belongs to, which a first message has just opened.
    pub conversation_id: String,
    /// When it was written, in RFC 3339.
    pub created_at: String,
    /// What the user shared with the message, as its chips name it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shared: Vec<SharedContextLabel>,
    /// Where the run of an answer is. The user's own message has none.
    pub status: Option<MessageStatus>,
}

/// What a message shared, as the conversation shows it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedContextLabel {
    /// Its words, such as a record's title.
    pub label: String,
    /// Where it leads, while it has a page that the user may open.
    pub url: Option<String>,
}

/// A part of a message, told apart by its `type`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ConversationPart {
    /// A text of a message: the user's as they typed it, the assistant's as Markdown.
    #[serde(rename = "text")]
    Text(TextMessagePart),
    /// The start of a step of the run, one call of the model.
    #[serde(rename = "step-start")]
    StepStart,
    /// A call of a tool, as the AI SDK's `dynamic-tool` part. `output`, `errorText` and `approval`
    /// follow its `state`.
    #[serde(rename = "dynamic-tool")]
    Tool(Box<ToolMessagePart>),
}

/// A text of a message: the user's as they typed it, the assistant's as Markdown.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextMessagePart {
    /// The text.
    pub text: String,
    /// Whether more of it may come.
    pub state: Option<TextState>,
}

/// Whether more of a text may come.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextState {
    /// It goes on.
    #[default]
    Streaming,
    /// It is whole.
    Done,
}

/// A call of a tool, as the AI SDK's `dynamic-tool` part. `output`, `errorText` and `approval`
/// follow its `state`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolMessagePart {
    /// The tool's wire name, such as `list-records`.
    pub tool_name: String,
    /// The call's ID in the conversation.
    pub tool_call_id: String,
    /// Where the call is.
    pub state: ToolCallState,
    /// The arguments that the model sent.
    pub input: Map<String, Value>,
    /// The proposal that the call waits or waited for.
    pub approval: Option<ToolApproval>,
    /// Why the call did nothing.
    pub error_text: Option<String>,
    /// What the user reads of the call's result. What the model read is `GET
    /// {conversation}/calls/{call}`.
    pub output: Option<ToolOutput>,
    /// What the call does, in the user's words.
    pub title: Option<String>,
}

/// A proposal and the user's answer to it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolApproval {
    /// The ID that an approval names, a ULID.
    pub id: String,
    /// What the user answered. Absent while the call waits.
    pub approved: Option<bool>,
    /// What the user is asked to approve.
    pub descriptor: Option<Proposal>,
    /// What the user said as they declined.
    pub reason: Option<String>,
}

/// A write that the assistant asks to make, in the panel's own words. Its records and values are
/// frozen on the server.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Proposal {
    /// What it does, such as `Publish`.
    pub label: String,
    /// What it writes in one line, such as `Approve 10 comments`, `Save “Rust 1.92 in practice”` or
    /// `Create post`, which heads its card and stays in the conversation once the user answers.
    pub summary: String,
    /// The records that it writes, up to ten of them by title.
    pub records: Vec<ProposalRecord>,
    /// When it lapses, in RFC 3339.
    pub expires_at: String,
    /// The fields that a save changes, with the value that each has and the one that it takes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<ActivityChange>,
    /// How many records it writes, when there are more than `records` names.
    pub count: Option<u64>,
    /// Whether it destroys or unlinks what it writes, as a delete does.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub destructive: bool,
    /// The drawings of the icons that the fields of `changes` and `input` name.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
    /// The values that an action runs with, in its modal's order, under its fields' labels. Empty for
    /// another write, and for an action without a modal.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input: Vec<ProposalInput>,
    /// Whether the user can put back what it writes: by the Undo that its step offers, as an undoable
    /// action's, or from the trash that a delete moves the records to, when the policy lets them
    /// restore each. None for a create and a save.
    pub undoable: Option<bool>,
}

/// A value that an action runs with, as the model wrote it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposalInput {
    /// The field's name.
    pub field: String,
    /// The field's label.
    pub label: String,
    /// The value.
    pub value: Value,
    /// The modal's field, which formats the value as the modal would.
    pub component: Option<Component>,
}

/// A record that a proposal writes.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposalRecord {
    /// Its title.
    pub title: String,
    /// Its page, when it has one that the user may open.
    pub url: Option<String>,
    /// The first line of what the list's card shows under its title, such as a comment's first
    /// line, when the user sees that column.
    pub description: Option<String>,
}

/// What the user reads of a tool's result, by the tool: a screen for `show-screen`, suggestions for
/// `suggest-edits`, and a summary for any other.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolOutput {
    /// A line on what a call did or read, with links to its records.
    Summary(ToolSummary),
    /// The screen that the assistant composed.
    Screen(ScreenOutput),
    /// The values that the assistant suggests for the form that the user shared, which a form of
    /// the same record takes while it shows.
    Suggestions(EditSuggestions),
}

/// A line on what a call did or read, with links to its records.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolSummary {
    /// The line, such as `Read 12 posts`.
    pub summary: String,
    /// The toast of the action that ran, which offers its Undo.
    pub notification: Option<Box<Notification>>,
    /// The records that it read or wrote, up to ten.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub records: Vec<ProposalRecord>,
    /// Which of the toast's actions undoes the run, and until when. A stored message has neither once
    /// the run was undone or the time passed.
    pub undo: Option<ToolUndo>,
    /// What the user's undo of the run did, in a stored message. A stream leaves it out.
    pub undone: Option<UndoneRun>,
}

/// The undo that a run offers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolUndo {
    /// The name of the action among the toast's.
    pub action: String,
    /// When the undo ends, in RFC 3339. A client stops offering it then.
    pub expires_at: String,
}

/// What an undo did with the records of a run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UndoneRun {
    /// The records that it put back.
    pub restored: u64,
    /// The records that changed since the run, which keep their values.
    pub kept: u64,
    /// The records that are gone, or that the user may no longer change.
    pub refused: u64,
}

/// The screen that the assistant composed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenOutput {
    /// The screen. Each part's data loads from its own URL.
    pub screen: ScreenView,
}

/// The values that the assistant suggests for the form that the user shared, which a form of the
/// same record takes while it shows.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditSuggestions {
    /// The form's resource's slug.
    pub resource: String,
    /// A value for each field.
    pub suggestions: Vec<EditSuggestion>,
    /// The record's route key. Absent for a form that creates one.
    pub key: Option<Value>,
}

/// A value suggested for a field, checked as the form's input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditSuggestion {
    /// The field's name, or the path of an item's field, as `chapters.2.title`.
    pub field: String,
    /// The field's label.
    pub label: String,
    /// The value.
    pub value: Value,
}

/// The state of a call of a tool.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToolCallState {
    /// It runs.
    #[default]
    InputAvailable,
    /// It waits for the user.
    ApprovalRequested,
    /// The user answered, and it didn't run yet.
    ApprovalResponded,
    /// It ran.
    OutputAvailable,
    /// It failed or was refused.
    OutputError,
    /// The user declined it.
    OutputDenied,
}

/// The writer of a message.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MessageRole {
    /// The user.
    #[default]
    User,
    /// The assistant.
    Assistant,
}

/// What the provider received of a call, `GET {conversation}/calls/{call}`, which answers while the
/// panel keeps it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolCallRecord {
    /// The tool's wire name.
    pub tool_name: String,
    /// The arguments that the model sent.
    pub input: Map<String, Value>,
    /// What the model read.
    pub result: Value,
}

/// The JSON body of a message, `POST {panel}/assistant/conversations`, which opens a conversation,
/// or `POST {conversation}/messages`. It answers with the stream.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConversationMessageWrite {
    /// The message.
    pub text: String,
    /// What the user shares with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub context: Vec<SharedContext>,
}

/// What a message shares, by reference. The server reads each again as the user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SharedContext {
    /// A record's page.
    #[serde(rename = "record")]
    Record(SharedRecord),
    /// A list as it is filtered, searched and sorted.
    #[serde(rename = "list")]
    List(SharedList),
    /// The records selected in a list.
    #[serde(rename = "selection")]
    Selection(SharedSelection),
    /// The form that the user is editing. Its values travel, since only the browser has them.
    #[serde(rename = "form")]
    Form(SharedForm),
    /// A saved screen.
    #[serde(rename = "screen")]
    Screen(SharedScreen),
}

/// A record's page.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedRecord {
    /// The resource's slug.
    pub resource: String,
    /// The record's route key.
    pub key: Value,
    /// The key of the parent's record, for a nested resource.
    pub parent: Option<Value>,
}

/// A list as it is filtered, searched and sorted.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedList {
    /// The resource's slug.
    pub resource: String,
    /// The list's query string, without its `?`.
    pub query: String,
    /// The key of the parent's record, for a nested resource.
    pub parent: Option<Value>,
}

/// The records selected in a list.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedSelection {
    /// The resource's slug.
    pub resource: String,
    /// The selection, as a bulk action sends it.
    pub selection: crate::props::BulkSelection,
    /// The key of the parent's record, for a nested resource.
    pub parent: Option<Value>,
    /// The list's query string, without its `?`, which a selection of every record matches.
    pub query: Option<String>,
}

/// The form that the user is editing. Its values travel, since only the browser has them.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedForm {
    /// The resource's slug.
    pub resource: String,
    /// The fields' values by name, but secrets and files.
    pub values: Map<String, Value>,
    /// The record's route key. Absent for a form that creates one.
    pub key: Option<Value>,
    /// The key of the parent's record, for a nested resource.
    pub parent: Option<Value>,
}

/// A saved screen.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedScreen {
    /// The screen's ID.
    pub id: String,
}

/// The JSON body that renames a conversation, `PATCH {conversation}`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConversationWrite {
    /// Its title.
    pub title: String,
}

/// The JSON body that answers the proposals of a message, `POST {conversation}/approvals`. It names
/// each one that waits, and answers with the stream.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalsWrite {
    /// An answer to each proposal.
    pub answers: Vec<ApprovalAnswer>,
}

/// The user's answer to a proposal.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalAnswer {
    /// The proposal's ID.
    pub id: String,
    /// Whether it may run.
    pub approved: bool,
    /// What the model should know of a refusal.
    pub reason: Option<String>,
}

/// An event of a run's stream, the JSON of a server-sent `data:` line, in the AI SDK's UI message
/// stream protocol, version 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum MessageChunk {
    /// The start of a message, which a reader that follows a run gets first too.
    #[serde(rename = "start")]
    Start(StartChunk),
    /// The start of a step, one call of the model.
    #[serde(rename = "start-step")]
    StartStep,
    /// The start of a text.
    #[serde(rename = "text-start")]
    TextStart(TextStartChunk),
    /// What comes next in a text.
    #[serde(rename = "text-delta")]
    TextDelta(TextDeltaChunk),
    /// The end of a text.
    #[serde(rename = "text-end")]
    TextEnd(TextEndChunk),
    /// A call of a tool, as the model makes it.
    #[serde(rename = "tool-input-available")]
    ToolInputAvailable(ToolInputAvailableChunk),
    /// A call that waits for the user.
    #[serde(rename = "tool-approval-request")]
    ToolApprovalRequest(ToolApprovalRequestChunk),
    /// The user's answer to a call that waited, which a replay of the message holds too.
    #[serde(rename = "tool-approval-response")]
    ToolApprovalResponse(ToolApprovalResponseChunk),
    /// The end of a call.
    #[serde(rename = "tool-output-available")]
    ToolOutputAvailable(ToolOutputAvailableChunk),
    /// A call that failed or was refused.
    #[serde(rename = "tool-output-error")]
    ToolOutputError(ToolOutputErrorChunk),
    /// A call that the user declined.
    #[serde(rename = "tool-output-denied")]
    ToolOutputDenied(ToolOutputDeniedChunk),
    /// A change of what the panel says of the answer, such as its status.
    #[serde(rename = "message-metadata")]
    MessageMetadata(MessageMetadataChunk),
    /// The end of a step.
    #[serde(rename = "finish-step")]
    FinishStep,
    /// The provider asked the run to wait before it asks again, which no message keeps.
    #[serde(rename = "data-wait")]
    Wait(WaitChunk),
    /// A failure of the run. `finish` follows.
    #[serde(rename = "error")]
    Error(ErrorChunk),
    /// The user's stop of the run.
    #[serde(rename = "abort")]
    Abort(AbortChunk),
    /// The end of the message. `data: [DONE]` follows.
    #[serde(rename = "finish")]
    Finish(FinishChunk),
}

/// The start of a message, which a reader that follows a run gets first too.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StartChunk {
    /// The answer's ID.
    pub message_id: String,
    /// What the panel says of the answer.
    pub message_metadata: ConversationMessageMetadata,
}

/// The start of a text.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextStartChunk {
    /// The text's ID in the message.
    pub id: String,
}

/// What comes next in a text.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextDeltaChunk {
    /// The text's ID.
    pub id: String,
    /// What comes next.
    pub delta: String,
}

/// The end of a text.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextEndChunk {
    /// The text's ID.
    pub id: String,
}

/// A call of a tool, as the model makes it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolInputAvailableChunk {
    /// The call's ID.
    pub tool_call_id: String,
    /// The tool's wire name.
    pub tool_name: String,
    /// The arguments that the model sent.
    pub input: Map<String, Value>,
    /// The browser has no type for the tool.
    pub dynamic: bool,
    /// What the call does, in the user's words.
    pub title: Option<String>,
}

/// A call that waits for the user.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolApprovalRequestChunk {
    /// The call's ID.
    pub tool_call_id: String,
    /// The proposal's ID.
    pub approval_id: String,
    /// What the user is asked to approve.
    pub approval_descriptor: Proposal,
}

/// The user's answer to a call that waited, which a replay of the message holds too.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolApprovalResponseChunk {
    /// The proposal's ID.
    pub approval_id: String,
    /// Whether it may run.
    pub approved: bool,
    /// What the user said as they declined.
    pub reason: Option<String>,
}

/// The end of a call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolOutputAvailableChunk {
    /// The call's ID.
    pub tool_call_id: String,
    /// What the user reads of its result.
    pub output: ToolOutput,
}

/// A call that failed or was refused.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolOutputErrorChunk {
    /// The call's ID.
    pub tool_call_id: String,
    /// Why it did nothing.
    pub error_text: String,
}

/// A call that the user declined.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolOutputDeniedChunk {
    /// The call's ID.
    pub tool_call_id: String,
}

/// A change of what the panel says of the answer, such as its status.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MessageMetadataChunk {
    /// All of it.
    pub message_metadata: ConversationMessageMetadata,
}

/// The provider asked the run to wait before it asks again, as on a rate limit or an overload, in the protocol's
/// transient data part, which no message keeps.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaitChunk {
    /// How long the run waits.
    pub data: Wait,
    /// That no message keeps it, which the protocol's readers honour.
    pub transient: bool,
}

/// How long the run waits before it asks the provider again.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wait {
    /// In seconds.
    pub seconds: u64,
}

/// A failure of the run. `finish` follows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ErrorChunk {
    /// What the user reads.
    pub error_text: String,
}

/// The user's stop of the run.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbortChunk {
    /// Why it stopped.
    pub reason: Option<String>,
}

/// The end of the message. `data: [DONE]` follows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FinishChunk {
    /// What the panel says of the answer.
    pub message_metadata: ConversationMessageMetadata,
}
