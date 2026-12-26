package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"io"
	"net/http"
	"slices"

	"go.laravel.com/date"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/internal/assistantstream"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// storeApprovals answers the proposals that the conversation's last answer
// waits for, each by its ID, and streams the run that goes on. The calls are
// read from the row, by their owner, so a body that brings arguments is
// refused, and an approval counts once.
func (p *panel) storeApprovals(r *web.Request) *web.Response {
	conversation, err := p.ownConversation(r)
	if err != nil {
		return web.Fail(err)
	}
	body, err := io.ReadAll(r.Body)
	if err != nil {
		return web.Fail(err)
	}
	written, err := readBody[schema.ApprovalsWrite](body, "answers")
	if err != nil {
		return web.Fail(err)
	}
	if !eachAnswers(body) {
		return web.Invalid("body", "Each answer takes its proposal's `id` and `approved`.")
	}
	if len(written.Answers) == 0 {
		return web.Invalid("answers", p.trans(r, "assistant.errors.answers", nil))
	}
	messages, err := p.ai.conversations.Messages(r, conversation.ID, sentMessages)
	if err != nil {
		return web.Fail(err)
	}
	waiting := -1
	for i, message := range messages {
		if message.Status == string(schema.MessageStatusAwaitingApproval) {
			waiting = i
		}
	}
	if waiting < 0 {
		return web.Fail(web.Errorf(http.StatusConflict, "Conflict"))
	}
	stored := messages[waiting]
	var steps runSteps
	if err := json.Unmarshal(stored.Steps, &steps); err != nil {
		return web.Fail(err)
	}
	seen := map[string]bool{}
	for _, answered := range written.Answers {
		if !slices.ContainsFunc(steps.Proposals, func(proposal frozenProposal) bool { return proposal.ID == answered.ID }) {
			return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
		}
		if seen[answered.ID] {
			return web.Invalid("answers", p.trans(r, "assistant.errors.answers", nil))
		}
		seen[answered.ID] = true
	}
	if len(seen) != len(steps.Proposals) {
		return web.Invalid("answers", p.trans(r, "assistant.errors.answers", nil))
	}
	provider, err := p.providerFor(r)
	if err != nil {
		return web.Fail(err)
	}
	resumed, err := p.ai.conversations.Resume(r, conversation.ID, stored)
	switch {
	case err != nil:
		return web.Fail(err)
	case !resumed:
		return web.Fail(web.Errorf(http.StatusConflict, "Conflict"))
	}
	history, err := p.history(r, conversation.ID, stored.ID)
	if err != nil {
		return web.Fail(err)
	}
	steps.Shared = p.openedContext(steps.Shared)
	x := &run{panel: p, provider: provider, conversation: conversation.ID, answerID: stored.ID, position: stored.Position, history: history, steps: steps}
	if waiting > 0 {
		x.question = messages[waiting-1].ID
	}
	x.spent = assistant.Usage{InputTokens: stored.InputTokens, OutputTokens: stored.OutputTokens}
	x.begin()
	// The answer goes on from its last step, as one message whose start says that it runs.
	x.steps.Events = slices.DeleteFunc(x.steps.Events, func(event assistantstream.Event) bool { return event.Event == "end" })
	for _, event := range x.steps.Events {
		_ = x.built.Apply(event)
		x.live.publish(event, false)
	}
	r.Background(func(ctx context.Context) error { return x.work(r.WithContext(ctx), written.Answers) })

	return p.streamAnswer(r, conversation.ID, stored.ID, x.live)
}

// answer runs each approved proposal, with every gate again, and tells the
// model of each declined one. An approved proposal that lapsed runs nothing,
// and fails.
func (x *run) answer(answers []schema.ApprovalAnswer) {
	results := map[string]assistant.ToolResult{}
	for _, proposal := range x.steps.Proposals {
		var given *schema.ApprovalAnswer
		for i := range answers {
			if answers[i].ID == proposal.ID {
				given = &answers[i]
			}
		}
		approved := given != nil && given.Approved
		var reason *string
		if given != nil {
			reason = given.Reason
		}
		x.emit(assistantstream.Event{Event: "answer", ApprovalID: proposal.ID, Approved: approved, Reason: optional.Value(reason)})
		call := assistant.ToolCall{ID: proposal.ToolCallID, Name: proposal.Tool, Arguments: proposal.Arguments}
		tool, found := assistantTool(proposal.Tool)
		if !approved || !found {
			x.emit(assistantstream.Event{Event: "denied", ToolCallID: proposal.ToolCallID})
			output, _ := json.Marshal(declined{Error: "declined", Message: "The user declined this call, so nothing ran.", Reason: reason})
			results[proposal.ToolCallID] = assistant.ToolResult{ID: call.ID, Name: call.Name, Output: string(output), Denied: true}
			continue
		}
		if !date.Now(x.r).Before(proposal.ExpiresAt) {
			refusal := newToolError("expired", "%s", x.panel.trans(x.r, "assistant.errors.lapsed", nil))
			if result, ok := x.refused(call, refusal).(assistant.ToolResult); ok {
				results[proposal.ToolCallID] = result
			}
			continue
		}
		running := x.r
		if x.question != "" {
			running = withUndoOrigin(x.r, undoOrigin{Conversation: x.conversation, Question: x.question, Call: proposal.ToolCallID})
		}
		reply, err := x.toolbox().call(running, tool, proposal.Arguments, func(*web.Request) (bool, error) { return true, nil })
		if result, ok := x.replied(call, reply, err).(assistant.ToolResult); ok {
			results[proposal.ToolCallID] = result
		}
	}
	x.steps.answered(results)
}

// answered puts the results of the proposals in place of what the last tool message told the model of them, and lets
// no proposal wait.
func (s *runSteps) answered(results map[string]assistant.ToolResult) {
	s.Proposals = nil
	for i := len(s.Messages) - 1; i >= 0; i-- {
		message := s.Messages[i]
		if message.Role != assistant.RoleTool {
			continue
		}
		for j, part := range message.Content {
			if result, ok := part.(assistant.ToolResult); ok {
				if answered, ok := results[result.ID]; ok {
					message.Content[j] = answered
				}
			}
		}

		break
	}
}

// declineWaiting is an answer whose proposals wait, once the user wrote again instead of answering them: each one
// declined, which the model reads with the next message, and the answer completed.
func declineWaiting(stored assistant.StoredMessage) (assistant.Written, error) {
	var steps runSteps
	if err := json.Unmarshal(stored.Steps, &steps); err != nil {
		return assistant.Written{}, err
	}
	steps.Events = slices.DeleteFunc(steps.Events, func(event assistantstream.Event) bool { return event.Event == "end" })
	var built assistantstream.Answer
	for _, event := range steps.Events {
		if err := built.Apply(event); err != nil {
			return assistant.Written{}, err
		}
	}
	happened := func(event assistantstream.Event) {
		steps.Events = append(steps.Events, event)
		_ = built.Apply(event)
	}
	output, err := json.Marshal(map[string]string{"error": "declined", "message": "The user sent a message instead of approving this call, so nothing ran."})
	if err != nil {
		return assistant.Written{}, err
	}
	results := map[string]assistant.ToolResult{}
	for _, proposal := range steps.Proposals {
		happened(assistantstream.Event{Event: "answer", ApprovalID: proposal.ID})
		happened(assistantstream.Event{Event: "denied", ToolCallID: proposal.ToolCallID})
		results[proposal.ToolCallID] = assistant.ToolResult{ID: proposal.ToolCallID, Name: proposal.Tool, Output: string(output), Denied: true}
	}
	steps.answered(results)
	for i := range steps.Messages {
		steps.Messages[i].ReplayBlocks = nil
	}
	metadata := built.Message.Metadata
	metadata.Status = schema.MessageStatusCompleted
	happened(assistantstream.Event{Event: "end", Metadata: &metadata})
	parts, err := json.Marshal(built.Message.Parts)
	if err != nil {
		return assistant.Written{}, err
	}
	encoded, err := json.Marshal(steps)

	return assistant.Written{Parts: parts, Steps: encoded, InputTokens: stored.InputTokens, OutputTokens: stored.OutputTokens}, err
}

// declined is what the model reads of a call that the user declined, with what they said.
type declined struct {
	Error   string  `json:"error"`
	Message string  `json:"message"`
	Reason  *string `json:"reason"`
}

// eachAnswers is whether each of the body's answers names its proposal and says whether the user approved it.
func eachAnswers(body []byte) bool {
	var named struct {
		Answers []map[string]jsontext.Value `json:"answers"`
	}
	if json.Unmarshal(body, &named) != nil {
		return false
	}

	return !slices.ContainsFunc(named.Answers, func(answer map[string]jsontext.Value) bool {
		return answer["id"] == nil || answer["approved"] == nil
	})
}
