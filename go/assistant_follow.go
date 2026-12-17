package halogen

import (
	"encoding/json/v2"
	"net/http"
	"time"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// How often a stream of another process's run reads its row.
const followEvery = time.Second

// streamAnswer streams the answer answerID of the conversation: its message
// from its start, then the run as it goes on, from this process when the run
// is its own, and else from the row.
func (p *panel) streamAnswer(r *web.Request, conversation, answerID string) *web.Response {
	return web.EventStream{
		End: &web.Event{Data: "[DONE]"},
		Stream: func(send func(web.Event) error) error {
			var stream chunker
			write := func(events []runEvent) error {
				for _, event := range events {
					chunks, err := stream.chunks(event)
					if err != nil {
						return err
					}
					for _, chunk := range chunks {
						encoded, err := json.Marshal(chunk)
						if err != nil {
							return err
						}
						if err := send(web.Event{Data: string(encoded)}); err != nil {
							return err
						}
					}
				}

				return nil
			}
			liveRuns.Lock()
			live := liveRuns.runs[answerID]
			liveRuns.Unlock()
			if live != nil {
				return followLive(r, live, write)
			}

			return p.followRow(r, conversation, answerID, write)
		},
	}.Response().WithHeader("x-vercel-ai-ui-message-stream", "v1")
}

func followLive(r *web.Request, live *liveRun, write func([]runEvent) error) error {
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
func (p *panel) followRow(r *web.Request, conversation, answerID string, write func([]runEvent) error) error {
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

	return p.streamAnswer(r, conversation.ID, conversation.RunningMessageID)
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

// showCall answers what the provider received of a tool call, while the row
// keeps it.
func (p *panel) showCall(r *web.Request) *web.Response {
	conversation, err := p.ownConversation(r)
	if err != nil {
		return web.Fail(err)
	}
	messages, err := p.ai.conversations.Messages(r, conversation.ID)
	if err != nil {
		return web.Fail(err)
	}
	for _, message := range messages {
		var steps runSteps
		if len(message.Steps) == 0 || json.Unmarshal(message.Steps, &steps) != nil {
			continue
		}
		if call, ok := steps.Calls[r.PathValue("call")]; ok {
			return web.JSON(call)
		}
	}

	return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
}
