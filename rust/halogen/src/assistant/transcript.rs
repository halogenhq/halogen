use std::time::Duration;

use crate::schema::{
    AbortChunk, ConversationMessageMetadata, ConversationPart, ErrorChunk, FinishChunk, MessageChunk,
    MessageMetadataChunk, StartChunk, TextDeltaChunk, TextEndChunk, TextMessagePart, TextStartChunk, TextState,
    ToolApproval, ToolApprovalRequestChunk, ToolApprovalResponseChunk, ToolCallState, ToolInputAvailableChunk,
    ToolMessagePart, ToolOutput, ToolOutputAvailableChunk, ToolOutputDeniedChunk, ToolOutputErrorChunk, Wait,
    WaitChunk,
};

/// An answer's parts, with the chunks of the UI message stream that each change of them gives. The run
/// writes through it, and a stream that replays a stored answer or follows its row reaches the same
/// parts through [`advance`](Self::advance), so that a reader builds the same message either way.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Transcript {
    pub(crate) parts: Vec<ConversationPart>,
    // Whether a step started and no `finish-step` closed it. A stored answer doesn't say where a step
    // ended, so a reader of its row closes one when the next starts, or when the answer ends.
    in_step: bool,
}

impl Transcript {
    pub(crate) fn of(parts: Vec<ConversationPart>) -> Self {
        Self { parts, in_step: false }
    }

    /// The chunks that replay `parts` from nothing, and the transcript that they leave.
    pub(crate) fn replay(parts: &[ConversationPart]) -> (Self, Vec<MessageChunk>) {
        let mut transcript = Self::default();
        let chunks = transcript.advance(parts);
        (transcript, chunks)
    }

    /// Brings the transcript to `parts`, a later state of the same answer, and gives the chunks of the
    /// change.
    pub(crate) fn advance(&mut self, parts: &[ConversationPart]) -> Vec<MessageChunk> {
        let mut chunks = Vec::new();
        // A step's new calls show before what became of each, as the run gave them: the calls, then their proposals
        // and outputs.
        let mut called = Vec::new();
        for (index, part) in parts.iter().enumerate() {
            if index >= self.parts.len() {
                if let ConversationPart::Tool(new) = part {
                    chunks.extend(self.call(ToolMessagePart {
                        tool_name: new.tool_name.clone(),
                        tool_call_id: new.tool_call_id.clone(),
                        input: new.input.clone(),
                        title: new.title.clone(),
                        ..ToolMessagePart::default()
                    }));
                    called.push(index);
                    continue;
                }
                chunks.extend(self.settle(parts, &mut called));
                chunks.extend(match part {
                    ConversationPart::StepStart => self.step_start(),
                    ConversationPart::Text(new) => {
                        let mut chunks = self.text(&new.text);
                        if new.state == Some(TextState::Done) {
                            chunks.extend(self.close_text());
                        }
                        chunks
                    }
                    ConversationPart::Tool(_) => Vec::new(),
                });
                continue;
            }
            match (&self.parts[index], part) {
                (ConversationPart::Text(old), ConversationPart::Text(new)) => {
                    let (written, was_done) = (old.text.len(), old.state == Some(TextState::Done));
                    if let Some(delta) = new.text.get(written..).filter(|delta| !delta.is_empty()) {
                        chunks.push(self.text_delta(index, delta));
                    }
                    if new.state == Some(TextState::Done) && !was_done {
                        chunks.extend(self.close_text());
                    }
                }
                (ConversationPart::Tool(old), ConversationPart::Tool(new)) if old.state != new.state => {
                    chunks.extend(tool_chunks(Some(old), new));
                    self.parts[index] = ConversationPart::Tool(new.clone());
                }
                _ => {}
            }
        }
        chunks.extend(self.settle(parts, &mut called));
        chunks
    }

    // Takes the calls at `called`, which show as called, on to their state in `parts`.
    fn settle(&mut self, parts: &[ConversationPart], called: &mut Vec<usize>) -> Vec<MessageChunk> {
        let mut chunks = Vec::new();
        for index in called.drain(..) {
            if let (ConversationPart::Tool(old), ConversationPart::Tool(new)) = (&self.parts[index], &parts[index]) {
                chunks.extend(tool_chunks(Some(old), new));
                self.parts[index] = ConversationPart::Tool(new.clone());
            }
        }
        chunks
    }

    /// A step starts: one call of the model.
    pub(crate) fn step_start(&mut self) -> Vec<MessageChunk> {
        let mut chunks = self.close_text();
        if self.in_step {
            chunks.push(MessageChunk::FinishStep);
        }
        self.in_step = true;
        self.parts.push(ConversationPart::StepStart);
        chunks.push(MessageChunk::StartStep);
        chunks
    }

    /// Text that the model wrote, which goes on the open text or starts one.
    pub(crate) fn text(&mut self, delta: &str) -> Vec<MessageChunk> {
        if let Some(index) = self.open_text() {
            return vec![self.text_delta(index, delta)];
        }
        self.parts.push(ConversationPart::Text(TextMessagePart {
            text: String::new(),
            state: Some(TextState::Streaming),
        }));
        let index = self.parts.len() - 1;
        let id = self.text_id(index);
        let mut chunks = vec![MessageChunk::TextStart(TextStartChunk { id })];
        if !delta.is_empty() {
            chunks.push(self.text_delta(index, delta));
        }
        chunks
    }

    /// The model calls a tool.
    pub(crate) fn call(&mut self, call: ToolMessagePart) -> Vec<MessageChunk> {
        let mut chunks = self.close_text();
        chunks.extend(tool_chunks(None, &call));
        self.parts.push(ConversationPart::Tool(Box::new(call)));
        chunks
    }

    /// A call waits for the user's answer to `approval`.
    pub(crate) fn propose(&mut self, call: &str, approval: ToolApproval) -> Vec<MessageChunk> {
        self.change_tool(call, |part| {
            part.state = ToolCallState::ApprovalRequested;
            part.approval = Some(approval);
        })
    }

    /// The user answers the proposal `approval`.
    pub(crate) fn answer(&mut self, approval: &str, approved: bool, reason: Option<String>) -> Vec<MessageChunk> {
        let call = self.tools().find_map(|part| {
            part.approval
                .as_ref()
                .filter(|asked| asked.id == approval)
                .map(|_| part.tool_call_id.clone())
        });
        let Some(call) = call else {
            return Vec::new();
        };
        self.change_tool(&call, |part| {
            part.state = ToolCallState::ApprovalResponded;
            if let Some(asked) = &mut part.approval {
                asked.approved = Some(approved);
                asked.reason = reason;
            }
        })
    }

    /// A call ends with what the user reads of it.
    pub(crate) fn output(&mut self, call: &str, output: ToolOutput) -> Vec<MessageChunk> {
        self.change_tool(call, |part| {
            part.state = ToolCallState::OutputAvailable;
            part.output = Some(output);
        })
    }

    /// A call fails, or is refused.
    pub(crate) fn fail(&mut self, call: &str, error: String) -> Vec<MessageChunk> {
        self.change_tool(call, |part| {
            part.state = ToolCallState::OutputError;
            part.error_text = Some(error);
        })
    }

    /// The user declined a call.
    pub(crate) fn deny(&mut self, call: &str) -> Vec<MessageChunk> {
        self.change_tool(call, |part| part.state = ToolCallState::OutputDenied)
    }

    /// A step ends.
    pub(crate) fn step_end(&mut self) -> Vec<MessageChunk> {
        let mut chunks = self.close_text();
        if std::mem::take(&mut self.in_step) {
            chunks.push(MessageChunk::FinishStep);
        }
        chunks
    }

    /// Ends the open text, if any.
    pub(crate) fn close_text(&mut self) -> Vec<MessageChunk> {
        let Some(index) = self.open_text() else {
            return Vec::new();
        };
        if let Some(ConversationPart::Text(text)) = self.parts.get_mut(index) {
            text.state = Some(TextState::Done);
        }
        vec![MessageChunk::TextEnd(TextEndChunk {
            id: self.text_id(index),
        })]
    }

    pub(crate) fn tools(&self) -> impl Iterator<Item = &ToolMessagePart> {
        self.parts.iter().filter_map(|part| match part {
            ConversationPart::Tool(tool) => Some(&**tool),
            _ => None,
        })
    }

    fn change_tool(&mut self, call: &str, change: impl FnOnce(&mut ToolMessagePart)) -> Vec<MessageChunk> {
        let found = self
            .parts
            .iter()
            .position(|part| matches!(part, ConversationPart::Tool(tool) if tool.tool_call_id == call));
        let Some(index) = found else {
            return Vec::new();
        };
        let ConversationPart::Tool(old) = &self.parts[index] else {
            return Vec::new();
        };
        let mut new = old.clone();
        change(&mut new);
        let chunks = tool_chunks(Some(old), &new);
        self.parts[index] = ConversationPart::Tool(new);
        chunks
    }

    fn open_text(&self) -> Option<usize> {
        match self.parts.last() {
            Some(ConversationPart::Text(text)) if text.state != Some(TextState::Done) => Some(self.parts.len() - 1),
            _ => None,
        }
    }

    fn text_delta(&mut self, index: usize, delta: &str) -> MessageChunk {
        if let Some(ConversationPart::Text(text)) = self.parts.get_mut(index) {
            text.text.push_str(delta);
        }
        MessageChunk::TextDelta(TextDeltaChunk {
            id: self.text_id(index),
            delta: delta.to_owned(),
        })
    }

    // A text's ID is its rank among the answer's texts, which a replay gives again.
    fn text_id(&self, index: usize) -> String {
        let rank = self.parts[..=index]
            .iter()
            .filter(|part| matches!(part, ConversationPart::Text(_)))
            .count();
        format!("text-{rank}")
    }
}

#[derive(PartialEq, PartialOrd)]
enum Stage {
    Called,
    Asked,
    Answered,
    Ended,
}

fn stage(part: &ToolMessagePart) -> Stage {
    match part.state {
        ToolCallState::InputAvailable => Stage::Called,
        ToolCallState::ApprovalRequested => Stage::Asked,
        ToolCallState::ApprovalResponded => Stage::Answered,
        ToolCallState::OutputAvailable | ToolCallState::OutputError | ToolCallState::OutputDenied => Stage::Ended,
    }
}

// The chunks that take a call from `old`, or from nothing, to `new`, each stage that it passed once.
fn tool_chunks(old: Option<&ToolMessagePart>, new: &ToolMessagePart) -> Vec<MessageChunk> {
    let mut chunks = Vec::new();
    let from = old.map(stage);
    if from.is_none() {
        chunks.push(MessageChunk::ToolInputAvailable(ToolInputAvailableChunk {
            tool_call_id: new.tool_call_id.clone(),
            tool_name: new.tool_name.clone(),
            input: new.input.clone(),
            dynamic: true,
            title: new.title.clone(),
        }));
    }
    let passed = |stage: Stage| from.as_ref().is_none_or(|from| *from < stage);
    if let Some(approval) = &new.approval {
        if passed(Stage::Asked)
            && let Some(descriptor) = &approval.descriptor
        {
            chunks.push(MessageChunk::ToolApprovalRequest(ToolApprovalRequestChunk {
                tool_call_id: new.tool_call_id.clone(),
                approval_id: approval.id.clone(),
                approval_descriptor: descriptor.clone(),
            }));
        }
        if passed(Stage::Answered)
            && let Some(approved) = approval.approved
        {
            chunks.push(MessageChunk::ToolApprovalResponse(ToolApprovalResponseChunk {
                approval_id: approval.id.clone(),
                approved,
                reason: approval.reason.clone(),
            }));
        }
    }
    if passed(Stage::Ended) {
        let call = new.tool_call_id.clone();
        match new.state {
            ToolCallState::OutputAvailable => {
                if let Some(output) = &new.output {
                    chunks.push(MessageChunk::ToolOutputAvailable(ToolOutputAvailableChunk {
                        tool_call_id: call,
                        output: output.clone(),
                    }));
                }
            }
            ToolCallState::OutputError => chunks.push(MessageChunk::ToolOutputError(ToolOutputErrorChunk {
                tool_call_id: call,
                error_text: new.error_text.clone().unwrap_or_default(),
            })),
            ToolCallState::OutputDenied => {
                chunks.push(MessageChunk::ToolOutputDenied(ToolOutputDeniedChunk {
                    tool_call_id: call,
                }));
            }
            _ => {}
        }
    }
    chunks
}

pub(crate) fn start(message: &str, metadata: ConversationMessageMetadata) -> MessageChunk {
    MessageChunk::Start(StartChunk {
        message_id: message.to_owned(),
        message_metadata: metadata,
    })
}

pub(crate) fn status(metadata: ConversationMessageMetadata) -> MessageChunk {
    MessageChunk::MessageMetadata(MessageMetadataChunk {
        message_metadata: metadata,
    })
}

pub(crate) fn error(text: String) -> MessageChunk {
    MessageChunk::Error(ErrorChunk { error_text: text })
}

pub(crate) fn abort(reason: Option<String>) -> MessageChunk {
    MessageChunk::Abort(AbortChunk { reason })
}

pub(crate) fn finish(metadata: ConversationMessageMetadata) -> MessageChunk {
    MessageChunk::Finish(FinishChunk {
        message_metadata: metadata,
    })
}

// A wait for the provider in whole seconds, rounded up, in the protocol's transient data part.
pub(crate) fn wait(wait: Duration) -> MessageChunk {
    MessageChunk::Wait(WaitChunk {
        data: Wait {
            seconds: wait.as_secs() + u64::from(wait.subsec_nanos() > 0),
        },
        transient: true,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde::Deserialize;
    use serde_json::{Map, Value};

    use super::*;
    use crate::schema::{ConversationMessage, Proposal};

    // A case of `conformance/assistant/streams`, which `case.schema.json` describes.
    #[derive(Deserialize)]
    struct Case {
        events: Vec<Event>,
        chunks: Vec<MessageChunk>,
        message: ConversationMessage,
    }

    #[derive(Deserialize)]
    #[serde(tag = "event", rename_all = "kebab-case", rename_all_fields = "camelCase")]
    enum Event {
        Start {
            message_id: String,
            metadata: ConversationMessageMetadata,
        },
        StepStart,
        Text {
            delta: String,
        },
        Call {
            tool_call_id: String,
            tool_name: String,
            title: Option<String>,
            input: Map<String, Value>,
        },
        Proposal {
            tool_call_id: String,
            approval_id: String,
            proposal: Proposal,
        },
        Answer {
            approval_id: String,
            approved: bool,
            reason: Option<String>,
        },
        Output {
            tool_call_id: String,
            output: ToolOutput,
        },
        Failure {
            tool_call_id: String,
            error_text: String,
        },
        Denied {
            tool_call_id: String,
        },
        Status {
            metadata: ConversationMessageMetadata,
        },
        StepEnd,
        Wait {
            seconds: u64,
        },
        Error {
            error_text: String,
        },
        Stop {
            reason: Option<String>,
        },
        End {
            metadata: ConversationMessageMetadata,
        },
    }

    fn cases() -> Vec<(String, Case)> {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/assistant/streams");
        let mut cases: Vec<(String, Case)> = std::fs::read_dir(&directory)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
            .filter(|path| !path.ends_with("case.schema.json"))
            .map(|path| {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                let case = serde_json::from_str(&std::fs::read_to_string(&path).unwrap())
                    .unwrap_or_else(|error| panic!("{name}: {error}"));
                (name, case)
            })
            .collect();
        cases.sort_by(|(a, _), (b, _)| a.cmp(b));
        assert!(!cases.is_empty());
        cases
    }

    // The run's events through the transcript, with the parts after each event.
    fn run(events: Vec<Event>) -> (Vec<MessageChunk>, Vec<Vec<ConversationPart>>) {
        let mut transcript = Transcript::default();
        let mut chunks = Vec::new();
        let mut states = Vec::new();
        for event in events {
            chunks.extend(match event {
                Event::Start { message_id, metadata } => vec![start(&message_id, metadata)],
                Event::StepStart => transcript.step_start(),
                Event::Text { delta } => transcript.text(&delta),
                Event::Call {
                    tool_call_id,
                    tool_name,
                    title,
                    input,
                } => transcript.call(ToolMessagePart {
                    tool_name,
                    tool_call_id,
                    input,
                    title,
                    ..ToolMessagePart::default()
                }),
                Event::Proposal {
                    tool_call_id,
                    approval_id,
                    proposal,
                } => transcript.propose(
                    &tool_call_id,
                    ToolApproval {
                        id: approval_id,
                        descriptor: Some(proposal),
                        ..ToolApproval::default()
                    },
                ),
                Event::Answer {
                    approval_id,
                    approved,
                    reason,
                } => transcript.answer(&approval_id, approved, reason),
                Event::Output { tool_call_id, output } => transcript.output(&tool_call_id, output),
                Event::Failure {
                    tool_call_id,
                    error_text,
                } => transcript.fail(&tool_call_id, error_text),
                Event::Denied { tool_call_id } => transcript.deny(&tool_call_id),
                Event::Status { metadata } => vec![status(metadata)],
                Event::StepEnd => transcript.step_end(),
                Event::Wait { seconds } => vec![wait(Duration::from_secs(seconds))],
                Event::Error { error_text } => vec![error(error_text)],
                Event::Stop { reason } => {
                    let mut chunks = transcript.close_text();
                    chunks.push(abort(reason));
                    chunks
                }
                Event::End { metadata } => {
                    let mut chunks = transcript.close_text();
                    chunks.push(finish(metadata));
                    chunks
                }
            });
            states.push(transcript.parts.clone());
        }
        (chunks, states)
    }

    #[test]
    fn a_run_writes_each_case_s_chunks_and_message() {
        for (name, case) in cases() {
            let (chunks, states) = run(case.events);
            assert_eq!(chunks, case.chunks, "{name}");
            assert_eq!(states.last().unwrap(), &case.message.parts, "{name}");
        }
    }

    #[test]
    fn a_reader_of_the_row_reaches_the_same_parts_from_any_state() {
        for (name, case) in cases() {
            let (_, states) = run(case.events);
            let last = states.last().unwrap();
            for (cut, state) in states.iter().enumerate() {
                let (mut transcript, _) = Transcript::replay(state);
                assert_eq!(&transcript.parts, state, "{name}, replayed after event {cut}");
                transcript.advance(last);
                assert_eq!(&transcript.parts, last, "{name}, followed after event {cut}");
            }
        }
    }

    #[test]
    fn a_replay_of_a_step_with_two_proposals_gives_its_calls_before_its_proposals() {
        let call = |id: &str| Event::Call {
            tool_call_id: id.to_owned(),
            tool_name: "run-action".to_owned(),
            title: None,
            input: Map::new(),
        };
        let proposal = |id: &str| Event::Proposal {
            tool_call_id: id.to_owned(),
            approval_id: format!("approval-{id}"),
            proposal: Proposal::default(),
        };
        let start = Event::Start {
            message_id: "m1".to_owned(),
            metadata: ConversationMessageMetadata::default(),
        };
        let events = vec![
            start,
            Event::StepStart,
            call("a"),
            call("b"),
            proposal("a"),
            proposal("b"),
            Event::StepEnd,
        ];
        let (chunks, states) = run(events);
        let (mut transcript, mut replayed) = Transcript::replay(&states[5]);
        replayed.extend(transcript.step_end());
        assert_eq!(replayed, chunks[1..]);
    }

    #[test]
    fn a_replay_of_a_waiting_answer_gives_the_chunks_that_its_run_gave() {
        let (_, case) = cases()
            .into_iter()
            .find(|(name, _)| name == "runs-what-the-user-approved.json")
            .unwrap();
        let (_, states) = run(case.events);
        // After the proposal, the step's end and the answer to it.
        let (mut transcript, mut chunks) = Transcript::replay(&states[4]);
        chunks.extend(transcript.step_end());
        assert_eq!(chunks, case.chunks[1..8]);
    }
}
