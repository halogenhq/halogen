package assistant

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"iter"
	"log/slog"
	"maps"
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

	return w.stream(ctx, &chatStream{calls: map[int]*chatCall{}})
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
			Content   string `json:"content"`
			Refusal   string `json:"refusal"`
			ToolCalls []struct {
				Index    int    `json:"index"`
				ID       string `json:"id"`
				Function struct {
					Name      string `json:"name"`
					Arguments string `json:"arguments"`
				} `json:"function"`
			} `json:"tool_calls"`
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

type chatCall struct {
	id, name  string
	arguments strings.Builder
}

type chatStream struct {
	// calls are the tool calls whose arguments arrive, by their index, until
	// the finish reason sends them.
	calls   map[int]*chatCall
	text    strings.Builder
	refused bool
	reason  FinishReason
	sent    []ToolCall
	used    Usage
}

func (s *chatStream) decode(event httpclient.Event) ([]StepEvent, bool, error) {
	if event.Data == "[DONE]" {
		events, err := s.finish()

		return events, true, err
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
			call := s.calls[delta.Index]
			if call == nil {
				call = &chatCall{}
				s.calls[delta.Index] = call
			}
			call.id, call.name = cmp.Or(delta.ID, call.id), cmp.Or(delta.Function.Name, call.name)
			call.arguments.WriteString(delta.Function.Arguments)
		}
		if choice.FinishReason != "" {
			s.reason = openAIReason(choice.FinishReason)
			calls, err := s.pending()
			if err != nil {
				return events, false, err
			}
			events = append(events, calls...)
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

// pending sends the calls whose arguments arrived, in their order.
func (s *chatStream) pending() ([]StepEvent, error) {
	var events []StepEvent
	for _, index := range slices.Sorted(maps.Keys(s.calls)) {
		call := s.calls[index]
		arguments, err := parsedArguments(call.arguments.String())
		if err != nil {
			return events, err
		}
		done := ToolCall{ID: call.id, Name: call.name, Arguments: arguments}
		s.sent = append(s.sent, done)
		events = append(events, done)
	}
	clear(s.calls)

	return events, nil
}

// finish ends the step at [DONE], after the calls that no finish reason sent.
func (s *chatStream) finish() ([]StepEvent, error) {
	events, err := s.pending()
	if err != nil {
		return events, err
	}

	return append(events, StepResponse{
		Text: s.text.String(), ToolCalls: s.sent, FinishReason: finishedWith(s.sent, s.refused, cmp.Or(s.reason, FinishReasonUnknown)), Usage: s.used,
	}), nil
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
