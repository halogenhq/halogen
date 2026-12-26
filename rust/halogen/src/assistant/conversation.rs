// What the assistant's routes do for one user in one place, the panel's domain and path with the tenant's key: their
// conversations, a message and the run that answers it, the answers to its proposals, a stop. Every read filters by
// the user and the place, so another user's conversation is a `404`, as is the assistant while an admin acts as
// someone else, for a user that it isn't open to, and without a provider.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::rate_limit;
use laravel::validation::InvalidInput;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use tokio::sync::mpsc;

use super::calls::{Calls, SHARED_CONTEXT};
use super::provider::{ContentPart, Message, Role};
use super::run::Run;
use super::steps::{self, Steps};
use super::store::{ConversationCursor, ConversationRow, Conversations, MessageRow, NewConversation, NewMessage};
use super::transcript::Transcript;
use super::{Assistant, stream, undone};
use crate::PanelUser;
use crate::ai::Operation;
use crate::panel::AnyPanel;
use crate::records::Interface;
use crate::schema::{
    ApprovalsWrite, Conversation, ConversationMessage, ConversationMessageMetadata, ConversationMessageWrite,
    ConversationMessages, ConversationPage, ConversationPart, MessageRole, MessageStatus, SharedContext,
    SharedContextLabel, TextMessagePart, TextState, ToolCallRecord,
};

/// A message's longest text, in characters.
pub(crate) const MESSAGE_LENGTH: usize = 10_000;
/// The longest title that a first message gives, in characters.
const TITLE_LENGTH: usize = 80;
/// The longest title that a user gives.
const RENAMED_LENGTH: usize = 255;
/// What a message shares at most.
const SHARED: usize = 10;
/// The conversations of a page.
const PAGE: u64 = 20;
/// The messages before the answer that a step sends.
const WINDOW: u64 = 40;
/// The messages that a conversation shows.
const SHOWN: u64 = 1_000;
/// How long a running answer's row may stay unwritten before it reads as interrupted.
const SILENCE: Duration = Duration::from_secs(30);

/// The state of an answer's run, as its row keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MessageState {
    Running,
    AwaitingApproval,
    Completed,
    Stopped,
    Failed,
    Interrupted,
}

impl MessageState {
    pub(crate) fn stored(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::AwaitingApproval => "awaiting_approval",
            Self::Completed => "completed",
            Self::Stopped => "stopped",
            Self::Failed => "failed",
            Self::Interrupted => "interrupted",
        }
    }

    /// The row's state: a `running` row that nothing wrote for 30 seconds is interrupted, as when its
    /// server ended.
    pub(crate) fn of(row: &MessageRow) -> Self {
        Self::at(row, laravel::now().timestamp())
    }

    fn at(row: &MessageRow, now: laravel::time::Timestamp) -> Self {
        let stored = [
            Self::Running,
            Self::AwaitingApproval,
            Self::Completed,
            Self::Stopped,
            Self::Failed,
            Self::Interrupted,
        ]
        .into_iter()
        .find(|state| state.stored() == row.status)
        .unwrap_or(Self::Completed);
        if stored == Self::Running && is_silent(&row.updated_at, now) {
            return Self::Interrupted;
        }
        stored
    }

    fn status(self) -> MessageStatus {
        match self {
            Self::Running => MessageStatus::Running,
            Self::AwaitingApproval => MessageStatus::AwaitingApproval,
            Self::Completed => MessageStatus::Completed,
            Self::Stopped => MessageStatus::Stopped,
            Self::Failed => MessageStatus::Failed,
            Self::Interrupted => MessageStatus::Interrupted,
        }
    }
}

/// Whether `now`, an answer's row as a transaction reads it, is the row that a request read before: in the same state,
/// with the same steps. An answer that went on to other proposals since waits again, but not for the same ones.
pub(crate) fn is_unchanged(read: &MessageRow, now: &MessageRow) -> bool {
    is_unchanged_at(read, now, laravel::now().timestamp())
}

fn is_unchanged_at(read: &MessageRow, now: &MessageRow, at: laravel::time::Timestamp) -> bool {
    MessageState::at(read, at) == MessageState::at(now, at) && read.steps == now.steps
}

fn is_silent(updated_at: &str, now: laravel::time::Timestamp) -> bool {
    let Ok(updated_at) = updated_at.parse::<laravel::time::Timestamp>() else {
        return false;
    };
    let silence = laravel::time::SignedDuration::try_from(SILENCE).unwrap_or_default();
    now.duration_since(updated_at) > silence
}

/// What the panel says of a message beside its parts.
pub(crate) fn metadata(
    conversation: &str,
    created_at: &str,
    shared: Vec<SharedContextLabel>,
    state: MessageState,
) -> ConversationMessageMetadata {
    ConversationMessageMetadata {
        conversation_id: conversation.to_owned(),
        created_at: rfc3339(created_at),
        shared,
        status: Some(state.status()),
    }
}

// A stored time as RFC 3339 in UTC, whatever the database's own form.
fn rfc3339(time: &str) -> String {
    time.parse::<laravel::time::Timestamp>()
        .map_or_else(|_| time.to_owned(), |time| time.to_string())
}

/// The first message's words, as a title: on one line, cut at the last space within 80 characters,
/// or at 80 when its first word is longer.
pub(crate) fn title_of(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= TITLE_LENGTH {
        return line;
    }
    let head: String = line.chars().take(TITLE_LENGTH + 1).collect();
    match head.rfind(' ') {
        Some(end) => head[..end].to_owned(),
        None => line.chars().take(TITLE_LENGTH).collect(),
    }
}

/// The assistant of one user in one place of the panel.
pub(crate) struct Assisted<U> {
    panel: Arc<AnyPanel<U>>,
    user: U,
    store: Conversations<U>,
    place: String,
}

impl<U: PanelUser> Assisted<U> {
    /// The assistant of `user`, when it is theirs here.
    pub(crate) async fn of(panel: Arc<AnyPanel<U>>, user: U, is_impersonating: bool) -> laravel::Result<Self> {
        let (Some(assistant), Some(store)) = (&panel.ai.assistant, &panel.ai.conversations) else {
            return Err(laravel::abort(404));
        };
        let outside_tenant = panel.tenancy.is_enabled() && crate::tenancy::current_key().is_none();
        if is_impersonating || outside_tenant || !assistant.has_provider().await || !assistant.admits(&user).await? {
            return Err(laravel::abort(404));
        }
        let store = Arc::clone(store);
        let place = crate::screens::place(&panel);
        Ok(Self {
            panel,
            user,
            store,
            place,
        })
    }

    fn assistant(&self) -> &Assistant<U> {
        self.panel
            .ai
            .assistant
            .as_ref()
            .expect("an assisted user's panel has an assistant")
    }

    async fn conversation(&self, id: &str) -> laravel::Result<ConversationRow> {
        self.store
            .conversation(&self.user, &self.place, id)
            .await?
            .ok_or_else(|| laravel::abort(404))
    }

    /// A page of the user's conversations, the last one used first.
    pub(crate) async fn page(&self, cursor: Option<&str>) -> laravel::Result<ConversationPage> {
        let after = match cursor {
            Some(id) => {
                let last = self.conversation(id).await?;
                Some(ConversationCursor {
                    last_message_at: last.last_message_at,
                    id: last.id,
                })
            }
            None => None,
        };
        let rows = self
            .store
            .conversations(&self.user, &self.place, after.as_ref(), PAGE + 1)
            .await?;
        let has_more = rows.len() as u64 > PAGE;
        let mut data = Vec::new();
        for row in rows.into_iter().take(PAGE as usize) {
            data.push(self.summary(row).await?);
        }
        let next_cursor = has_more.then(|| data.last().map(|last| last.id.clone())).flatten();
        Ok(ConversationPage { data, next_cursor })
    }

    async fn summary(&self, row: ConversationRow) -> laravel::Result<Conversation> {
        let status = match &row.running_message_id {
            Some(message) => self
                .store
                .message(&row.id, message)
                .await?
                .map(|message| MessageState::of(&message))
                .filter(|state| matches!(state, MessageState::Running | MessageState::AwaitingApproval))
                .map(MessageState::status),
            None => None,
        };
        Ok(Conversation {
            id: row.id,
            title: row.title,
            last_message_at: rfc3339(&row.last_message_at),
            status,
        })
    }

    /// A conversation with its messages, oldest first.
    pub(crate) async fn show(&self, id: &str) -> laravel::Result<ConversationMessages> {
        let row = self.conversation(id).await?;
        let rows = self.store.messages(&row.id, SHOWN).await?;
        let now = laravel::now().timestamp();
        let mut undone = BTreeMap::new();
        let mut messages = Vec::new();
        for message in &rows {
            let steps = Steps::read(&message.steps);
            let mut drawn = shown(&row.id, message, steps.labels);
            if message.role == "user" {
                undone = steps.undone;
            } else {
                undone::settle(&mut drawn.parts, &undone, now);
            }
            messages.push(drawn);
        }
        Ok(ConversationMessages {
            conversation: self.summary(row).await?,
            messages,
        })
    }

    /// Renames one of the user's conversations.
    pub(crate) async fn rename(&self, id: &str, body: Map<String, Value>) -> laravel::Result<Conversation> {
        self.conversation(id).await?;
        let write: crate::schema::ConversationWrite = read(blank("title", body))?;
        let title = write.title.trim();
        if title.is_empty() || title.chars().count() > RENAMED_LENGTH {
            let message = self.panel.trans("assistant.errors.title", &[("max", &RENAMED_LENGTH)]);
            return Err(InvalidInput::new().with("title", message).into());
        }
        if !self.store.rename(&self.user, &self.place, id, title).await? {
            return Err(laravel::abort(404));
        }
        self.summary(self.conversation(id).await?).await
    }

    /// Deletes one of the user's conversations, with its messages.
    pub(crate) async fn delete(&self, id: &str) -> laravel::Result<()> {
        if !self.store.delete(&self.user, &self.place, id).await? {
            return Err(laravel::abort(404));
        }
        Ok(())
    }

    /// What the provider received of a call, while the conversation keeps it. An earlier answer's call keeps its
    /// input, and its result reads as emptied.
    pub(crate) async fn call(&self, id: &str, call: &str) -> laravel::Result<ToolCallRecord> {
        let row = self.conversation(id).await?;
        for message in self.store.messages(&row.id, SHOWN).await? {
            let steps = Steps::read(&message.steps);
            let made = steps
                .messages
                .iter()
                .flat_map(Message::tool_calls)
                .find(|made| made.id == call);
            let result = steps
                .messages
                .iter()
                .flat_map(Message::tool_results)
                .chain(steps.results.iter())
                .find(|result| result.id == call);
            if let (Some(made), Some(result)) = (made, result) {
                return Ok(ToolCallRecord {
                    tool_name: made.name.clone(),
                    input: made.arguments.as_object().cloned().unwrap_or_default(),
                    result: serde_json::from_str(&result.output).unwrap_or_else(|_| json!(result.output)),
                });
            }
        }
        Err(laravel::abort(404))
    }

    /// The screen that the call `call` of `show-screen` showed the user, as the model wrote it. An earlier answer's
    /// results are emptied, but its calls stay, so the screen of any answer stays: a call that was refused or declined
    /// shows none.
    pub(crate) async fn shown_screen(&self, id: &str, call: &str) -> laravel::Result<Map<String, Value>> {
        let row = self.conversation(id).await?;
        for message in self.store.messages(&row.id, SHOWN).await? {
            let steps = Steps::read(&message.steps);
            let made = steps
                .messages
                .iter()
                .flat_map(Message::tool_calls)
                .find(|made| made.id == call && made.name == crate::screens::show::NAME);
            let shown = steps
                .messages
                .iter()
                .flat_map(Message::tool_results)
                .chain(steps.results.iter())
                .any(|result| result.id == call && !result.failed && !result.denied);
            if let (Some(made), true) = (made, shown) {
                return Ok(made.arguments.as_object().cloned().unwrap_or_default());
            }
        }
        Err(laravel::abort(404))
    }

    /// A message: a first one opens a conversation. It answers with the stream of its run.
    pub(crate) async fn send(&self, id: Option<&str>, body: Map<String, Value>) -> laravel::Result<Response> {
        let row = match id {
            Some(id) => Some(self.conversation(id).await?),
            None => None,
        };
        let write: ConversationMessageWrite = read(blank("text", body))?;
        let text = write.text.trim().to_owned();
        self.check(&text, &write.context)?;
        let context = self.opened(write.context);
        let assistant = self.assistant();
        let Some(provider) = assistant.provider_for(&self.user).await? else {
            return Err(laravel::abort(404));
        };
        let key = format!(
            "halogen.assistant|{}|messages|{}",
            self.panel.channel_path(),
            serde_json::to_string(&self.user.auth_id())?
        );
        rate_limit::attempt(&key, assistant.rate_limit).await??;
        if let Some(over) = self.over_budget().await? {
            return Ok(over);
        }
        let labels = self.labels(&context).await?;
        let undone = match &row {
            Some(row) => undone::note(&self.store.messages(&row.id, WINDOW).await?),
            None => None,
        };
        let (note, told) = undone.unzip();
        let asked = NewMessage {
            id: laravel::str::ulid().to_string(),
            position: 0,
            role: "user",
            status: MessageState::Completed.stored(),
            parts: json!([ConversationPart::Text(TextMessagePart {
                text: text.clone(),
                state: Some(TextState::Done),
            })]),
            steps: Steps {
                messages: vec![Message::user(self.prompt(&text, &context, note.as_deref()))],
                shared: context.clone(),
                labels,
                told: told.unwrap_or_default(),
                ..Steps::default()
            }
            .value(),
        };
        let answer = NewMessage {
            id: laravel::str::ulid().to_string(),
            position: 1,
            role: "assistant",
            status: MessageState::Running.stored(),
            parts: json!([]),
            steps: json!({}),
        };
        let answer_id = answer.id.clone();
        let conversation = match row {
            None => {
                let conversation = NewConversation {
                    id: laravel::str::ulid().to_string(),
                    title: title_of(&text),
                    running_message_id: answer.id.clone(),
                };
                let id = conversation.id.clone();
                self.store
                    .open(&self.user, &self.place, conversation, vec![asked, answer])
                    .await?;
                id
            }
            Some(row) => {
                self.admit(&row, asked, answer).await?;
                row.id
            }
        };
        let rows = self.store.messages(&conversation, WINDOW + 1).await?;
        let Some((answer, before)) = rows.split_last().filter(|(last, _)| last.id == answer_id) else {
            return Err(laravel::abort(409));
        };
        self.answer(conversation, answer.clone(), before, provider, context, None)
    }

    // A message of a conversation that has some: one run at a time, and a message sent instead of answering a proposal
    // declines it.
    async fn admit(&self, row: &ConversationRow, mut asked: NewMessage, mut answer: NewMessage) -> laravel::Result<()> {
        let rows = self.store.messages(&row.id, WINDOW).await?;
        let last = rows.last().map_or(-1, |message| message.position);
        asked.position = last + 1;
        answer.position = last + 2;
        let running = match &row.running_message_id {
            Some(id) => self.store.message(&row.id, id).await?,
            None => None,
        };
        let settled = match running.as_ref().map(|running| (MessageState::of(running), running)) {
            Some((MessageState::Running, _)) => return Err(laravel::abort(409)),
            Some((MessageState::AwaitingApproval, waiting)) => Some(declined(waiting.clone())?),
            Some((MessageState::Interrupted, interrupted)) => Some(MessageRow {
                status: MessageState::Interrupted.stored().to_owned(),
                ..interrupted.clone()
            }),
            _ => None,
        };
        if !self
            .store
            .admit(
                &row.id,
                row.running_message_id.as_deref(),
                running.as_ref(),
                settled,
                vec![asked, answer],
            )
            .await?
        {
            return Err(laravel::abort(409));
        }
        // The answers before the last read their records again: what they read goes from the rows.
        let answers: Vec<&MessageRow> = rows.iter().filter(|message| message.role == "assistant").collect();
        for message in answers.iter().rev().skip(1) {
            let mut steps = Steps::read(&message.steps);
            if steps.empty() {
                let emptied = MessageRow {
                    steps: steps.value(),
                    ..(*message).clone()
                };
                self.store.save_message(&row.id, &message.status, &emptied).await?;
            }
        }
        Ok(())
    }

    /// The user's answers to the proposals of the answer that waits. It goes on, as the stream.
    pub(crate) async fn approve(&self, id: &str, body: Map<String, Value>) -> laravel::Result<Response> {
        let row = self.conversation(id).await?;
        let write: ApprovalsWrite = read(body)?;
        let unanswered = || -> laravel::Error {
            let message = self.panel.trans("assistant.errors.answers", &[]);
            InvalidInput::new().with("answers", message).into()
        };
        if write.answers.is_empty() {
            return Err(unanswered());
        }
        let Some(provider) = self.assistant().provider_for(&self.user).await? else {
            return Err(laravel::abort(404));
        };
        // The answer that waits, which nothing else may have taken since.
        let waiting = match &row.running_message_id {
            Some(message) => self.store.message(&row.id, message).await?,
            None => None,
        };
        let Some(waiting) = waiting.filter(|message| MessageState::of(message) == MessageState::AwaitingApproval)
        else {
            return Err(laravel::abort(409));
        };
        let steps = Steps::read(&waiting.steps);
        if !write
            .answers
            .iter()
            .all(|answer| steps.waiting().any(|frozen| frozen.id == answer.id))
        {
            return Err(laravel::abort(404));
        }
        let mut answered: Vec<&str> = write.answers.iter().map(|answer| answer.id.as_str()).collect();
        answered.sort_unstable();
        answered.dedup();
        if answered.len() != write.answers.len() || answered.len() != steps.waiting().count() {
            return Err(unanswered());
        }
        let waiting = &waiting;
        let rows = self.store.messages(&row.id, WINDOW + 1).await?;
        if !self.store.resume(&row.id, waiting).await? {
            return Err(laravel::abort(409));
        }
        let Some(position) = rows.iter().position(|message| message.id == waiting.id) else {
            return Err(laravel::abort(409));
        };
        let resumed = MessageRow {
            status: MessageState::Running.stored().to_owned(),
            ..waiting.clone()
        };
        let shared = rows[..position]
            .iter()
            .rev()
            .find(|message| message.role == "user")
            .map(|asked| self.opened(Steps::read(&asked.steps).shared))
            .unwrap_or_default();
        self.answer(
            row.id,
            resumed,
            &rows[..position],
            provider,
            shared,
            Some(write.answers),
        )
    }

    // Starts the run of `answer`, after the messages `before`, and answers with its stream.
    fn answer(
        &self,
        conversation: String,
        answer: MessageRow,
        before: &[MessageRow],
        provider: super::BoxTextProvider,
        shared: Vec<SharedContext>,
        answers: Option<Vec<crate::schema::ApprovalAnswer>>,
    ) -> laravel::Result<Response> {
        let history = steps::history(before.iter().map(|message| Steps::read(&message.steps).sent()));
        let (sink, chunks) = mpsc::unbounded_channel();
        let assistant = self.assistant();
        Run {
            panel: Arc::clone(&self.panel),
            user: self.user.clone(),
            store: Arc::clone(&self.store),
            provider,
            grant: Calls::<U>::every_scope(),
            actions: assistant.actions.clone(),
            instructions: assistant.instructions.clone(),
            max_steps: assistant.max_steps,
            budget: assistant.daily_token_budget,
            conversation,
            question: before.last().map(|asked| asked.id.clone()),
            row: answer,
            history,
            shared,
            sink: Some(sink),
        }
        .start(answers)?;
        Ok(stream::response(stream::of_run(chunks)))
    }

    /// The stream of the run that goes on, from its row, or `204` when none does.
    pub(crate) async fn follow(&self, id: &str) -> laravel::Result<Response> {
        let row = self.conversation(id).await?;
        let Some(message) = row.running_message_id else {
            return Ok(StatusCode::NO_CONTENT.into_response());
        };
        let running = self.store.message(&row.id, &message).await?;
        if running.as_ref().map(MessageState::of) != Some(MessageState::Running) {
            return Ok(StatusCode::NO_CONTENT.into_response());
        }
        let stopped = self.panel.trans("assistant.stopped_by_user", &[]);
        let chunks = stream::follow(Arc::clone(&self.store), row.id, message, stopped);
        Ok(stream::response(chunks))
    }

    /// Stops the run that goes on. What it wrote stays.
    pub(crate) async fn stop(&self, id: &str) -> laravel::Result<()> {
        let row = self.conversation(id).await?;
        let Some(message) = row.running_message_id else {
            return Ok(());
        };
        if let Some(running) = self.store.message(&row.id, &message).await?
            && running.status == MessageState::Running.stored()
        {
            let stopped = MessageRow {
                status: MessageState::Stopped.stored().to_owned(),
                ..running
            };
            if self
                .store
                .save_message(&row.id, MessageState::Running.stored(), &stopped)
                .await?
            {
                self.store.release(&row.id, &message).await?;
            }
        }
        Ok(())
    }

    // What of `context` the assistant may read, which is all that it hears of: a page, a selection or a form of a
    // resource that isn't open to AI shares nothing.
    fn opened(&self, mut context: Vec<SharedContext>) -> Vec<SharedContext> {
        let opens = |slug: &str, operation: Operation<'_>| {
            let mut resources = self.panel.resources.iter();
            resources
                .find(|resource| resource.identity().slug() == slug)
                .is_some_and(|resource| Interface::Ai.exposure(&**resource).allows(&operation))
        };
        context.retain(|shared| match shared {
            SharedContext::Record(record) => opens(&record.resource, Operation::Read),
            SharedContext::List(list) => opens(&list.resource, Operation::List),
            SharedContext::Selection(selection) => opens(&selection.resource, Operation::Read),
            SharedContext::Form(form) => {
                let write = if form.key.is_some() {
                    Operation::Update
                } else {
                    Operation::Create
                };
                opens(&form.resource, Operation::Read) || opens(&form.resource, write)
            }
            SharedContext::Screen(_) => true,
        });
        context
    }

    fn check(&self, text: &str, context: &[SharedContext]) -> laravel::Result<()> {
        let mut invalid = InvalidInput::new();
        if text.is_empty() {
            invalid = invalid.with("text", self.panel.trans("assistant.errors.empty", &[]));
        }
        if text.chars().count() > MESSAGE_LENGTH {
            let message = self
                .panel
                .trans("assistant.errors.too_long", &[("max", &MESSAGE_LENGTH)]);
            invalid = invalid.with("text", message);
        }
        if context.len() > SHARED {
            let message = self
                .panel
                .trans("assistant.errors.too_much_shared", &[("max", &SHARED)]);
            invalid = invalid.with("context", message);
        }
        if invalid.is_empty() {
            Ok(())
        } else {
            Err(invalid.into())
        }
    }

    // A `429` until the next day of the panel's time zone, once the user's tokens of the day are spent.
    async fn over_budget(&self) -> laravel::Result<Option<Response>> {
        let Some(budget) = self.assistant().daily_token_budget else {
            return Ok(None);
        };
        let (today, tomorrow) = super::budget_day(&self.panel.localization.timezone)?;
        let spent = self.store.spent_tokens(&self.user, &today.to_string()).await?;
        if spent < budget {
            return Ok(None);
        }
        let seconds = tomorrow.duration_since(laravel::now().timestamp()).as_secs().max(1);
        let message = self.panel.trans("assistant.errors.budget", &[]);
        Ok(Some(
            (StatusCode::TOO_MANY_REQUESTS, Json(json!({ "message": message })))
                .with_header("retry-after", seconds.to_string()),
        ))
    }

    // The user's words for the provider, with what goes with them: the date, the locale and what they share, which
    // the model reads through a tool rather than here, and what they undid.
    fn prompt(&self, text: &str, context: &[SharedContext], undone: Option<&str>) -> String {
        let today = laravel::time::today();
        let locale = crate::i18n::locale();
        let mut about = format!("Today is {today} (UTC). The user's locale is {locale}.");
        if !context.is_empty() {
            let shared: Vec<String> = context.iter().map(describe).collect();
            about.push_str(&format!(
                " The user shares {}: call {SHARED_CONTEXT} to read it.",
                shared.join("; ")
            ));
        }
        if let Some(undone) = undone {
            about.push(' ');
            about.push_str(undone);
        }
        format!("{text}\n\n<context>\n{about}\n</context>")
    }

    // How the conversation names what a message shares.
    async fn labels(&self, context: &[SharedContext]) -> laravel::Result<Vec<SharedContextLabel>> {
        let calls = Calls {
            panel: &self.panel,
            user: &self.user,
            grant: &Calls::<U>::every_scope(),
            actions: &[],
            shared: context,
            calls_url: None,
        };
        let mut labels = Vec::new();
        for shared in context {
            labels.push(calls.label(shared).await?);
        }
        Ok(labels)
    }
}

// An answer that waited, with each of its proposals declined, which the model reads with the next message.
fn declined(waiting: MessageRow) -> laravel::Result<MessageRow> {
    let mut steps = Steps::read(&waiting.steps);
    let parts: Vec<ConversationPart> = serde_json::from_value(waiting.parts.clone()).unwrap_or_default();
    let mut transcript = Transcript::of(parts);
    let mut results = std::mem::take(&mut steps.results);
    for frozen in &mut steps.proposals {
        if frozen.approved.is_some() {
            continue;
        }
        frozen.approved = Some(false);
        transcript.answer(&frozen.id, false, None);
        transcript.deny(&frozen.tool_call_id);
        results.push(super::provider::ToolResult {
            id: frozen.tool_call_id.clone(),
            name: frozen.tool.clone(),
            output: json!({
                "error": "declined",
                "message": "The user sent a message instead of approving this call, so nothing ran.",
            })
            .to_string(),
            failed: false,
            denied: true,
        });
    }
    steps.messages.push(Message {
        role: Role::Tool,
        content: results.into_iter().map(ContentPart::ToolResult).collect(),
        replay_blocks: Vec::new(),
    });
    steps.settle();
    Ok(MessageRow {
        status: MessageState::Completed.stored().to_owned(),
        parts: serde_json::to_value(&transcript.parts)?,
        steps: steps.value(),
        ..waiting
    })
}

// What a message shares, by reference, for the model.
fn describe(shared: &SharedContext) -> String {
    match shared {
        SharedContext::Record(record) => format!("a record of `{}`", record.resource),
        SharedContext::List(list) => format!("the list of `{}` as they see it", list.resource),
        SharedContext::Selection(selection) => format!("records that they selected in `{}`", selection.resource),
        SharedContext::Form(form) => format!("the form of `{}` that they are editing", form.resource),
        SharedContext::Screen(screen) => format!("the screen {}", screen.id),
    }
}

// A message as the browser draws it.
fn shown(conversation: &str, row: &MessageRow, labels: Vec<SharedContextLabel>) -> ConversationMessage {
    let is_user = row.role == "user";
    let state = MessageState::of(row);
    ConversationMessage {
        id: row.id.clone(),
        role: if is_user {
            MessageRole::User
        } else {
            MessageRole::Assistant
        },
        metadata: ConversationMessageMetadata {
            status: (!is_user).then(|| state.status()),
            ..metadata(conversation, &row.created_at, labels, state)
        },
        parts: serde_json::from_value(row.parts.clone()).unwrap_or_default(),
    }
}

// The framework reads a blank string as `null`, which leaves the field blank, the field's own error rather than the
// body's.
fn blank(field: &str, mut body: Map<String, Value>) -> Map<String, Value> {
    if let Some(value @ Value::Null) = body.get_mut(field) {
        *value = Value::String(String::new());
    }
    body
}

// A body as a contract's type: a shape that it isn't is a `422`.
fn read<T: DeserializeOwned>(body: Map<String, Value>) -> laravel::Result<T> {
    serde_json::from_value(Value::Object(body))
        .map_err(|error| InvalidInput::new().with("body", error.to_string()).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_is_the_first_message_on_one_line_cut_at_a_word() {
        assert_eq!(title_of("  What waits\nfor   a review?  "), "What waits for a review?");
        let long = "Publish every post that waits for a review today, then tell the writers which ones went out \
                    and which ones still need edits";
        let title = title_of(long);
        assert_eq!(
            title,
            "Publish every post that waits for a review today, then tell the writers which"
        );
        assert!(title.chars().count() <= TITLE_LENGTH);
        let word = "a".repeat(100);
        assert_eq!(title_of(&word).chars().count(), TITLE_LENGTH);
        let exact = format!("{} b", "a".repeat(78));
        assert_eq!(title_of(&exact), exact);
    }

    #[test]
    fn a_title_counts_characters_rather_than_bytes() {
        let vietnamese = "Những bài nào đang chờ duyệt và ai đang giữ chúng trong bàn biên tập của tòa soạn hôm nay";
        let title = title_of(vietnamese);
        assert!(title.chars().count() <= TITLE_LENGTH);
        assert!(vietnamese.starts_with(&title));
        assert!(!title.ends_with(' '));
    }

    fn row(status: &str, updated_at: &str) -> MessageRow {
        MessageRow {
            id: "01KCV8Y41B7H2C9D3E5F6G8H0J".to_owned(),
            position: 1,
            role: "assistant".to_owned(),
            status: status.to_owned(),
            parts: json!([]),
            steps: json!({}),
            input_tokens: 0,
            output_tokens: 0,
            created_at: "2026-12-17T09:30:00Z".to_owned(),
            updated_at: updated_at.to_owned(),
        }
    }

    #[test]
    fn a_running_answer_that_nothing_wrote_for_30_seconds_reads_as_interrupted() {
        let now: laravel::time::Timestamp = "2026-12-17T09:30:31Z".parse().unwrap();
        assert_eq!(
            MessageState::at(&row("running", "2026-12-17T09:30:01Z"), now),
            MessageState::Running
        );
        assert_eq!(
            MessageState::at(&row("running", "2026-12-17T09:30:00Z"), now),
            MessageState::Interrupted
        );
        assert_eq!(
            MessageState::at(&row("awaiting_approval", "2026-12-17T09:30:00Z"), now),
            MessageState::AwaitingApproval
        );
    }

    fn waiting_for(proposal: &str) -> MessageRow {
        MessageRow {
            steps: json!({ "proposals": [{ "id": proposal, "toolCallId": "call-1-0", "tool": "create-record",
                "arguments": {}, "expiresAt": "2026-12-17T10:30:00Z" }] }),
            ..row("awaiting_approval", "2026-12-17T09:30:00Z")
        }
    }

    #[test]
    fn an_answer_that_waits_again_for_other_proposals_isn_t_the_one_that_a_request_read() {
        let now: laravel::time::Timestamp = "2026-12-17T09:31:00Z".parse().unwrap();
        let first = waiting_for("01KCV8Y41B7H2C9D3E5F6G8H0K");
        assert!(is_unchanged_at(&first, &first.clone(), now));
        // The approval of the first round ran, and the model proposed again.
        let second = waiting_for("01KCV8Y41B7H2C9D3E5F6G8H0M");
        assert!(!is_unchanged_at(&first, &second, now));
        // Another request resumed it, and its run goes on.
        let resumed = MessageRow {
            status: "running".to_owned(),
            updated_at: "2026-12-17T09:30:59Z".to_owned(),
            ..first.clone()
        };
        assert!(!is_unchanged_at(&first, &resumed, now));
    }

    #[test]
    fn a_silent_run_that_wrote_since_isn_t_interrupted_anymore() {
        let now: laravel::time::Timestamp = "2026-12-17T09:31:00Z".parse().unwrap();
        let silent = row("running", "2026-12-17T09:30:00Z");
        assert!(is_unchanged_at(&silent, &silent.clone(), now));
        let beating = row("running", "2026-12-17T09:30:58Z");
        assert!(!is_unchanged_at(&silent, &beating, now));
    }
}
