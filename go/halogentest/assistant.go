package halogentest

import (
	"bufio"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"iter"
	"net/http"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/internal/providers"
	"halogenhq.dev/halogen/schema"
)

// A Reply is the fake provider's answer to one step: its words, its calls,
// or its failure.
type Reply struct {
	text    string
	calls   []Call
	usage   assistant.Usage
	held    bool
	failure string
	status  int
	wait    time.Duration
	during  func()
	cut     bool
}

// A Call is a call of the tool named Tool, such as run-action, whose Input
// marshals as its arguments.
type Call struct {
	Tool  string
	Input any
}

// TextReply is words that end the answer.
func TextReply(text string) Reply { return Reply{text: text} }

// CallReply is a call of tool with input.
func CallReply(tool string, input any) Reply { return CallsReply(Call{tool, input}) }

// CallsReply is several calls in one step.
func CallsReply(calls ...Call) Reply { return StepReply("", calls...) }

// StepReply is words, then calls, in one step.
func StepReply(text string, calls ...Call) Reply { return Reply{text: text, calls: calls} }

// FailureReply is a failure of the provider, such as an outage, with its
// words.
func FailureReply(message string) Reply { return Reply{failure: message} }

// RefusalReply is a refusal of the provider with the HTTP status that it
// answered, such as a 413 for a request that it takes as too large, with its
// words.
func RefusalReply(status int, message string) Reply { return Reply{failure: message, status: status} }

// refusal is a provider's answer with its status, as the panel reads one.
type refusal struct {
	status  int
	message string
}

func (r *refusal) Error() string { return r.message }

// Status is the HTTP status that the provider answered.
func (r *refusal) Status() int { return r.status }

// Usage is the reply with the tokens that its step read and wrote, for the
// budget.
func (r Reply) Usage(input, output int64) Reply {
	r.usage = assistant.Usage{InputTokens: input, OutputTokens: output}

	return r
}

// Held is the reply kept open after its words and its usage until the fake's
// Release, as a slow model does, so that a test stops the run or follows it
// meanwhile.
func (r Reply) Held() Reply {
	r.held = true

	return r
}

// During runs then before the step ends, as what happens while a model
// writes: a user who loses their access, or a message that is deleted.
func (r Reply) During(then func()) Reply {
	r.during = then

	return r
}

// CutShort is the reply ended by the most tokens that a step writes, in the
// middle of its words.
func (r Reply) CutShort() Reply {
	r.cut = true

	return r
}

// Waited has the step ask the run to wait for d first, as a provider does on
// a rate limit, which the stream tells the user.
func (r Reply) Waited(d time.Duration) Reply {
	r.wait = d

	return r
}

// AssistantFake is the provider that a test scripts in place of the panel's,
// so that no request leaves the test. Each step answers the next reply, and a
// step without one fails the test.
type AssistantFake struct {
	t        testing.TB
	mu       sync.Mutex
	replies  []Reply
	sent     []assistant.StepRequest
	released chan struct{}
}

var fakeAssistants sync.Map

// FakeAssistant makes the panels of client's application answer with a
// fake provider, for the assistants that NewAssistant opens on client:
//
//	provider := halogentest.FakeAssistant(t, client).Script(
//		halogentest.CallReply("run-action", map[string]any{"resource": "posts", "action": "publish", "keys": []int{12}}),
//		halogentest.TextReply("Published."),
//	)
//	staff := halogentest.NewAssistant(t, client, "/admin/forge", editor)
//	asked := staff.Send("Publish the Rust post").AssertProposed("run-action", "Rust in production")
//	staff.Approve(asked).AssertText("Published.")
//	provider.AssertNotPrompted("fee")
func FakeAssistant(t testing.TB, client *laraveltest.Client) *AssistantFake {
	t.Helper()
	fake := &AssistantFake{t: t, released: make(chan struct{}, 1)}
	fakeAssistants.Store(client, fake)
	t.Cleanup(func() { fakeAssistants.Delete(client) })

	return fake
}

// Script adds replies, one for each step that the assistant asks for, in
// order.
func (f *AssistantFake) Script(replies ...Reply) *AssistantFake {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.replies = append(f.replies, replies...)

	return f
}

// On returns browser with the fake as its panels' provider, for the
// discussions, where the queue answers in the request itself:
//
//	provider := halogentest.FakeAssistant(t, client).Script(halogentest.TextReply("Nothing is."))
//	halogentest.PostMessage(provider.On(editor), "/admin/forge/posts/5", question).AssertCreated()
func (f *AssistantFake) On(browser *webtest.Client) *webtest.Client {
	return browser.WithContext(f.context)
}

func (f *AssistantFake) context(ctx context.Context) context.Context {
	return providers.WithFake(ctx, f)
}

// Release lets a held step end.
func (f *AssistantFake) Release() {
	select {
	case f.released <- struct{}{}:
	default:
	}
}

// Sent is every step that the assistant sent, in order.
func (f *AssistantFake) Sent() []assistant.StepRequest {
	f.mu.Lock()
	defer f.mu.Unlock()

	return slices.Clone(f.sent)
}

// StreamStep answers the step with the next reply.
func (f *AssistantFake) StreamStep(ctx context.Context, request assistant.StepRequest) iter.Seq2[assistant.StepEvent, error] {
	return func(yield func(assistant.StepEvent, error) bool) {
		f.mu.Lock()
		f.sent = append(f.sent, request)
		if len(f.replies) == 0 {
			f.mu.Unlock()
			f.t.Errorf("halogentest: the assistant called its provider for step %d, which the script has no reply for", len(f.sent))
			yield(nil, errors.New("halogentest: no scripted reply"))

			return
		}
		reply := f.replies[0]
		f.replies = f.replies[1:]
		calls := make([]assistant.ToolCall, len(reply.calls))
		for i, call := range reply.calls {
			arguments, err := json.Marshal(call.Input)
			if err != nil {
				f.mu.Unlock()
				f.t.Errorf("halogentest: the arguments of %s: %v", call.Tool, err)
				yield(nil, err)

				return
			}
			// Each step numbers its calls from 0 again, as some endpoints do, so that a test never leans on the provider's IDs.
			calls[i] = assistant.ToolCall{ID: fmt.Sprintf("call_%d", i), Name: call.Tool, Arguments: arguments}
		}
		f.mu.Unlock()
		if reply.wait > 0 && !yield(assistant.Wait{Duration: reply.wait}, nil) {
			return
		}
		if reply.failure != "" && reply.status != 0 {
			yield(nil, &refusal{status: reply.status, message: reply.failure})

			return
		}
		if reply.failure != "" {
			yield(nil, errors.New(reply.failure))

			return
		}
		if reply.text != "" && !yield(assistant.TextDelta{Delta: reply.text}, nil) {
			return
		}
		if reply.during != nil {
			reply.during()
		}
		if reply.held {
			if reply.usage != (assistant.Usage{}) && !yield(reply.usage, nil) {
				return
			}
			select {
			case <-f.released:
			case <-ctx.Done():
				yield(nil, ctx.Err())

				return
			}
		}
		for _, call := range calls {
			if !yield(call, nil) {
				return
			}
		}
		finish := assistant.FinishReasonStop
		if len(calls) > 0 {
			finish = assistant.FinishReasonToolCalls
		}
		if reply.cut {
			finish = assistant.FinishReasonLength
		}
		yield(assistant.StepResponse{Text: reply.text, ToolCalls: calls, FinishReason: finish, Usage: reply.usage}, nil)
	}
}

// AssertSent fails the test unless a step that the assistant sent satisfies
// match.
func (f *AssistantFake) AssertSent(match func(step assistant.StepRequest) bool) {
	f.t.Helper()
	sent := f.Sent()
	if !slices.ContainsFunc(sent, match) {
		f.t.Errorf("halogentest: none of the %d steps sent to the provider matches", len(sent))
	}
}

// AssertNotPrompted fails the test if a step that the assistant sent holds
// text: its instructions, its messages, its tools or what the tools
// answered.
func (f *AssistantFake) AssertNotPrompted(text string) {
	f.t.Helper()
	for i, step := range f.Sent() {
		if StepContains(step, text) {
			f.t.Errorf("halogentest: the assistant's step %d sent %q to the provider", i, text)
		}
	}
}

// StepContains reports whether text is anywhere in what step sends: its
// instructions, its messages or its tools. A tool's answer is a JSON string
// in a message, whose quotes the step escapes.
func StepContains(step assistant.StepRequest, text string) bool {
	encoded, err := json.Marshal(step)

	return err == nil && strings.Contains(string(encoded), text)
}

// Assistant is the panel's assistant as one user talks with it through its
// routes, in one conversation, as the browser holds it.
type Assistant struct {
	t            testing.TB
	client       *laraveltest.Client
	root         string
	conversation string
	shared       []schema.SharedContext
}

// NewAssistant opens the assistant of the panel or tenant at path, such as
// /admin/forge, as user past any second factor, with the fake provider of
// client, if a test made one. Each request, with the run that it starts, is
// work of its own in the test's database transaction, so that a test may stop
// or follow a run from another goroutine.
func NewAssistant[U auth.Authenticatable](t testing.TB, client *laraveltest.Client, path string, user *U) *Assistant {
	t.Helper()
	acting := client.WithContext(func(ctx context.Context) context.Context {
		return db.Concurrent(WithMultiFactorChallengePassed(ctx, user))
	})
	if fake, ok := fakeAssistants.Load(client); ok {
		acting = acting.WithContext(fake.(*AssistantFake).context)
	}

	return &Assistant{t: t, client: acting.WithHeader("Accept", "application/json"), root: strings.TrimSuffix(path, "/") + "/assistant/conversations"}
}

// WithHeader is the assistant whose requests send the header key, such as
// Sec-Fetch-Site, with value.
func (a *Assistant) WithHeader(key, value string) *Assistant {
	with := *a
	with.client = a.client.WithHeader(key, value)

	return &with
}

// Conversation is the ID of the conversation that the messages go to, once
// the first opened it.
func (a *Assistant) Conversation() string { return a.conversation }

// InConversation goes on in the conversation id, such as another user's,
// rather than in the one that the first message opens.
func (a *Assistant) InConversation(id string) *Assistant {
	a.conversation = id

	return a
}

// Share shares context with the next message.
func (a *Assistant) Share(context ...schema.SharedContext) *Assistant {
	a.shared = append(a.shared, context...)

	return a
}

// ShareRecord shares the record of the resource whose slug is resource and
// whose route key is key with the next message.
func (a *Assistant) ShareRecord(resource, key string) *Assistant {
	return a.Share(schema.SharedContext{Record: &schema.SharedRecord{Resource: resource, Key: schema.StringKey(key)}})
}

// ShareList shares the list of the resource as query, such as
// filter[stage]=review, shows it with the next message.
func (a *Assistant) ShareList(resource, query string) *Assistant {
	return a.Share(schema.SharedContext{List: &schema.SharedList{Resource: resource, Query: query}})
}

// ShareSelection shares the records of the resource whose route keys are
// keys, as the list selected them.
func (a *Assistant) ShareSelection(resource string, keys ...string) *Assistant {
	return a.Share(schema.SharedContext{Selection: &schema.SharedSelection{Resource: resource, Selection: schema.BulkSelection{Keys: keys}}})
}

// ShareForm shares the form of the resource that the user edits, with its
// unsaved values, of the record whose route key is key, or a create's form
// when key is empty.
func (a *Assistant) ShareForm(resource, key string, values map[string]any) *Assistant {
	a.t.Helper()
	form := &schema.SharedForm{Resource: resource, Values: map[string]jsontext.Value{}}
	if key != "" {
		form.Key = new(schema.StringKey(key))
	}
	for name, value := range values {
		encoded, err := json.Marshal(value)
		if err != nil {
			a.t.Fatalf("halogentest: the shared form's %s: %v", name, err)
		}
		form.Values[name] = encoded
	}

	return a.Share(schema.SharedContext{Form: form})
}

// Send sends text with what was shared since the last message, and reads
// the answer's stream to its end. The first message opens the conversation.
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
// stream that goes on.
func (a *Assistant) Approve(answer *AssistantAnswer) *AssistantAnswer {
	a.t.Helper()

	return a.answer(answer, true, "")
}

// Decline declines every proposal that answer waits on, with the user's
// reason, or none when it is empty, and reads the stream that goes on.
func (a *Assistant) Decline(answer *AssistantAnswer, reason string) *AssistantAnswer {
	a.t.Helper()

	return a.answer(answer, false, reason)
}

func (a *Assistant) answer(answer *AssistantAnswer, approved bool, reason string) *AssistantAnswer {
	answers := []map[string]any{}
	for _, id := range answer.Waiting() {
		given := map[string]any{"id": id, "approved": approved}
		if reason != "" {
			given["reason"] = reason
		}
		answers = append(answers, given)
	}

	return a.read(a.client.PostJSON(a.conversationPath()+"/approvals", map[string]any{"answers": answers}))
}

// Stop stops the run that goes on.
func (a *Assistant) Stop() *webtest.Response {
	a.t.Helper()

	return a.client.DeleteJSON(a.conversationPath() + "/run")
}

// Follow follows the run that goes on from its row, as the browser does
// once its connection returns, and reads it to its end. A run that doesn't
// go on answers 204, with no chunk.
func (a *Assistant) Follow() *AssistantAnswer {
	a.t.Helper()

	return a.read(a.client.GetJSON(a.conversationPath() + "/run"))
}

// Show reads the conversation with its messages, a
// schema.ConversationMessages.
func (a *Assistant) Show() *webtest.Response {
	a.t.Helper()

	return a.client.GetJSON(a.conversationPath())
}

// RequestTo sends a request of the assistant's routes as the user, with
// body as JSON when it isn't nil, to a path under its conversations, such as
// "" for their list or "/{id}/calls/{call}".
func (a *Assistant) RequestTo(method, path string, body any) *webtest.Response {
	a.t.Helper()
	path = a.root + path
	switch method {
	case http.MethodGet:
		return a.client.GetJSON(path)
	case http.MethodPost:
		return a.client.PostJSON(path, body)
	case http.MethodPatch:
		return a.client.PatchJSON(path, body)
	case http.MethodPut:
		return a.client.PutJSON(path, body)
	case http.MethodDelete:
		if body == nil {
			return a.client.DeleteJSON(path)
		}
		return a.client.DeleteJSON(path, body)
	}
	a.t.Fatalf("halogentest: the assistant's routes take no %s", method)

	return nil
}

func (a *Assistant) conversationPath() string {
	a.t.Helper()
	if a.conversation == "" {
		a.t.Fatal("halogentest: send a message first, which opens the conversation")
	}

	return a.root + "/" + a.conversation
}

// read builds the answer's message from the stream's chunks, as a reader of
// the AI SDK's UI message stream does.
func (a *Assistant) read(res *webtest.Response) *AssistantAnswer {
	a.t.Helper()
	answer := &AssistantAnswer{t: a.t, HTTPStatus: res.Status, body: res.Body}
	if res.Status != http.StatusOK {
		return answer
	}
	lines := bufio.NewScanner(strings.NewReader(res.Body))
	lines.Buffer(nil, 1<<20)
	for lines.Scan() {
		data, ok := strings.CutPrefix(lines.Text(), "data: ")
		if !ok || data == "[DONE]" {
			continue
		}
		var chunk schema.MessageChunk
		if err := json.Unmarshal([]byte(data), &chunk); err != nil {
			a.t.Fatalf("halogentest: the stream sent a chunk that isn't one: %v\n%s", err, data)
		}
		answer.apply(chunk)
	}
	if a.conversation == "" {
		a.conversation = answer.Message.Metadata.ConversationID
	}

	return answer
}

// AssistantAnswer is an answer's stream, read to its end: the message that
// its chunks build, as core's reader builds it.
type AssistantAnswer struct {
	t testing.TB
	// HTTPStatus is the response's status.
	HTTPStatus int
	// Message is the message that the chunks build.
	Message schema.ConversationMessage
	body    string
	texts   map[string]int
	err     string
	// waits are the seconds of each wait for the provider that the stream told.
	waits []int64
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
	case chunk.ToolApprovalResponse != nil:
		for _, part := range a.Message.Parts {
			if part.Tool != nil && part.Tool.Approval != nil && part.Tool.Approval.ID == chunk.ToolApprovalResponse.ApprovalID {
				part.Tool.State, part.Tool.Approval.Approved = schema.ToolCallStateApprovalResponded, new(chunk.ToolApprovalResponse.Approved)
			}
		}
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
	case chunk.Error != nil:
		a.err = chunk.Error.ErrorText
	case chunk.Wait != nil:
		a.waits = append(a.waits, chunk.Wait.Data.Seconds)
	}
}

// Text is the answer's text, its texts joined by blank lines.
func (a *AssistantAnswer) Text() string {
	var texts []string
	for _, part := range a.Message.Parts {
		if part.Text != nil {
			texts = append(texts, part.Text.Text)
		}
	}

	return strings.Join(texts, "\n\n")
}

// Waiting is the IDs of the proposals that wait for the user.
func (a *AssistantAnswer) Waiting() []string {
	var waiting []string
	for _, part := range a.tools() {
		if part.State == schema.ToolCallStateApprovalRequested && part.Approval != nil {
			waiting = append(waiting, part.Approval.ID)
		}
	}

	return waiting
}

// AssertHTTPStatus fails the test unless the response's status is status,
// such as 409 for a second run of one conversation.
func (a *AssistantAnswer) AssertHTTPStatus(status int) *AssistantAnswer {
	a.t.Helper()
	if a.HTTPStatus != status {
		a.t.Errorf("halogentest: the assistant answered %d, not %d: %s", a.HTTPStatus, status, a.body)
	}

	return a
}

// AssertStatus fails the test unless the answer's state when its stream
// ended is status, such as schema.MessageStatusAwaitingApproval.
func (a *AssistantAnswer) AssertStatus(status schema.MessageStatus) *AssistantAnswer {
	a.t.Helper()
	if a.streamed() && a.Message.Metadata.Status != status {
		a.t.Errorf("halogentest: the answer ended %q, not %q%s", a.Message.Metadata.Status, status, a.failure())
	}

	return a
}

// AssertWaited fails the test unless the stream told of a wait of seconds
// for the provider.
func (a *AssistantAnswer) AssertWaited(seconds int64) *AssistantAnswer {
	a.t.Helper()
	if a.streamed() && !slices.Contains(a.waits, seconds) {
		a.t.Errorf("halogentest: the stream told of the waits %v, not of %d seconds", a.waits, seconds)
	}

	return a
}

// AssertFailed fails the test unless the answer failed, telling the user
// message.
func (a *AssistantAnswer) AssertFailed(message string) *AssistantAnswer {
	a.t.Helper()
	if a.streamed() && (a.Message.Metadata.Status != schema.MessageStatusFailed || !strings.Contains(a.err, message)) {
		a.t.Errorf("halogentest: the answer ended %q, not failed with %q%s", a.Message.Metadata.Status, message, a.failure())
	}

	return a
}

// AssertText fails the test unless the answer's text holds text.
func (a *AssistantAnswer) AssertText(text string) *AssistantAnswer {
	a.t.Helper()
	if a.streamed() && !strings.Contains(a.Text(), text) {
		a.t.Errorf("halogentest: the answer's text is %q, without %q%s", a.Text(), text, a.failure())
	}

	return a
}

// AssertToolCalled fails the test unless the answer called tool, and the
// call ran.
func (a *AssistantAnswer) AssertToolCalled(tool string) *AssistantAnswer {
	a.t.Helper()
	if !slices.ContainsFunc(a.tools(), func(part *schema.ToolMessagePart) bool {
		return part.ToolName == tool && part.State == schema.ToolCallStateOutputAvailable
	}) {
		a.t.Errorf("halogentest: the answer made no call of %s that ran: %s", tool, a.calls())
	}

	return a
}

// AssertToolError fails the test unless a call of tool failed or was
// refused, with words that hold message.
func (a *AssistantAnswer) AssertToolError(tool, message string) *AssistantAnswer {
	a.t.Helper()
	if !slices.ContainsFunc(a.tools(), func(part *schema.ToolMessagePart) bool {
		return part.ToolName == tool && part.State == schema.ToolCallStateOutputError && part.ErrorText != nil && strings.Contains(*part.ErrorText, message)
	}) {
		a.t.Errorf("halogentest: the answer made no call of %s that failed with %q: %s", tool, message, a.calls())
	}

	return a
}

// AssertProposed fails the test unless a call of tool waits for the user,
// over the records titled records, in order.
func (a *AssistantAnswer) AssertProposed(tool string, records ...string) *AssistantAnswer {
	a.t.Helper()
	if !slices.ContainsFunc(a.tools(), func(part *schema.ToolMessagePart) bool {
		if part.ToolName != tool || part.State != schema.ToolCallStateApprovalRequested || part.Approval == nil || part.Approval.Descriptor == nil {
			return false
		}
		titles := []string{}
		for _, record := range part.Approval.Descriptor.Records {
			titles = append(titles, record.Title)
		}
		return slices.Equal(titles, append([]string{}, records...))
	}) {
		a.t.Errorf("halogentest: the answer proposed no call of %s over %q: %s", tool, records, a.calls())
	}

	return a
}

// AssertNothingProposed fails the test if a call waits for the user.
func (a *AssistantAnswer) AssertNothingProposed() *AssistantAnswer {
	a.t.Helper()
	if a.streamed() && len(a.Waiting()) > 0 {
		a.t.Errorf("halogentest: the answer proposed calls: %s", a.calls())
	}

	return a
}

func (a *AssistantAnswer) streamed() bool {
	a.t.Helper()
	if a.HTTPStatus != http.StatusOK {
		a.t.Errorf("halogentest: the assistant answered %d rather than a stream: %s", a.HTTPStatus, a.body)

		return false
	}

	return true
}

func (a *AssistantAnswer) tools() []*schema.ToolMessagePart {
	var tools []*schema.ToolMessagePart
	for _, part := range a.Message.Parts {
		if part.Tool != nil {
			tools = append(tools, part.Tool)
		}
	}

	return tools
}

func (a *AssistantAnswer) calls() string {
	calls := make([]string, 0, len(a.Message.Parts))
	for _, part := range a.tools() {
		calls = append(calls, fmt.Sprintf("%s (%s)", part.ToolName, part.State))
	}

	return "[" + strings.Join(calls, ", ") + "]" + a.failure()
}

func (a *AssistantAnswer) failure() string {
	if a.err == "" {
		return ""
	}

	return ", and the run failed: " + a.err
}
