use std::collections::VecDeque;
use std::fmt::Display;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use laravel::Application;
use laravel::http::StatusCode;
use laravel::testing::{MakesHttpRequests, TestRequest, TestResponse};
use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::Notify;

use super::{PassesMultiFactorChallenges, TestPanel};
use crate::ai::Tool;
use crate::assistant::provider::ProviderError;
use crate::assistant::transcript::Transcript;
use crate::assistant::{
    Answering, BoxTextProvider, FinishReason, StepEvent, StepRequest, StepResponse, StepStream, TextProvider, ToolCall,
    Usage,
};
use crate::resource::{BoxFuture, key_segment};
use crate::schema::{
    ConversationPart, MessageChunk, MessageStatus, SharedContext, SharedForm, SharedList, SharedRecord,
    SharedSelection, ToolApproval, ToolCallState, ToolMessagePart, props::BulkSelection,
};
use crate::{PanelUser, Resource};

/// Answers for every panel's assistant with a script, in place of a provider: no network and no
/// key. `app.fake_assistant()` swaps it in.
pub trait FakesAssistant: super::sealed::Sealed {
    /// A fake provider that answers each step with the next [`Reply`] of its
    /// [`script`](FakeAssistant::script). A step that no reply answers fails its answer, and the
    /// test once the fake goes, so that nothing is prompted that the test didn't write.
    fn fake_assistant(&self) -> FakeAssistant;
}

impl FakesAssistant for Application {
    fn fake_assistant(&self) -> FakeAssistant {
        let script = Arc::new(Script::default());
        self.swap(Answering(Some(BoxTextProvider::new(Scripted(Arc::clone(&script))))));
        FakeAssistant {
            script: Arc::clone(&script),
            _strays: Arc::new(Strays(script)),
        }
    }
}

/// The fake provider's handle: its script, and what the assistant sent it.
///
/// ```ignore
/// let provider = app.fake_assistant().script([
///     Reply::call("run-action", json!({ "resource": "posts", "action": "publish", "keys": [12] })),
///     Reply::text("Published."),
/// ]);
/// let assistant = app.halogen().tenant(&forge).assistant(&editor);
/// let asked = assistant.send("Publish the Rust post").await;
/// asked.assert_proposed(Tool::RunAction, &["Rust in production"]);
/// assistant.approve(&asked).await.assert_text("Published.");
/// provider.assert_not_prompted("fee");
/// ```
pub struct FakeAssistant {
    script: Arc<Script>,
    _strays: Arc<Strays>,
}

impl std::fmt::Debug for FakeAssistant {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("FakeAssistant").finish_non_exhaustive()
    }
}

#[derive(Default)]
struct Script {
    replies: Mutex<VecDeque<Reply>>,
    sent: Mutex<Vec<StepRequest>>,
    strays: AtomicUsize,
    released: Notify,
}

// Fails the test whose answers asked for more than its script holds.
struct Strays(Arc<Script>);

impl Drop for Strays {
    fn drop(&mut self) {
        let strays = self.0.strays.load(Ordering::SeqCst);
        if strays > 0 && !std::thread::panicking() {
            panic!(
                "the assistant asked the fake provider for {strays} step(s) that its script has no reply for: add a \
                 `Reply` for each step to `script`"
            );
        }
    }
}

impl FakeAssistant {
    /// Adds `replies`, one for each step that the assistant asks for, in order.
    #[must_use]
    pub fn script(self, replies: impl IntoIterator<Item = Reply>) -> Self {
        lock(&self.script.replies).extend(replies);
        self
    }

    /// Lets a [`held`](Reply::held) step end.
    pub fn release(&self) {
        self.script.released.notify_one();
    }

    /// Every step that the assistant sent, in order.
    pub fn sent(&self) -> Vec<StepRequest> {
        lock(&self.script.sent).clone()
    }

    /// Asserts that a step that the assistant sent matches `step`.
    ///
    /// # Panics
    ///
    /// When none does.
    #[track_caller]
    pub fn assert_sent(&self, step: impl Fn(&SentStep) -> bool) {
        let sent = self.sent();
        assert!(
            sent.iter().any(|request| step(&SentStep::of(request))),
            "no step of the {} that the assistant sent matches",
            sent.len()
        );
    }

    /// Asserts that no step that the assistant sent holds `text`: its instructions, its messages, its
    /// tools and what the tools answered.
    ///
    /// # Panics
    ///
    /// When one does.
    #[track_caller]
    pub fn assert_not_prompted(&self, text: &str) {
        for (index, request) in self.sent().iter().enumerate() {
            assert!(
                !SentStep::of(request).contains(text),
                "the assistant's step {index} sent “{text}” to the provider"
            );
        }
    }
}

/// A step that the assistant sent to the provider.
#[derive(Debug)]
pub struct SentStep {
    request: StepRequest,
    text: String,
}

impl SentStep {
    fn of(request: &StepRequest) -> Self {
        let sent = json!({
            "instructions": request.instructions,
            "messages": request.messages,
            "tools": request.tools,
        });
        Self {
            request: request.clone(),
            text: sent.to_string(),
        }
    }

    /// Whether the step holds `text` anywhere.
    pub fn contains(&self, text: &str) -> bool {
        self.text.contains(text)
    }

    /// The step as the provider received it.
    pub fn request(&self) -> &StepRequest {
        &self.request
    }
}

/// The fake provider's answer to one step: its words, its calls, or its failure.
#[derive(Debug, Clone)]
pub struct Reply {
    text: String,
    calls: Vec<(String, Value)>,
    usage: Usage,
    held: bool,
    during: Option<Meanwhile>,
    cut: bool,
    failure: Option<String>,
    status: Option<u16>,
}

/// What happens while a step is open, which the clones of a reply share and one step runs.
#[derive(Clone)]
struct Meanwhile(Arc<Mutex<Option<BoxFuture<'static, ()>>>>);

impl std::fmt::Debug for Meanwhile {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Meanwhile")
    }
}

impl Reply {
    /// Words that end the answer.
    pub fn text(text: impl Into<String>) -> Self {
        Self::step(text, Vec::<(String, Value)>::new())
    }

    /// A call of the tool named `tool`, such as `run-action`, with `input`.
    pub fn call(tool: impl Into<String>, input: Value) -> Self {
        Self::calls([(tool.into(), input)])
    }

    /// Several calls in one step.
    pub fn calls<S: Into<String>>(calls: impl IntoIterator<Item = (S, Value)>) -> Self {
        Self::step("", calls)
    }

    /// Words, then calls, in one step.
    pub fn step<S: Into<String>>(text: impl Into<String>, calls: impl IntoIterator<Item = (S, Value)>) -> Self {
        Self {
            text: text.into(),
            calls: calls.into_iter().map(|(tool, input)| (tool.into(), input)).collect(),
            usage: Usage::default(),
            held: false,
            during: None,
            cut: false,
            failure: None,
            status: None,
        }
    }

    /// A failure of the provider, such as an outage, with its words.
    pub fn failure(message: impl Into<String>) -> Self {
        Self {
            failure: Some(message.into()),
            ..Self::text("")
        }
    }

    /// A refusal of the provider with the HTTP status that it answered, such as a 413 for a request that it takes as too
    /// large, with its words.
    pub fn refusal(status: u16, message: impl Into<String>) -> Self {
        Self {
            status: Some(status),
            ..Self::failure(message)
        }
    }

    /// The tokens that the step read and wrote, for the budget, which the step counts before its calls, as a provider
    /// counts them while it writes.
    #[must_use]
    pub fn usage(mut self, input: u64, output: u64) -> Self {
        self.usage = Usage {
            input_tokens: input,
            output_tokens: output,
            ..Usage::default()
        };
        self
    }

    /// Keeps the step open after its words until [`FakeAssistant::release`], as a slow model does, so
    /// that a test stops the run or follows it meanwhile.
    #[must_use]
    pub fn held(mut self) -> Self {
        self.held = true;
        self
    }

    /// Runs `then` after the step's words and before it ends, as what happens while a model writes: a user who
    /// loses their access, or a message that is deleted. The step fails with `then`.
    #[must_use]
    pub fn during(mut self, then: impl Future<Output = laravel::Result<()>> + Send + 'static) -> Self {
        self.during = Some(Meanwhile(Arc::new(Mutex::new(Some(Box::pin(then))))));
        self
    }

    /// Ends the reply at the most tokens that a step writes, in the middle of its words.
    #[must_use]
    pub fn cut_short(mut self) -> Self {
        self.cut = true;
        self
    }
}

#[derive(Clone)]
struct Scripted(Arc<Script>);

impl TextProvider for Scripted {
    async fn stream_step(&self, request: &StepRequest) -> laravel::Result<StepStream> {
        let script = Arc::clone(&self.0);
        lock(&script.sent).push(request.clone());
        let Some(reply) = lock(&script.replies).pop_front() else {
            script.strays.fetch_add(1, Ordering::SeqCst);
            return Err(laravel::Error::msg("the fake assistant has no reply for this step"));
        };
        if let Some(failure) = reply.failure {
            return Err(match reply.status {
                Some(status) => ProviderError::new(Some(status), failure).into(),
                None => laravel::Error::msg(failure),
            });
        }
        // Each step numbers its calls from 0 again, as some endpoints do, so that a test never leans on the provider's IDs.
        let calls: Vec<ToolCall> = reply
            .calls
            .into_iter()
            .enumerate()
            .map(|(index, (name, arguments))| ToolCall {
                id: format!("call_{index}"),
                name,
                arguments,
            })
            .collect();
        let response = StepResponse {
            text: reply.text.clone(),
            tool_calls: calls.clone(),
            finish_reason: if reply.cut {
                FinishReason::Length
            } else if calls.is_empty() {
                FinishReason::Stop
            } else {
                FinishReason::ToolCalls
            },
            usage: reply.usage,
            ..StepResponse::default()
        };
        let held = reply.held;
        let during = reply.during.and_then(|during| lock(&during.0).take());
        let text = reply.text;
        let usage = reply.usage;
        Ok(Box::pin(laravel::stream::stream! {
            if !text.is_empty() {
                yield laravel::Result::Ok(StepEvent::TextDelta { delta: text });
            }
            if usage != Usage::default() {
                yield laravel::Result::Ok(StepEvent::Usage(usage));
            }
            if held {
                script.released.notified().await;
            }
            if let Some(during) = during {
                during.await?;
            }
            for call in calls {
                yield laravel::Result::Ok(StepEvent::ToolCall(call));
            }
            yield laravel::Result::Ok(StepEvent::Finish(response));
        }))
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<'a, U: PanelUser, T> TestPanel<'a, U, T> {
    /// The assistant of `user` in the panel, under its tenant after [`tenant`](Self::tenant): a
    /// conversation that the first [`send`](TestAssistant::send) opens and the others go on.
    pub fn assistant(&self, user: &U) -> TestAssistant<'a, U> {
        TestAssistant {
            app: self.app(),
            base: format!("{}/assistant/conversations", self.base()),
            user: user.clone(),
            conversation: Mutex::new(None),
            shared: Mutex::new(Vec::new()),
        }
    }
}

/// A user's conversation with the assistant, through its routes, as the browser holds it.
pub struct TestAssistant<'a, U> {
    app: &'a Application,
    base: String,
    user: U,
    conversation: Mutex<Option<String>>,
    shared: Mutex<Vec<SharedContext>>,
}

impl<U> std::fmt::Debug for TestAssistant<'_, U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TestAssistant")
            .field("base", &self.base)
            .finish_non_exhaustive()
    }
}

impl<U: PanelUser> TestAssistant<'_, U> {
    /// The conversation that the messages go to, once the first opened it.
    pub fn conversation(&self) -> Option<String> {
        lock(&self.conversation).clone()
    }

    /// Goes on in the conversation `id`, such as another user's, rather than in the one that the first
    /// message opens.
    pub fn in_conversation(&self, id: impl Into<String>) -> &Self {
        *lock(&self.conversation) = Some(id.into());
        self
    }

    /// Shares the record of `R` whose route key is `key` with the next message.
    pub fn share_record<R: Resource<U> + Default>(&self, key: impl Display) -> &Self {
        self.share(SharedContext::Record(SharedRecord {
            resource: slug::<U, R>(),
            key: json!(key.to_string()),
            parent: None,
        }))
    }

    /// Shares the list of `R` as `query`, such as `filter[stage]=review`, shows it with the next message.
    pub fn share_list<R: Resource<U> + Default>(&self, query: &str) -> &Self {
        self.share(SharedContext::List(SharedList {
            resource: slug::<U, R>(),
            query: query.to_owned(),
            parent: None,
        }))
    }

    /// Shares the records of `R` whose route keys are `keys`, as the list selected them.
    pub fn share_selection<R: Resource<U> + Default>(&self, keys: impl IntoIterator<Item = impl Display>) -> &Self {
        self.share(SharedContext::Selection(SharedSelection {
            resource: slug::<U, R>(),
            selection: BulkSelection::Keys {
                keys: keys.into_iter().map(|key| key.to_string()).collect(),
                versions: None,
            },
            parent: None,
            query: None,
        }))
    }

    /// Shares the form of `R` that the user edits, with its unsaved `values`, of the record whose route
    /// key is `key`, or a create's form without one.
    pub fn share_form<R: Resource<U> + Default>(&self, key: Option<&dyn Display>, values: impl Serialize) -> &Self {
        let values = match serde_json::to_value(values) {
            Ok(Value::Object(values)) => values,
            _ => panic!("a shared form's values are an object"),
        };
        self.share(SharedContext::Form(SharedForm {
            resource: slug::<U, R>(),
            values,
            key: key.map(|key| json!(key.to_string())),
            parent: None,
        }))
    }

    /// Shares `context` with the next message.
    pub fn share(&self, context: SharedContext) -> &Self {
        lock(&self.shared).push(context);
        self
    }

    /// Sends `text`, with what was shared since the last message, and reads the answer's stream to its
    /// end. The first message opens the conversation.
    pub async fn send(&self, text: &str) -> AssistantAnswer {
        let context = std::mem::take(&mut *lock(&self.shared));
        let body = json!({ "text": text, "context": context });
        let url = match self.conversation() {
            Some(id) => format!("{}/{}/messages", self.base, key_segment(&id)),
            None => self.base.clone(),
        };
        let answer = AssistantAnswer::read(self.request(self.app.post(url).json(body)).await);
        if self.conversation().is_none() {
            *lock(&self.conversation) = answer.conversation.clone();
        }
        answer
    }

    /// Approves every proposal of `answer` that waits, and reads the stream that goes on.
    pub async fn approve(&self, answer: &AssistantAnswer) -> AssistantAnswer {
        let answers: Vec<Value> = answer
            .waiting()
            .map(|id| json!({ "id": id, "approved": true }))
            .collect();
        self.answer(answers).await
    }

    /// Declines every proposal of `answer` that waits, with the user's `reason`.
    pub async fn decline(&self, answer: &AssistantAnswer, reason: Option<&str>) -> AssistantAnswer {
        let answers: Vec<Value> = answer
            .waiting()
            .map(|id| json!({ "id": id, "approved": false, "reason": reason }))
            .collect();
        self.answer(answers).await
    }

    async fn answer(&self, answers: Vec<Value>) -> AssistantAnswer {
        let url = format!("{}/approvals", self.conversation_url());
        AssistantAnswer::read(
            self.request(self.app.post(url).json(json!({ "answers": answers })))
                .await,
        )
    }

    /// Stops the run that goes on.
    pub async fn stop(&self) -> TestResponse {
        let url = format!("{}/run", self.conversation_url());
        self.request(self.app.delete(url)).await
    }

    /// Follows the run that goes on from its row, as the browser does once its connection returns, and
    /// reads it to its end. A run that doesn't go on answers `204`, with no chunk.
    pub async fn follow(&self) -> AssistantAnswer {
        let url = format!("{}/run", self.conversation_url());
        AssistantAnswer::read(self.request(self.app.get(url)).await)
    }

    /// Reads the conversation with its messages, a [`ConversationMessages`](crate::schema::ConversationMessages).
    pub async fn show(&self) -> TestResponse {
        let url = self.conversation_url();
        self.request(self.app.get(url)).await
    }

    /// A request of the assistant's routes as the user, to a path under its conversations, such as `""`
    /// for their list or `"/{id}/calls/{call}"`.
    pub fn request_to(&self, method: laravel::http::Method, path: &str) -> TestRequest {
        let url = format!("{}{path}", self.base);
        self.request(self.app.request(method, url))
    }

    // As a user whom the panel lets in, past a challenge of their second factor.
    fn request(&self, request: TestRequest) -> TestRequest {
        request
            .header("accept", "application/json")
            .acting_as_past_challenge(&self.user)
    }

    #[track_caller]
    fn conversation_url(&self) -> String {
        let id = self
            .conversation()
            .expect("send a message first, which opens the conversation");
        format!("{}/{}", self.base, key_segment(&id))
    }
}

fn slug<U: 'static, R: Resource<U> + Default>() -> String {
    R::default().identity().slug().to_owned()
}

/// A tool, by its wire name, as an answer's assertions name it.
pub trait CalledTool {
    /// The tool's wire name, such as `run-action`.
    fn tool_name(&self) -> &str;
}

impl CalledTool for Tool {
    fn tool_name(&self) -> &str {
        self.name()
    }
}

impl CalledTool for &str {
    fn tool_name(&self) -> &str {
        self
    }
}

/// An answer's stream, read to its end: its chunks, and the message that they build, as core's reader
/// builds it.
#[derive(Debug)]
pub struct AssistantAnswer {
    status: StatusCode,
    body: String,
    chunks: Vec<MessageChunk>,
    parts: Vec<ConversationPart>,
    message: Option<String>,
    conversation: Option<String>,
    state: Option<MessageStatus>,
    error: Option<String>,
    // The seconds of each wait for the provider that the stream told.
    waits: Vec<u64>,
}

impl AssistantAnswer {
    fn read(response: TestResponse) -> Self {
        let status = response.status();
        let body = response.text();
        let mut answer = Self {
            status,
            body: body.clone(),
            chunks: Vec::new(),
            parts: Vec::new(),
            message: None,
            conversation: None,
            state: None,
            error: None,
            waits: Vec::new(),
        };
        if status != StatusCode::OK {
            return answer;
        }
        let mut transcript = Transcript::default();
        for event in body.split("\n\n") {
            let data: Vec<&str> = event.lines().filter_map(|line| line.strip_prefix("data: ")).collect();
            if data.is_empty() || data == ["[DONE]"] {
                continue;
            }
            let chunk: MessageChunk = serde_json::from_str(&data.join("\n"))
                .unwrap_or_else(|error| panic!("the stream sent a chunk that isn't one: {error}\n{event}"));
            answer.apply(&mut transcript, &chunk);
            answer.chunks.push(chunk);
        }
        answer.parts = transcript.parts;
        answer
    }

    fn apply(&mut self, transcript: &mut Transcript, chunk: &MessageChunk) {
        match chunk {
            MessageChunk::Start(start) => {
                *transcript = Transcript::default();
                self.message = Some(start.message_id.clone());
                self.conversation = Some(start.message_metadata.conversation_id.clone());
                self.state = start.message_metadata.status;
            }
            MessageChunk::StartStep => {
                transcript.step_start();
            }
            MessageChunk::TextStart(_) => {
                transcript.text("");
            }
            MessageChunk::TextDelta(delta) => {
                transcript.text(&delta.delta);
            }
            MessageChunk::TextEnd(_) => {
                transcript.close_text();
            }
            MessageChunk::ToolInputAvailable(call) => {
                transcript.call(ToolMessagePart {
                    tool_name: call.tool_name.clone(),
                    tool_call_id: call.tool_call_id.clone(),
                    input: call.input.clone(),
                    title: call.title.clone(),
                    ..ToolMessagePart::default()
                });
            }
            MessageChunk::ToolApprovalRequest(request) => {
                transcript.propose(
                    &request.tool_call_id,
                    ToolApproval {
                        id: request.approval_id.clone(),
                        descriptor: Some(request.approval_descriptor.clone()),
                        ..ToolApproval::default()
                    },
                );
            }
            MessageChunk::ToolApprovalResponse(response) => {
                transcript.answer(&response.approval_id, response.approved, response.reason.clone());
            }
            MessageChunk::ToolOutputAvailable(output) => {
                transcript.output(&output.tool_call_id, output.output.clone());
            }
            MessageChunk::ToolOutputError(error) => {
                transcript.fail(&error.tool_call_id, error.error_text.clone());
            }
            MessageChunk::ToolOutputDenied(denied) => {
                transcript.deny(&denied.tool_call_id);
            }
            MessageChunk::MessageMetadata(metadata) => self.state = metadata.message_metadata.status,
            MessageChunk::Finish(finish) => self.state = finish.message_metadata.status,
            MessageChunk::FinishStep => {
                transcript.step_end();
            }
            MessageChunk::Wait(wait) => self.waits.push(wait.data.seconds),
            MessageChunk::Error(error) => self.error = Some(error.error_text.clone()),
            MessageChunk::Abort(_) => {
                transcript.close_text();
            }
        }
    }

    /// The response's status.
    pub fn http_status(&self) -> StatusCode {
        self.status
    }

    /// The chunks of the stream, in order.
    pub fn chunks(&self) -> &[MessageChunk] {
        &self.chunks
    }

    /// The parts of the message that the chunks build.
    pub fn parts(&self) -> &[ConversationPart] {
        &self.parts
    }

    /// The conversation's ID.
    pub fn conversation(&self) -> Option<&str> {
        self.conversation.as_deref()
    }

    /// The text of the answer, its texts joined by blank lines.
    pub fn text(&self) -> String {
        self.parts
            .iter()
            .filter_map(|part| match part {
                ConversationPart::Text(text) => Some(text.text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// The IDs of the proposals that wait for the user.
    pub fn waiting(&self) -> impl Iterator<Item = String> + '_ {
        self.tools()
            .filter(|part| part.state == ToolCallState::ApprovalRequested)
            .filter_map(|part| part.approval.as_ref().map(|approval| approval.id.clone()))
    }

    fn tools(&self) -> impl Iterator<Item = &ToolMessagePart> {
        self.parts.iter().filter_map(|part| match part {
            ConversationPart::Tool(tool) => Some(&**tool),
            _ => None,
        })
    }

    /// Asserts the response's status, such as `409` for a second run of one conversation.
    ///
    /// # Panics
    ///
    /// When it is another.
    #[track_caller]
    pub fn assert_http_status(&self, status: u16) -> &Self {
        assert_eq!(
            self.status.as_u16(),
            status,
            "the assistant answered {}: {}",
            self.status,
            self.body
        );
        self
    }

    /// Asserts the answer's state when its stream ended, such as `MessageStatus::AwaitingApproval`.
    ///
    /// # Panics
    ///
    /// When it is another.
    #[track_caller]
    pub fn assert_status(&self, status: MessageStatus) -> &Self {
        self.assert_streamed();
        assert_eq!(
            self.state,
            Some(status),
            "the answer ended {:?}{}",
            self.state,
            self.failure()
        );
        self
    }

    /// Asserts that the stream told of a wait of `seconds` for the provider, as on its overload.
    ///
    /// # Panics
    ///
    /// When it told of none such.
    #[track_caller]
    pub fn assert_waited(&self, seconds: u64) -> &Self {
        assert!(
            self.waits.contains(&seconds),
            "the stream told of the waits {:?}",
            self.waits
        );
        self
    }

    /// Asserts that the answer failed, telling the user `error`.
    ///
    /// # Panics
    ///
    /// When it ended otherwise, or told something else.
    #[track_caller]
    pub fn assert_failed(&self, error: &str) -> &Self {
        self.assert_status(MessageStatus::Failed);
        assert!(
            self.error.as_deref().is_some_and(|said| said.contains(error)),
            "the answer failed with {:?}, not {error:?}",
            self.error
        );
        self
    }

    /// Asserts that the answer's text holds `text`.
    ///
    /// # Panics
    ///
    /// When it doesn't.
    #[track_caller]
    pub fn assert_text(&self, text: &str) -> &Self {
        self.assert_streamed();
        assert!(
            self.text().contains(text),
            "the answer's text is “{}”, without “{text}”{}",
            self.text(),
            self.failure()
        );
        self
    }

    /// Asserts that the answer called `tool`, and the call ran.
    ///
    /// # Panics
    ///
    /// When it didn't.
    #[track_caller]
    pub fn assert_tool_called(&self, tool: impl CalledTool) -> &Self {
        let name = tool.tool_name();
        assert!(
            self.tools()
                .any(|part| part.tool_name == name && part.state == ToolCallState::OutputAvailable),
            "the answer made no call of `{name}` that ran: {}",
            self.calls()
        );
        self
    }

    /// Asserts that a call of `tool` failed or was refused, with words that hold `error`.
    ///
    /// # Panics
    ///
    /// When none did.
    #[track_caller]
    pub fn assert_tool_error(&self, tool: impl CalledTool, error: &str) -> &Self {
        let name = tool.tool_name();
        assert!(
            self.tools().any(|part| part.tool_name == name
                && part.state == ToolCallState::OutputError
                && part.error_text.as_deref().is_some_and(|text| text.contains(error))),
            "the answer made no call of `{name}` that failed with “{error}”: {}",
            self.calls()
        );
        self
    }

    /// Asserts that a call of `tool` waits for the user, over the records titled `records`.
    ///
    /// # Panics
    ///
    /// When none does.
    #[track_caller]
    pub fn assert_proposed(&self, tool: impl CalledTool, records: &[&str]) -> &Self {
        let name = tool.tool_name();
        let proposed = self.tools().any(|part| {
            let titles: Option<Vec<&str>> = part.approval.as_ref().and_then(|approval| {
                approval
                    .descriptor
                    .as_ref()
                    .map(|proposal| proposal.records.iter().map(|record| record.title.as_str()).collect())
            });
            part.tool_name == name
                && part.state == ToolCallState::ApprovalRequested
                && titles.as_deref() == Some(records)
        });
        assert!(
            proposed,
            "the answer proposed no call of `{name}` over {records:?}: {}",
            self.calls()
        );
        self
    }

    /// Asserts that nothing waits for the user.
    ///
    /// # Panics
    ///
    /// When a call does.
    #[track_caller]
    pub fn assert_nothing_proposed(&self) -> &Self {
        self.assert_streamed();
        assert!(
            self.waiting().next().is_none(),
            "the answer proposed calls: {}",
            self.calls()
        );
        self
    }

    #[track_caller]
    fn assert_streamed(&self) {
        assert_eq!(
            self.status,
            StatusCode::OK,
            "the assistant answered {} rather than a stream: {}",
            self.status,
            self.body
        );
    }

    fn calls(&self) -> String {
        let calls: Vec<String> = self
            .tools()
            .map(|part| format!("{} ({:?})", part.tool_name, part.state))
            .collect();
        format!("[{}]{}", calls.join(", "), self.failure())
    }

    fn failure(&self) -> String {
        self.error
            .as_ref()
            .map(|error| format!(", and the run failed: {error}"))
            .unwrap_or_default()
    }
}
