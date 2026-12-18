// The AI SDK's UI message stream: each chunk a server-sent `data:` event, then `data: [DONE]`. Every stream starts
// with the answer's `start` and replays it from its row, so that a reader rebuilds the message on `start`, whichever
// request it follows.

use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use laravel::stream::{Stream, StreamExt, stream};
use laravel::task;
use laravel::time::ToSpan;
use tokio::sync::mpsc::UnboundedReceiver;

use super::conversation::{MessageState, metadata};
use super::steps::Steps;
use super::store::Conversations;
use super::transcript::{self, Transcript};
use crate::schema::{ConversationPart, MessageChunk};

/// The header that names the protocol to the AI SDK's readers.
const PROTOCOL: (&str, &str) = ("x-vercel-ai-ui-message-stream", "v1");

pub(crate) fn response(chunks: impl Stream<Item = MessageChunk> + Send + 'static) -> Response {
    let events = chunks.map(|chunk| Event::message(Json(chunk)));
    EventStream::new(events)
        .end_with(Event::message("[DONE]"))
        .with_header(PROTOCOL.0, PROTOCOL.1)
        .into_response()
}

/// The chunks that a run sends to the request that started it.
pub(crate) fn of_run(mut chunks: UnboundedReceiver<MessageChunk>) -> impl Stream<Item = MessageChunk> + Send {
    stream! {
        while let Some(chunk) = chunks.recv().await {
            yield chunk;
        }
    }
}

/// The answer `message` of the conversation as its row holds it, then as the row changes, once a second,
/// until its run ends: what a request reads that didn't start the run, on any server.
pub(crate) fn follow<U: Send + Sync + 'static>(
    store: Conversations<U>,
    conversation: String,
    message: String,
    stopped: String,
) -> impl Stream<Item = MessageChunk> + Send {
    stream! {
        let mut transcript: Option<Transcript> = None;
        loop {
            let row = match store.message(&conversation, &message).await {
                Ok(Some(row)) => row,
                Ok(None) => break,
                Err(error) => {
                    laravel::report(error);
                    break;
                }
            };
            let state = MessageState::of(&row);
            let parts: Vec<ConversationPart> = serde_json::from_value(row.parts.clone()).unwrap_or_default();
            let chunks = match &mut transcript {
                None => {
                    let (replayed, mut chunks) = Transcript::replay(&parts);
                    chunks.insert(
                        0,
                        transcript::start(&row.id, metadata(&conversation, &row.created_at, Vec::new(), MessageState::Running)),
                    );
                    transcript = Some(replayed);
                    chunks
                }
                Some(transcript) => transcript.advance(&parts),
            };
            for chunk in chunks {
                yield chunk;
            }
            if state != MessageState::Running {
                let Some(transcript) = &mut transcript else {
                    break;
                };
                let steps = Steps::read(&row.steps);
                let closing = metadata(&conversation, &row.created_at, Vec::new(), state);
                for chunk in ending(transcript, state, steps.error, &stopped, closing) {
                    yield chunk;
                }
                break;
            }
            task::sleep(1.seconds()).await;
        }
    }
}

// How a reader of the row closes an answer whose run ended: as the run closes it.
fn ending(
    transcript: &mut Transcript,
    state: MessageState,
    error: Option<String>,
    stopped: &str,
    metadata: crate::schema::ConversationMessageMetadata,
) -> Vec<MessageChunk> {
    let mut chunks = Vec::new();
    match state {
        MessageState::Failed => {
            chunks.extend(transcript.step_end());
            chunks.push(transcript::status(metadata.clone()));
            if let Some(error) = error {
                chunks.push(transcript::error(error));
            }
        }
        MessageState::Stopped => {
            chunks.extend(transcript.close_text());
            chunks.push(transcript::abort(Some(stopped.to_owned())));
        }
        MessageState::Interrupted => {
            chunks.extend(transcript.close_text());
            chunks.push(transcript::status(metadata.clone()));
        }
        MessageState::Running | MessageState::Completed | MessageState::AwaitingApproval => {
            chunks.extend(transcript.step_end());
        }
    }
    chunks.push(transcript::finish(metadata));
    chunks
}
