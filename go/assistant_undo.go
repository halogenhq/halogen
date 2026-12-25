package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/inertia"
	"go.laravel.com/str"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/internal/turn"
	"halogenhq.dev/halogen/schema"
)

// undoOrigin is the assistant's call whose run an undo undoes. The server keeps it with the undo, so that no browser
// names one. The question that the answer answers keeps what became of the call, since the answer's own row is
// rewritten whole while its run goes on.
type undoOrigin struct {
	Conversation string `json:"conversation"`
	Question     string `json:"question"`
	Call         string `json:"call"`
}

type undoOriginKey struct{}

func withUndoOrigin(r *web.Request, origin undoOrigin) *web.Request {
	return r.WithContext(context.WithValue(r.Context(), undoOriginKey{}, origin))
}

func undoOriginOf(ctx context.Context) undoOrigin {
	origin, _ := ctx.Value(undoOriginKey{}).(undoOrigin)

	return origin
}

// How long an undo waits for another of the same message, and how long it holds the message.
const (
	markWait = 10 * time.Second
	markLock = time.Minute
)

// marking runs undo while no other undo marks a call of the same answer, until its transaction ended.
func marking(ctx context.Context, origin undoOrigin, undo func(ctx context.Context) error) error {
	if origin.Call == "" {
		return undo(ctx)
	}

	return turn.Run(ctx, "halogen.assistant.undone:"+origin.Question, markLock, markWait, undo)
}

// markUndone keeps what an undo did with the run of the assistant's call that it came from, for the signed-in user's
// own conversation, and nothing once that is gone.
func (p *panel) markUndone(r *web.Request, ctx context.Context, origin undoOrigin, undone schema.UndoneRun) (bool, error) {
	store := p.ai.conversations
	if origin.Call == "" || store == nil {
		return false, nil
	}
	conversation, found, err := store.Find(ctx, auth.ID(r), p.conversationPlace(r), origin.Conversation)
	if err != nil || !found {
		return false, err
	}
	question, found, err := store.Message(ctx, conversation.ID, origin.Question)
	if err != nil || !found {
		return false, err
	}
	steps, err := stepsOf(question)
	if err != nil {
		return false, err
	}
	if steps.Undone == nil {
		steps.Undone = map[string]schema.UndoneRun{}
	}
	steps.Undone[origin.Call] = undone
	encoded, err := json.Marshal(steps, json.Deterministic(true))
	if err != nil {
		return false, err
	}

	return true, store.ReplaceSteps(ctx, question.ID, question.Status, encoded)
}

func flashUndone(r *web.Request, origin undoOrigin, undone schema.UndoneRun) {
	inertia.Flash(r, "undone", schema.UndoneCall{ConversationID: origin.Conversation, ToolCallID: origin.Call, Undone: undone})
}

func stepsOf(message assistant.StoredMessage) (runSteps, error) {
	var steps runSteps
	if len(message.Steps) == 0 {
		return steps, nil
	}

	return steps, json.Unmarshal(message.Steps, &steps)
}

// pendingReversal is the undo of a run that names the action which reverses it, for the assistant's call alone: the
// action runs at its own address, and this says which call its run undoes.
type pendingReversal struct {
	Owner    string
	Resource string
	Key      string
	Action   string
	Origin   undoOrigin
}

// The parameter of a reversing action's address that names its pendingReversal.
const undoesParam = "undoes"

func (pg *resourcePages) undoPlace(r *web.Request) string {
	return pg.panel.base(r) + "/" + pg.resource.Labels().Slug
}

func (pg *resourcePages) keepReversal(r *web.Request, key, action, location string) (string, error) {
	origin := undoOriginOf(r)
	if origin.Call == "" {
		return location, nil
	}
	token := str.Random(40)
	pending := pendingReversal{Owner: auth.ID(r), Resource: pg.undoPlace(r), Key: key, Action: action, Origin: origin}

	return location + "?" + undoesParam + "=" + token, cache.Put(r, "halogen.undo.reversal:"+token, pending, undoLifetime)
}

// reversed marks the assistant's call that the run of action on key undid. The run stays whatever becomes of the mark.
func (pg *resourcePages) reversed(r *web.Request, key, action string) {
	token := r.URL.Query().Get(undoesParam)
	if token == "" {
		return
	}
	name := "halogen.undo.reversal:" + token
	pending, ok, err := cache.Get[pendingReversal](r, name)
	if err == nil && ok && pending.Owner == auth.ID(r) && pending.Resource == pg.undoPlace(r) && pending.Key == key && pending.Action == action {
		undone := schema.UndoneRun{Restored: 1}
		err = marking(r, pending.Origin, func(ctx context.Context) error {
			if err := claimOnce(ctx, name, undoLifetime); err != nil {
				if web.StatusOf(err) == http.StatusNotFound {
					return nil
				}
				return err
			}
			marked, err := pg.panel.markUndone(r, ctx, pending.Origin, undone)
			if marked && err == nil {
				flashUndone(r, pending.Origin, undone)
			}
			return err
		})
	}
	if err != nil {
		r.Report(err)
	}
}

// settleUndos gives the calls of an answer what the user's undos did with them, which the question before it keeps, and
// takes the offers away that were used or that lapsed.
func settleUndos(parts []schema.ConversationPart, undone map[string]schema.UndoneRun, now time.Time) {
	for _, part := range parts {
		if part.Tool == nil || part.Tool.Output == nil || part.Tool.Output.Summary == nil {
			continue
		}
		summary := part.Tool.Output.Summary
		if run, ok := undone[part.Tool.ToolCallID]; ok {
			summary.Undone = &run
		}
		// A run of an earlier release says nothing of its undo, whose action has this name.
		offered := "undo"
		if summary.Undo != nil {
			expires, err := time.Parse(time.RFC3339, summary.Undo.ExpiresAt)
			if summary.Undone == nil && err == nil && now.Before(expires) {
				continue
			}
			offered = summary.Undo.Action
		}
		summary.Undo = nil
		if summary.Notification == nil {
			continue
		}
		summary.Notification.Actions = slices.DeleteFunc(summary.Notification.Actions, func(action schema.Action) bool { return action.Name == offered })
		if len(summary.Notification.Actions) == 0 {
			summary.Notification = nil
		}
	}
}

// undoneCall is how the model reads a call that the user undid.
type undoneCall struct {
	Tool     string         `json:"tool"`
	Resource jsontext.Value `json:"resource,omitzero"`
	Action   jsontext.Value `json:"action,omitzero"`
	Key      jsontext.Value `json:"key,omitzero"`
	Restored int            `json:"restored"`
	Kept     int            `json:"kept"`
	Refused  int            `json:"refused"`
}

const undoneNote = "The user undid these calls after they ran: %s. Each `restored` record has the values that it had before the call, " +
	"a `kept` one changed since and a `refused` one couldn't be put back, so both keep what the call left. Read a record again before you say what it holds."

// noteUndone keeps with the message that opened starts what the user undid since the messages before it, which the
// provider reads with it from then on. An earlier call keeps the result that the model read.
func (p *panel) noteUndone(ctx context.Context, opened assistant.Opened) error {
	stored, err := p.ai.conversations.Messages(ctx, opened.ConversationID, sentMessages)
	if err != nil {
		return err
	}
	var steps runSteps
	told := map[string]bool{}
	undone := map[string]schema.UndoneRun{}
	var calls []undoneCall
	for _, message := range stored {
		switch message.Role {
		case string(schema.MessageRoleUser):
			asked, err := stepsOf(message)
			if err != nil {
				return err
			}
			undone = asked.Undone
			for _, call := range asked.Told {
				told[call] = true
			}
		case string(schema.MessageRoleAssistant):
			if len(undone) == 0 {
				continue
			}
			var parts []schema.ConversationPart
			if err := json.Unmarshal(message.Parts, &parts); err != nil {
				return err
			}
			for _, part := range parts {
				if part.Tool == nil {
					continue
				}
				run, ok := undone[part.Tool.ToolCallID]
				if !ok || run.Restored == 0 {
					continue
				}
				steps.Told = append(steps.Told, part.Tool.ToolCallID)
				calls = append(calls, readUndone(*part.Tool, run))
			}
		}
	}
	for i := len(calls) - 1; i >= 0; i-- {
		if told[steps.Told[i]] {
			calls, steps.Told = slices.Delete(calls, i, i+1), slices.Delete(steps.Told, i, i+1)
		}
	}
	if len(calls) == 0 {
		return nil
	}
	encoded, err := json.Marshal(calls, jsontext.EscapeForHTML(true))
	if err != nil {
		return err
	}
	steps.Note = fmt.Sprintf(undoneNote, encoded)
	kept, err := json.Marshal(steps)
	if err != nil {
		return err
	}

	return p.ai.conversations.ReplaceSteps(ctx, opened.MessageID, string(schema.MessageStatusCompleted), kept)
}

func readUndone(call schema.ToolMessagePart, run schema.UndoneRun) undoneCall {
	read := undoneCall{Tool: call.ToolName, Resource: call.Input["resource"], Action: call.Input["action"], Restored: run.Restored, Kept: run.Kept, Refused: run.Refused}
	var keys []jsontext.Value
	if json.Unmarshal(call.Input["keys"], &keys) == nil && len(keys) == 1 {
		read.Key = keys[0]
	}

	return read
}

// withNote is the user's words as the provider reads them, with what the panel says beside them.
func withNote(text, note string) string {
	if note == "" {
		return text
	}

	return text + "\n\n<context>\n" + note + "\n</context>"
}

// offersUntil is when an undo offered now ends.
func offersUntil(ctx context.Context) time.Time { return date.Now(ctx).Add(undoLifetime) }
