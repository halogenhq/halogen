package assistant

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"iter"
	"log/slog"
	"slices"
	"strings"

	"go.laravel.com/httpclient"
)

// OpenAICompatible is the provider of an endpoint that speaks OpenAI's Chat
// Completions, as Ollama, Groq, Mistral, DeepSeek, Gemini, OpenRouter and
// vLLM do.
type OpenAICompatible struct {
	baseURL, apiKey, model string
}

// NewOpenAICompatible returns the provider of the endpoint whose base URL,
// before /chat/completions, is baseURL, such as
// https://api.groq.com/openai/v1. It sends no key unless APIKey sets one, and
// a step that names no model fails unless DefaultModel sets one.
func NewOpenAICompatible(baseURL string) *OpenAICompatible {
	return &OpenAICompatible{baseURL: baseURL}
}

// APIKey sets the key that the endpoint takes as a bearer token.
func (o *OpenAICompatible) APIKey(key string) *OpenAICompatible {
	o.apiKey = key

	return o
}

// DefaultModel sets the model of a step that names none.
func (o *OpenAICompatible) DefaultModel(model string) *OpenAICompatible {
	o.model = model

	return o
}

// StreamStep sends request to the endpoint's Chat Completions and streams its
// answer.
func (o *OpenAICompatible) StreamStep(ctx context.Context, request StepRequest) iter.Seq2[StepEvent, error] {
	model := cmp.Or(request.Model, o.model)
	if model == "" {
		return func(yield func(StepEvent, error) bool) {
			yield(nil, &providerError{provider: "openai-compatible", message: "the step names no model, and the provider has no default: set DefaultModel"})
		}
	}
	messages := []any{}
	if request.Instructions != "" {
		messages = append(messages, map[string]any{"role": "system", "content": request.Instructions})
	}
	body := map[string]any{
		"model":          model,
		"stream":         true,
		"stream_options": map[string]any{"include_usage": true},
		"messages":       append(messages, chatMessages(request.Messages)...),
	}
	if request.MaxTokens > 0 {
		body["max_tokens"] = request.MaxTokens
	}
	if len(request.Tools) > 0 {
		tools := make([]any, len(request.Tools))
		for i, tool := range request.Tools {
			tools[i] = map[string]any{"type": "function", "function": map[string]any{"name": tool.Name, "description": tool.Description, "parameters": tool.Parameters}}
		}
		body["tools"] = tools
	}
	headers := map[string]string{}
	if o.apiKey != "" {
		headers["Authorization"] = "Bearer " + o.apiKey
	}
	w := wire{provider: "openai-compatible", url: strings.TrimRight(o.baseURL, "/") + "/chat/completions", key: o.apiKey, body: body, headers: headers}

	return w.stream(ctx, &chatStream{})
}

func chatMessages(messages []Message) []any {
	sent := []any{}
	for _, message := range messages {
		switch message.Role {
		case RoleUser:
			var texts []string
			for _, part := range message.Content {
				if part, ok := part.(TextPart); ok {
					texts = append(texts, part.Text)
				}
			}
			sent = append(sent, map[string]any{"role": "user", "content": strings.Join(texts, "\n\n")})
		case RoleAssistant:
			answer := map[string]any{"role": "assistant"}
			if text := message.text(); text != "" {
				answer["content"] = text
			}
			var calls []any
			for _, part := range message.Content {
				if call, ok := part.(ToolCall); ok {
					calls = append(calls, map[string]any{"id": call.ID, "type": "function", "function": map[string]any{"name": call.Name, "arguments": arguments(call)}})
				}
			}
			if calls != nil {
				answer["tool_calls"] = calls
			}
			sent = append(sent, answer)
		case RoleTool:
			for _, part := range message.Content {
				if result, ok := part.(ToolResult); ok {
					sent = append(sent, map[string]any{"role": "tool", "tool_call_id": result.ID, "content": result.Output})
				}
			}
		}
	}

	return sent
}

type chatChunk struct {
	Choices []struct {
		Delta struct {
			Content   string          `json:"content"`
			Refusal   string          `json:"refusal"`
			ToolCalls []chatCallDelta `json:"tool_calls"`
		} `json:"delta"`
		FinishReason string `json:"finish_reason"`
	} `json:"choices"`
	Usage *struct {
		PromptTokens        int64 `json:"prompt_tokens"`
		CompletionTokens    int64 `json:"completion_tokens"`
		PromptTokensDetails struct {
			CachedTokens int64 `json:"cached_tokens"`
		} `json:"prompt_tokens_details"`
		CompletionTokensDetails struct {
			ReasoningTokens int64 `json:"reasoning_tokens"`
		} `json:"completion_tokens_details"`
	} `json:"usage"`
	Error *struct {
		Message string `json:"message"`
	} `json:"error"`
}

type chatCallDelta struct {
	Index    *int   `json:"index"`
	ID       string `json:"id"`
	Function struct {
		Name      string `json:"name"`
		Arguments string `json:"arguments"`
	} `json:"function"`
}

type chatCall struct {
	index     *int
	id, name  string
	arguments strings.Builder
}

type chatStream struct {
	// calls are the tool calls whose arguments arrive, in the order they
	// started, until the finish reason sends them.
	calls   []*chatCall
	text    strings.Builder
	refused bool
	reason  FinishReason
	sent    []ToolCall
	used    Usage
}

func (s *chatStream) decode(event httpclient.Event) ([]StepEvent, bool, error) {
	if event.Data == "[DONE]" {
		return s.finish(), true, nil
	}
	var chunk chatChunk
	if err := json.Unmarshal([]byte(event.Data), &chunk); err != nil {
		return nil, false, err
	}
	if chunk.Error != nil {
		return nil, false, streamError(chunk.Error.Message, "the stream failed")
	}
	var events []StepEvent
	for _, choice := range chunk.Choices {
		for _, text := range []string{choice.Delta.Content, choice.Delta.Refusal} {
			if text != "" {
				s.text.WriteString(text)
				events = append(events, TextDelta{Delta: text})
			}
		}
		s.refused = s.refused || choice.Delta.Refusal != ""
		for _, delta := range choice.Delta.ToolCalls {
			s.delta(delta)
		}
		if choice.FinishReason != "" {
			s.reason = openAIReason(choice.FinishReason)
			events = append(events, s.pending()...)
		}
	}
	if usage := chunk.Usage; usage != nil {
		s.used = Usage{
			InputTokens: usage.PromptTokens, OutputTokens: usage.CompletionTokens,
			CacheReadInputTokens: usage.PromptTokensDetails.CachedTokens, ReasoningTokens: usage.CompletionTokensDetails.ReasoningTokens,
		}
		events = append(events, s.used)
	}

	return events, false, nil
}

// delta adds a delta to its call. OpenAI gives each delta the index of its
// call, which some endpoints leave out, sending each call whole. A delta goes
// on with the call of its index, or the last call without one, unless it
// carries another call's ID, or names a tool without an index or that call's
// ID.
func (s *chatStream) delta(delta chatCallDelta) {
	var open *chatCall
	for _, call := range slices.Backward(s.calls) {
		if delta.Index == nil || call.index != nil && *call.index == *delta.Index {
			open = call

			break
		}
	}
	if open != nil {
		another := delta.ID != "" && open.id != "" && delta.ID != open.id
		starts := delta.Index == nil && delta.Function.Name != "" && (delta.ID == "" || delta.ID != open.id)
		if another || starts {
			open = nil
		}
	}
	if open == nil {
		open = &chatCall{index: delta.Index}
		s.calls = append(s.calls, open)
	}
	open.id, open.name = cmp.Or(open.id, delta.ID), cmp.Or(delta.Function.Name, open.name)
	open.arguments.WriteString(delta.Function.Arguments)
}

// pending sends the calls whose arguments arrived, in the order they started.
func (s *chatStream) pending() []StepEvent {
	var events []StepEvent
	for _, call := range s.calls {
		done := ToolCall{ID: call.id, Name: call.name, Arguments: parsedArguments(call.arguments.String())}
		s.sent = append(s.sent, done)
		events = append(events, done)
	}
	s.calls = nil

	return events
}

// finish ends the step at [DONE], after the calls that no finish reason sent.
func (s *chatStream) finish() []StepEvent {
	return append(s.pending(), StepResponse{
		Text: s.text.String(), ToolCalls: s.sent, FinishReason: finishedWith(s.sent, s.refused, cmp.Or(s.reason, FinishReasonUnknown)), Usage: s.used,
	})
}

func (s *chatStream) ended() ([]StepEvent, error) {
	return nil, errUnended
}

// String shows the provider without its key.
func (o *OpenAICompatible) String() string { return withoutKey("OpenAICompatible", o.baseURL, o.model) }

// GoString shows the provider without its key, for %#v.
func (o *OpenAICompatible) GoString() string { return o.String() }

// LogValue logs the provider without its key.
func (o *OpenAICompatible) LogValue() slog.Value { return slog.StringValue(o.String()) }
