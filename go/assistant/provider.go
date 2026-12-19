package assistant

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"iter"
	"net/http"
	"net/url"
	"strings"
	"time"

	"go.laravel.com/httpclient"
)

// TextProvider runs one step of a model: it sends the step's request to the
// service that runs the model, and streams what the model answers. The
// assistant's run calls it once for each step, and calls the tools itself.
//
// Each event that the sequence yields comes before its last, a
// StepResponse, unless an error ends it. A provider sends a request again
// only before its first event.
type TextProvider interface {
	StreamStep(ctx context.Context, request StepRequest) iter.Seq2[StepEvent, error]
}

// StepRequest is one step of a model.
type StepRequest struct {
	// Model is the model, or empty for the provider's default.
	Model string `json:"model,omitzero"`
	// Instructions are the words for the model before the messages.
	Instructions string `json:"instructions,omitzero"`
	// Messages are the conversation so far.
	Messages []Message `json:"messages"`
	// Tools are what the model may call, in the order that it reads them.
	Tools []ToolDefinition `json:"tools,omitzero"`
	// MaxTokens is the most tokens that the step writes, or zero for the
	// provider's limit.
	MaxTokens int `json:"max_tokens,omitzero"`
}

// Role is who wrote a message.
type Role string

// The roles of a message.
const (
	RoleUser      Role = "user"
	RoleAssistant Role = "assistant"
	// RoleTool is the results of a step's tool calls.
	RoleTool Role = "tool"
)

// Message is one message of a conversation.
type Message struct {
	Role    Role
	Content []ContentPart
	// ReplayBlocks are a step's blocks of the provider's own, such as
	// Anthropic's thinking blocks or the Responses API's reasoning items,
	// which the provider sends back as they came within a run. Only an
	// assistant message has them.
	ReplayBlocks []jsontext.Value
}

// ContentPart is a part of a message: a TextPart, a ToolCall or a
// ToolResult.
type ContentPart interface {
	contentPart()
}

// TextPart is a message's text.
type TextPart struct {
	Text string
}

// ToolCall is the model's call of a tool.
type ToolCall struct {
	// ID is the provider's, which the call's result names.
	ID   string
	Name string
	// Arguments are the call's arguments, as JSON.
	Arguments jsontext.Value
}

// ToolResult is what a tool answered to a call.
type ToolResult struct {
	// ID is the call's.
	ID   string
	Name string
	// Output is what the model reads.
	Output string
	// Failed reports whether the call failed, which the provider tells the
	// model where its wire can, and Denied whether the user declined it.
	Failed, Denied bool
}

func (TextPart) contentPart()   {}
func (ToolCall) contentPart()   {}
func (ToolResult) contentPart() {}

// ToolDefinition is a tool as the model reads it.
type ToolDefinition struct {
	Name        string `json:"name"`
	Description string `json:"description"`
	// Parameters is the JSON Schema of the call's arguments.
	Parameters jsontext.Value `json:"parameters"`
}

// StepEvent is what a step gives as the model answers: a TextDelta, a
// ToolCall, a Usage or, last, its StepResponse, and before them a Wait for
// each time that the provider asks the step to wait.
type StepEvent interface {
	stepEvent()
}

// TextDelta is a piece of the answer's text, a refusal's included.
type TextDelta struct {
	Delta string
}

// Usage is a step's tokens as the provider counts them, given each time it
// counts them.
type Usage struct {
	// InputTokens is every token that the step read, those of a prompt cache
	// included.
	InputTokens int64 `json:"input_tokens"`
	// OutputTokens is every token that the step wrote, its reasoning
	// included.
	OutputTokens          int64 `json:"output_tokens"`
	CacheReadInputTokens  int64 `json:"cache_read_input_tokens,omitzero"`
	CacheWriteInputTokens int64 `json:"cache_write_input_tokens,omitzero"`
	ReasoningTokens       int64 `json:"reasoning_tokens,omitzero"`
}

// Wait is a wait that the provider asked for, as on a rate limit or an
// overload, before the step's request goes again.
type Wait struct {
	Duration time.Duration
}

// StepResponse is a step's end, with all that it gave.
type StepResponse struct {
	Text         string
	ToolCalls    []ToolCall
	FinishReason FinishReason
	Usage        Usage
	// ReplayBlocks are the blocks that the step's message carries to the
	// run's next step.
	ReplayBlocks []jsontext.Value
}

func (TextDelta) stepEvent()    {}
func (ToolCall) stepEvent()     {}
func (Usage) stepEvent()        {}
func (StepResponse) stepEvent() {}
func (Wait) stepEvent()         {}

// FinishReason is why a step ended.
type FinishReason string

// The reasons that a step ends.
const (
	FinishReasonStop      FinishReason = "stop"
	FinishReasonToolCalls FinishReason = "tool_calls"
	// FinishReasonLength is a step that wrote the most tokens it could.
	FinishReasonLength FinishReason = "length"
	// FinishReasonContentFilter is a refusal, by the model or the
	// provider's filter.
	FinishReasonContentFilter FinishReason = "content_filter"
	FinishReasonUnknown       FinishReason = "unknown"
)

type wireMessage struct {
	Role         Role             `json:"role"`
	Content      []wirePart       `json:"content"`
	ReplayBlocks []jsontext.Value `json:"replay_blocks,omitzero"`
}

type wirePart struct {
	Type      string         `json:"type"`
	Text      *string        `json:"text,omitzero"`
	ID        string         `json:"id,omitzero"`
	Name      string         `json:"name,omitzero"`
	Arguments jsontext.Value `json:"arguments,omitzero"`
	Output    *string        `json:"output,omitzero"`
	Failed    bool           `json:"failed,omitzero"`
	Denied    bool           `json:"denied,omitzero"`
}

// MarshalJSON writes the message with each part tagged by its type: text,
// tool_call or tool_result.
func (m Message) MarshalJSON() ([]byte, error) {
	shown := wireMessage{Role: m.Role, Content: []wirePart{}, ReplayBlocks: m.ReplayBlocks}
	for _, part := range m.Content {
		switch part := part.(type) {
		case TextPart:
			shown.Content = append(shown.Content, wirePart{Type: "text", Text: &part.Text})
		case ToolCall:
			shown.Content = append(shown.Content, wirePart{Type: "tool_call", ID: part.ID, Name: part.Name, Arguments: part.Arguments})
		case ToolResult:
			shown.Content = append(shown.Content, wirePart{Type: "tool_result", ID: part.ID, Name: part.Name, Output: &part.Output, Failed: part.Failed, Denied: part.Denied})
		}
	}

	return json.Marshal(shown)
}

// UnmarshalJSON reads a message that MarshalJSON wrote.
func (m *Message) UnmarshalJSON(data []byte) error {
	var read wireMessage
	if err := json.Unmarshal(data, &read); err != nil {
		return err
	}
	*m = Message{Role: read.Role, ReplayBlocks: read.ReplayBlocks}
	for _, part := range read.Content {
		switch part.Type {
		case "text":
			m.Content = append(m.Content, TextPart{Text: deref(part.Text)})
		case "tool_call":
			m.Content = append(m.Content, ToolCall{ID: part.ID, Name: part.Name, Arguments: part.Arguments})
		case "tool_result":
			m.Content = append(m.Content, ToolResult{ID: part.ID, Name: part.Name, Output: deref(part.Output), Failed: part.Failed, Denied: part.Denied})
		default:
			return fmt.Errorf("a message's part of the type %q, which isn't text, tool_call or tool_result", part.Type)
		}
	}

	return nil
}

func deref(text *string) string {
	if text == nil {
		return ""
	}

	return *text
}

// text joins a message's text parts.
func (m Message) text() string {
	var text strings.Builder
	for _, part := range m.Content {
		if part, ok := part.(TextPart); ok {
			text.WriteString(part.Text)
		}
	}

	return text.String()
}

// arguments returns a call's arguments as compact JSON, the empty object for
// none.
func arguments(call ToolCall) string {
	if len(call.Arguments) == 0 {
		return "{}"
	}
	compact := call.Arguments.Clone()
	if err := compact.Compact(); err != nil {
		return string(call.Arguments)
	}

	return string(compact)
}

// parsedArguments returns the arguments that the model wrote: the empty
// object for none, and the text as a JSON string when it isn't JSON, which
// the run answers as a mistake that the model can correct.
func parsedArguments(text string) jsontext.Value {
	value := jsontext.Value(strings.TrimSpace(text))
	if len(value) == 0 {
		return jsontext.Value("{}")
	}
	if value.Compact() != nil {
		quoted, _ := json.Marshal(text)

		return quoted
	}

	return value
}

// A failure before the first event is sent again, twice at most, after a
// growing wait or the answer's Retry-After.
var waits = []time.Duration{time.Second, 2 * time.Second}

// A stream that writes nothing for this long is dropped, as a reasoning
// model may think long before its first event, and a Retry-After longer
// than it isn't waited for.
const idleTimeout = 5 * time.Minute

// eventBytes is the most of one event, from its first line to the line break
// that ends its last.
const eventBytes = 1 << 20

// limitedEvents is a body that fails once an event passes eventBytes, before
// the parser holds it whole: Events holds an event to no size, and caps only
// a line.
type limitedEvents struct {
	body                io.Reader
	size                int
	inLine, afterReturn bool
}

func (l *limitedEvents) Read(p []byte) (int, error) {
	n, err := l.body.Read(p)
	for i, b := range p[:n] {
		switch {
		case b == '\n' && l.afterReturn:
			l.afterReturn = false
			// The \n of a \r\n belongs to the line that the \r ended, if any.
			if l.size > 0 {
				l.size++
			}
		case b == '\n' || b == '\r':
			l.afterReturn = b == '\r'
			if l.inLine {
				l.size++
			} else {
				l.size = 0
			}
			l.inLine = false
		default:
			l.afterReturn, l.inLine = false, true
			l.size++
		}
		if l.size > eventBytes {
			return i, fmt.Errorf("the stream sent an event of more than %d bytes", eventBytes)
		}
	}

	return n, err
}

// wire is one request of a provider's: where it goes, what it sends, and the
// key that no error may show.
type wire struct {
	provider, url, key string
	headers            map[string]string
	body               any
}

// A decoder reads a wire's server-sent events, each into the events of the
// step that it gives, and reports the step's end.
type decoder interface {
	decode(event httpclient.Event) (events []StepEvent, done bool, err error)
	// ended reports the step's end when the stream ends, or an error when it
	// ended too early.
	ended() ([]StepEvent, error)
}

// stream sends w's request and yields what d reads of its answer.
func (w wire) stream(ctx context.Context, d decoder) iter.Seq2[StepEvent, error] {
	return func(yield func(StepEvent, error) bool) {
		// A consumer that stops at a wait, such as one that hands the step to another provider, gets nothing more.
		stopped := false
		client := httpclient.Headers(w.headers).
			JSON(w.body).
			Timeout(idleTimeout).
			Retry(len(waits)+1, waits...).
			RetryWhen(func(err error, attempt int) bool {
				if !isRetryable(err) {
					return false
				}
				// The run shows the wait as the client takes it: its backoff, or the longer one that the provider asks for.
				wait := waits[min(attempt, len(waits))-1]
				if status, ok := errors.AsType[*httpclient.StatusError](err); ok {
					if asked, ok := status.Response.RetryAfter(ctx); ok {
						wait = max(wait, asked)
					}
				}

				stopped = !yield(Wait{Duration: wait}, nil)

				return !stopped
			})
		res, err := client.Stream(ctx, http.MethodPost, w.url)
		if err != nil {
			if !stopped {
				yield(nil, w.failure(err))
			}

			return
		}
		defer func() { _ = res.Body.Close() }()
		for event, err := range httpclient.Events(&limitedEvents{body: res.Body}) {
			if err != nil {
				yield(nil, w.failure(err))

				return
			}
			events, done, err := d.decode(event)
			for _, event := range events {
				if !yield(event, nil) {
					return
				}
			}
			if err != nil {
				yield(nil, w.failure(err))

				return
			}
			if done {
				return
			}
		}
		events, err := d.ended()
		for _, event := range events {
			if !yield(event, nil) {
				return
			}
		}
		if err != nil {
			yield(nil, w.failure(err))
		}
	}
}

// isRetryable reports whether a request that failed with err may go again: a
// lost connection, a 429, a 529 or another 5xx.
func isRetryable(err error) bool {
	if _, ok := errors.AsType[*httpclient.ConnectionError](err); ok {
		return true
	}
	status, ok := errors.AsType[*httpclient.StatusError](err)

	return ok && (status.Response.Status == http.StatusTooManyRequests || status.Response.Status >= http.StatusInternalServerError)
}

// providerError is a step that failed, with its status when the provider
// answered one, and its message without the key.
type providerError struct {
	provider string
	status   int
	message  string
	// lost says that the provider couldn't be reached.
	lost bool
}

func (e *providerError) Error() string {
	if e.status != 0 {
		return fmt.Sprintf("the %s provider answered %d: %s", e.provider, e.status, e.message)
	}

	return fmt.Sprintf("the %s provider failed: %s", e.provider, e.message)
}

// Status is the HTTP status that the provider answered, or 0.
func (e *providerError) Status() int { return e.status }

// IsFailoverable reports whether err, a provider's failure of a step, leaves
// the step to another provider, as Laravel's AI SDK fails over: a rate limit,
// credits or a quota run out, a server that is overloaded, failing or timed
// out, or a provider that couldn't be reached. A host's provider, such as one
// that falls back to another, asks it of what its own provider returned.
func IsFailoverable(err error) bool {
	failed, ok := errors.AsType[*providerError](err)
	if !ok {
		return false
	}
	said := strings.ToLower(failed.message)
	outOfCredits := strings.Contains(said, "credit balance is too low") ||
		strings.Contains(said, "insufficient_quota") || strings.Contains(said, "insufficient credits")
	switch {
	case failed.lost, outOfCredits, strings.Contains(said, "overloaded"):
		return true
	default:
		return failed.status == http.StatusPaymentRequired || failed.status == http.StatusRequestTimeout ||
			failed.status == http.StatusTooManyRequests || failed.status >= http.StatusInternalServerError
	}
}

// failure is err as a step's error. The client's own errors show the
// answer's body, so a status's message is read from it again, and every
// message loses the key.
func (w wire) failure(err error) error {
	// A run that its user stopped cancels the request, which no other provider should take up.
	_, unreached := errors.AsType[*httpclient.ConnectionError](err)
	lost := unreached && !errors.Is(err, context.Canceled)
	failed := &providerError{provider: w.provider, message: err.Error(), lost: lost}
	if status, ok := errors.AsType[*httpclient.StatusError](err); ok {
		// The key goes before the body is cut, which could leave a part of it.
		body := status.Response.Body
		if w.key != "" {
			body = bytes.ReplaceAll(body, []byte(w.key), []byte("[redacted]"))
		}
		failed.status, failed.message = status.Response.Status, errorMessage(body)
	}
	if w.key != "" {
		failed.message = strings.ReplaceAll(failed.message, w.key, "[redacted]")
	}

	return failed
}

// errorMessage returns the error.message of a provider's error body, which
// every wire writes, or the body's start.
func errorMessage(body []byte) string {
	var answer struct {
		Error struct {
			Message string `json:"message"`
		} `json:"error"`
	}
	if json.Unmarshal(body, &answer) == nil && answer.Error.Message != "" {
		return answer.Error.Message
	}
	const most = 200
	text := strings.TrimSpace(string(body))
	if len(text) > most {
		text = text[:most]
	}

	return text
}

// streamError is an error that a stream reports after its first event.
func streamError(message, fallback string) error {
	if message == "" {
		message = fallback
	}

	return errors.New(message)
}

// errUnended is a stream that stops before the step ends.
var errUnended = errors.New("the stream ended before the step did")

// withoutKey is a provider as a log, a span or a format shows it: its wire, its
// base URL and its model, never its key, nor a gateway's credentials that the
// URL's user, query or fragment may hold.
func withoutKey(wire, baseURL, model string) string {
	address, err := url.Parse(baseURL)
	if err != nil {
		return fmt.Sprintf("%s(%s)", wire, model)
	}
	address.User, address.RawQuery, address.Fragment = nil, "", ""

	return fmt.Sprintf("%s(%s, %s)", wire, address, model)
}
