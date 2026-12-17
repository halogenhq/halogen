package halogentest

import (
	"bufio"
	"context"
	"encoding/json/v2"
	"fmt"
	"iter"
	"net/http"
	"slices"
	"strings"
	"sync"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/internal/providers"
	"halogenhq.dev/halogen/schema"
)

// A Reply is one step of a fake assistant's provider: text, or a tool call.
type Reply struct {
	text string
	call *assistant.ToolCall
}

// TextReply is a step that answers text, and ends the run.
func TextReply(text string) Reply { return Reply{text: text} }

// CallReply is a step that calls tool with input, which marshals as the
// call's arguments.
func CallReply(tool string, input any) Reply {
	arguments, err := json.Marshal(input)
	if err != nil {
		panic(fmt.Sprintf("halogentest: the arguments of %s: %v", tool, err))
	}

	return Reply{call: &assistant.ToolCall{Name: tool, Arguments: arguments}}
}

// AssistantFake is the provider that a test scripts in place of the panel's,
// so that no request leaves the test. Each step answers the next reply, and a
// step without one fails the test.
type AssistantFake struct {
	t       testing.TB
	mu      sync.Mutex
	replies []Reply
	sent    []assistant.StepRequest
}

var fakeAssistants sync.Map

// FakeAssistant makes the panels of client's application answer with a
// fake provider, for the assistants that NewAssistant opens on client:
//
//	provider := halogentest.FakeAssistant(t, client).Script(
//		halogentest.CallReply("list-records", map[string]any{"resource": "posts"}),
//		halogentest.TextReply("Four posts wait for review."),
//	)
func FakeAssistant(t testing.TB, client *laraveltest.Client) *AssistantFake {
	t.Helper()
	fake := &AssistantFake{t: t}
	fakeAssistants.Store(client, fake)
	t.Cleanup(func() { fakeAssistants.Delete(client) })

	return fake
}

// Script adds replies, which the steps answer in order.
func (f *AssistantFake) Script(replies ...Reply) *AssistantFake {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.replies = append(f.replies, replies...)

	return f
}

// StreamStep answers the step with the next reply.
func (f *AssistantFake) StreamStep(_ context.Context, request assistant.StepRequest) iter.Seq2[assistant.StepEvent, error] {
	return func(yield func(assistant.StepEvent, error) bool) {
		f.mu.Lock()
		f.sent = append(f.sent, request)
		if len(f.replies) == 0 {
			f.mu.Unlock()
			f.t.Errorf("halogentest: the assistant called its provider for step %d, which the script has no reply for", len(f.sent))
			yield(nil, fmt.Errorf("halogentest: no scripted reply"))

			return
		}
		reply := f.replies[0]
		f.replies = f.replies[1:]
		step := len(f.sent)
		f.mu.Unlock()
		if reply.call != nil {
			call := *reply.call
			call.ID = fmt.Sprintf("call-%d", step)
			if yield(call, nil) {
				yield(assistant.StepResponse{ToolCalls: []assistant.ToolCall{call}, FinishReason: assistant.FinishReasonToolCalls}, nil)
			}

			return
		}
		if yield(assistant.TextDelta{Delta: reply.text}, nil) {
			yield(assistant.StepResponse{Text: reply.text, FinishReason: assistant.FinishReasonStop}, nil)
		}
	}
}

// AssertSent fails the test unless a step sent to the provider satisfies
// match.
func (f *AssistantFake) AssertSent(match func(step assistant.StepRequest) bool) {
	f.t.Helper()
	f.mu.Lock()
	defer f.mu.Unlock()
	if !slices.ContainsFunc(f.sent, match) {
		f.t.Errorf("halogentest: none of the %d steps sent to the provider matches", len(f.sent))
	}
}

// AssertNotPrompted fails the test if any step reached the provider.
func (f *AssistantFake) AssertNotPrompted() {
	f.t.Helper()
	f.mu.Lock()
	defer f.mu.Unlock()
	if len(f.sent) > 0 {
		f.t.Errorf("halogentest: %d steps reached the provider", len(f.sent))
	}
}

// StepContains reports whether text is anywhere in what step sends: its
// instructions, its messages or its tools.
func StepContains(step assistant.StepRequest, text string) bool {
	encoded, err := json.Marshal(step)

	return err == nil && strings.Contains(string(encoded), text)
}

// Assistant is the panel's assistant as one user talks with it, in one
// conversation.
type Assistant struct {
	t            testing.TB
	client       *laraveltest.Client
	root         string
	conversation string
	shared       []schema.SharedContext
}

// NewAssistant opens the assistant of the panel or tenant at path, such as
// /admin/forge, as user past any second factor, with the fake provider of
// client, if a test made one.
func NewAssistant[U auth.Authenticatable](t testing.TB, client *laraveltest.Client, path string, user *U) *Assistant {
	t.Helper()
	acting := client.WithContext(func(ctx context.Context) context.Context { return WithMultiFactorChallengePassed(ctx, user) })
	if fake, ok := fakeAssistants.Load(client); ok {
		acting = acting.WithContext(func(ctx context.Context) context.Context {
			return providers.WithFake(ctx, fake.(*AssistantFake))
		})
	}

	return &Assistant{t: t, client: acting, root: strings.TrimSuffix(path, "/") + "/assistant/conversations"}
}

// Share shares context with the next message, as its chips do:
//
//	staff.Share(schema.SharedContext{Record: &schema.SharedRecord{Resource: "posts", Key: schema.IntKey(12)}}).Send("Sum this up")
func (a *Assistant) Share(context ...schema.SharedContext) *Assistant {
	a.shared = append(a.shared, context...)

	return a
}

// Send sends text with what Share shared, in a new conversation for the
// first message, and reads the answer's stream to its end.
func (a *Assistant) Send(text string) *AssistantAnswer {
	a.t.Helper()
	path := a.root
	if a.conversation != "" {
		path += "/" + a.conversation + "/messages"
	}
	body := map[string]any{"text": text}
	if len(a.shared) > 0 {
		body["context"], a.shared = a.shared, nil
	}

	return a.read(a.client.PostJSON(path, body))
}

// Approve approves every proposal that answer waits on, and reads the
// stream of the run that goes on.
func (a *Assistant) Approve(answer *AssistantAnswer) *AssistantAnswer {
	a.t.Helper()

	return a.answer(answer, true, "")
}

// Decline declines every proposal that answer waits on, with reason, and
// reads the stream of the run that goes on.
func (a *Assistant) Decline(answer *AssistantAnswer, reason string) *AssistantAnswer {
	a.t.Helper()

	return a.answer(answer, false, reason)
}

// Stop stops the conversation's run.
func (a *Assistant) Stop() {
	a.t.Helper()
	a.client.DeleteJSON(a.root+"/"+a.conversation+"/run", nil).AssertStatus(http.StatusNoContent)
}

// Follow reads the stream of the run in progress, as after a lost
// connection.
func (a *Assistant) Follow() *AssistantAnswer {
	a.t.Helper()

	return a.read(a.client.Get(a.root + "/" + a.conversation + "/run"))
}

func (a *Assistant) answer(answer *AssistantAnswer, approved bool, reason string) *AssistantAnswer {
	var answers []map[string]any
	for _, part := range answer.Message.Parts {
		if tool := part.Tool; tool != nil && tool.Approval != nil && tool.State == schema.ToolCallStateApprovalRequested {
			given := map[string]any{"id": tool.Approval.ID, "approved": approved}
			if reason != "" {
				given["reason"] = reason
			}
			answers = append(answers, given)
		}
	}

	return a.read(a.client.PostJSON(a.root+"/"+a.conversation+"/approvals", map[string]any{"answers": answers}))
}

// read builds the answer's message from the stream's chunks, as a reader of
// the AI SDK's UI message stream does.
func (a *Assistant) read(res *webtest.Response) *AssistantAnswer {
	a.t.Helper()
	answer := &AssistantAnswer{t: a.t, Status: res.Status}
	lines := bufio.NewScanner(strings.NewReader(res.Body))
	lines.Buffer(nil, 1<<20)
	for lines.Scan() {
		data, ok := strings.CutPrefix(lines.Text(), "data: ")
		if !ok || data == "[DONE]" {
			continue
		}
		var chunk schema.MessageChunk
		if err := json.Unmarshal([]byte(data), &chunk); err != nil {
			a.t.Fatalf("halogentest: a chunk of the stream: %v", err)
		}
		answer.apply(chunk)
	}
	if answer.Message.Metadata.ConversationID != "" {
		a.conversation = answer.Message.Metadata.ConversationID
	}

	return answer
}

// AssistantAnswer is an answer of the assistant, as its stream built it.
type AssistantAnswer struct {
	t       testing.TB
	Status  int
	Message schema.ConversationMessage
	texts   map[string]int
}

func (a *AssistantAnswer) apply(chunk schema.MessageChunk) {
	tool := func(id string) *schema.ToolMessagePart {
		for _, part := range a.Message.Parts {
			if part.Tool != nil && part.Tool.ToolCallID == id {
				return part.Tool
			}
		}

		return &schema.ToolMessagePart{}
	}
	switch {
	case chunk.Start != nil:
		a.Message = schema.ConversationMessage{ID: chunk.Start.MessageID, Metadata: chunk.Start.MessageMetadata, Role: schema.MessageRoleAssistant}
		a.texts = map[string]int{}
	case chunk.TextStart != nil:
		a.texts[chunk.TextStart.ID] = len(a.Message.Parts)
		a.Message.Parts = append(a.Message.Parts, schema.ConversationPart{Text: &schema.TextMessagePart{}})
	case chunk.TextDelta != nil:
		a.Message.Parts[a.texts[chunk.TextDelta.ID]].Text.Text += chunk.TextDelta.Delta
	case chunk.ToolInputAvailable != nil:
		call := chunk.ToolInputAvailable
		a.Message.Parts = append(a.Message.Parts, schema.ConversationPart{Tool: &schema.ToolMessagePart{
			ToolCallID: call.ToolCallID, ToolName: call.ToolName, Input: call.Input, Title: call.Title, State: schema.ToolCallStateInputAvailable,
		}})
	case chunk.ToolApprovalRequest != nil:
		asked := chunk.ToolApprovalRequest
		part := tool(asked.ToolCallID)
		part.State, part.Approval = schema.ToolCallStateApprovalRequested, &schema.ToolApproval{ID: asked.ApprovalID, Descriptor: &asked.ApprovalDescriptor}
	case chunk.ToolOutputAvailable != nil:
		part := tool(chunk.ToolOutputAvailable.ToolCallID)
		part.State, part.Output = schema.ToolCallStateOutputAvailable, &chunk.ToolOutputAvailable.Output
	case chunk.ToolOutputError != nil:
		part := tool(chunk.ToolOutputError.ToolCallID)
		part.State, part.ErrorText = schema.ToolCallStateOutputError, &chunk.ToolOutputError.ErrorText
	case chunk.ToolOutputDenied != nil:
		tool(chunk.ToolOutputDenied.ToolCallID).State = schema.ToolCallStateOutputDenied
	case chunk.MessageMetadata != nil:
		a.Message.Metadata = chunk.MessageMetadata.MessageMetadata
	case chunk.Finish != nil:
		a.Message.Metadata = chunk.Finish.MessageMetadata
	}
}

// Text is the answer's text, its parts joined.
func (a *AssistantAnswer) Text() string {
	var text strings.Builder
	for _, part := range a.Message.Parts {
		if part.Text != nil {
			text.WriteString(part.Text.Text)
		}
	}

	return text.String()
}

// AssertText fails the test unless the answer's text is text.
func (a *AssistantAnswer) AssertText(text string) *AssistantAnswer {
	a.t.Helper()
	if got := a.Text(); got != text {
		a.t.Errorf("halogentest: the assistant answered %q, not %q", got, text)
	}

	return a
}

// AssertToolCalled fails the test unless the answer called tool.
func (a *AssistantAnswer) AssertToolCalled(tool string) *AssistantAnswer {
	a.t.Helper()
	if a.part(tool) == nil {
		a.t.Errorf("halogentest: the assistant didn't call %s", tool)
	}

	return a
}

// AssertToolError fails the test unless the answer's call of tool failed.
func (a *AssistantAnswer) AssertToolError(tool string) *AssistantAnswer {
	a.t.Helper()
	if part := a.part(tool); part == nil || part.State != schema.ToolCallStateOutputError {
		a.t.Errorf("halogentest: the assistant's call of %s didn't fail", tool)
	}

	return a
}

// AssertProposed fails the test unless the answer waits for the user's
// approval of a call of tool, whose proposal names each of words.
func (a *AssistantAnswer) AssertProposed(tool string, words ...string) *AssistantAnswer {
	a.t.Helper()
	part := a.part(tool)
	if part == nil || part.State != schema.ToolCallStateApprovalRequested || part.Approval == nil || part.Approval.Descriptor == nil {
		a.t.Errorf("halogentest: the assistant proposed no call of %s", tool)

		return a
	}
	described, _ := json.Marshal(part.Approval.Descriptor)
	for _, word := range words {
		if !strings.Contains(string(described), word) {
			a.t.Errorf("halogentest: the proposal of %s doesn't name %q: %s", tool, word, described)
		}
	}

	return a
}

// AssertNothingProposed fails the test if the answer waits for an approval.
func (a *AssistantAnswer) AssertNothingProposed() *AssistantAnswer {
	a.t.Helper()
	for _, part := range a.Message.Parts {
		if part.Tool != nil && part.Tool.State == schema.ToolCallStateApprovalRequested {
			a.t.Errorf("halogentest: the assistant proposed a call of %s", part.Tool.ToolName)
		}
	}

	return a
}

func (a *AssistantAnswer) part(tool string) *schema.ToolMessagePart {
	for _, part := range slices.Backward(a.Message.Parts) {
		if part.Tool != nil && part.Tool.ToolName == tool {
			return part.Tool
		}
	}

	return nil
}
