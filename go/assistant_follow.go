package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"io"
	"net/http"
	"time"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/internal/assistantstream"
	"halogenhq.dev/halogen/schema"
)

// How often a stream of another process's run reads its row.
const followEvery = time.Second

// streamAnswer streams the answer answerID of the conversation: its message
// from its start, then the run as it goes on, from live, the run that the
// request started, which may have ended before the stream begins, or else
// from this process's run or the row. The AI SDK's UI message stream is data
// lines alone, where the framework's event stream names each event.
func (p *panel) streamAnswer(r *web.Request, conversation, answerID string, live *liveRun) *web.Response {
	return web.Stream(func(w io.Writer) error {
		var stream assistantstream.Chunker
		write := func(events []assistantstream.Event) error {
			for _, event := range events {
				chunks, err := stream.Chunks(event)
				if err != nil {
					return err
				}
				for _, chunk := range chunks {
					encoded, err := json.Marshal(chunk)
					if err != nil {
						return err
					}
					if _, err := fmt.Fprintf(w, "data: %s\n\n", encoded); err != nil {
						return err
					}
				}
			}

			return nil
		}
		if live == nil {
			liveRuns.Lock()
			live = liveRuns.runs[answerID]
			liveRuns.Unlock()
		}
		var err error
		if live != nil {
			err = followLive(r, live, write)
		} else {
			err = p.followRow(r, conversation, answerID, write)
		}
		if err != nil || r.Context().Err() != nil {
			return err
		}
		_, err = io.WriteString(w, "data: [DONE]\n\n")

		return err
	}).WithHeader("Content-Type", "text/event-stream").WithHeader("Cache-Control", "no-cache").
		WithHeader("x-vercel-ai-ui-message-stream", "v1")
}

func followLive(r *web.Request, live *liveRun, write func([]assistantstream.Event) error) error {
	sent := 0
	for {
		events, done, changed := live.since(sent)
		if err := write(events); err != nil {
			return err
		}
		sent += len(events)
		if done {
			return nil
		}
		select {
		case <-changed:
		case <-r.Context().Done():
			return r.Context().Err()
		}
	}
}

// followRow replays the answer's events from its row, then reads the row
// once a second until the run ends.
func (p *panel) followRow(r *web.Request, conversation, answerID string, write func([]assistantstream.Event) error) error {
	sent := 0
	for {
		message, found, err := p.ai.conversations.Message(r, conversation, answerID)
		if err != nil || !found {
			return err
		}
		var steps runSteps
		if len(message.Steps) > 0 {
			if err := json.Unmarshal(message.Steps, &steps); err != nil {
				return err
			}
		}
		if err := write(steps.Events[min(sent, len(steps.Events)):]); err != nil {
			return err
		}
		sent = len(steps.Events)
		if message.Status != string(schema.MessageStatusRunning) {
			return nil
		}
		select {
		case <-time.After(followEvery):
		case <-r.Context().Done():
			return r.Context().Err()
		}
	}
}

// showRun streams the run in progress, or answers 204 when nothing runs.
func (p *panel) showRun(r *web.Request) *web.Response {
	conversation, err := p.ownConversation(r)
	if err != nil {
		return web.Fail(err)
	}
	if conversation.Status != string(schema.MessageStatusRunning) || conversation.RunningMessageID == "" {
		return web.NoContent()
	}

	return p.streamAnswer(r, conversation.ID, conversation.RunningMessageID, nil)
}

// destroyRun stops the run in progress, whose answer keeps what it wrote.
func (p *panel) destroyRun(r *web.Request) *web.Response {
	conversation, err := p.ownConversation(r)
	if err != nil {
		return web.Fail(err)
	}
	if _, err := p.ai.conversations.Stop(r, conversation.ID); err != nil {
		return web.Fail(err)
	}

	return web.NoContent()
}

// showCall answers what the provider received of a tool call, its input and
// what the model read, while the row keeps them.
func (p *panel) showCall(r *web.Request) *web.Response {
	conversation, err := p.ownConversation(r)
	if err != nil {
		return web.Fail(err)
	}
	messages, err := p.ai.conversations.Messages(r, conversation.ID, shownMessages)
	if err != nil {
		return web.Fail(err)
	}
	called := r.PathValue("call")
	for _, message := range messages {
		var steps runSteps
		if len(message.Steps) == 0 || json.Unmarshal(message.Steps, &steps) != nil {
			continue
		}
		var record *schema.ToolCallRecord
		for _, sent := range steps.Messages {
			for _, part := range sent.Content {
				switch part := part.(type) {
				case assistant.ToolCall:
					if part.ID == called {
						record = &schema.ToolCallRecord{ToolName: part.Name, Input: map[string]jsontext.Value{}}
						_ = json.Unmarshal(part.Arguments, &record.Input)
					}
				case assistant.ToolResult:
					if part.ID == called && record != nil {
						record.Result = jsontext.Value(part.Output)
						if !record.Result.IsValid() {
							record.Result, _ = json.Marshal(part.Output)
						}

						return web.JSON(record)
					}
				}
			}
		}
	}

	return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
}
