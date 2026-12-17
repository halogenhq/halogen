package assistant

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"iter"
	"log/slog"
	"strings"

	"go.laravel.com/httpclient"
)

// OpenAI is the provider of OpenAI's Responses API. It keeps nothing at
// OpenAI, sends the instructions as the first developer message, where the
// prompt cache reaches them, and sends a step's reasoning items back
// unchanged within a run.
type OpenAI struct {
	apiKey, baseURL, model string
}

// NewOpenAI returns the provider of OpenAI's Responses API, with the key
// apiKey, at https://api.openai.com/v1 and with gpt-6.2-sol unless set.
func NewOpenAI(apiKey string) *OpenAI {
	return &OpenAI{apiKey: apiKey, baseURL: "https://api.openai.com/v1", model: "gpt-6.2-sol"}
}

// BaseURL sets the API's base URL, such as a gateway's.
func (o *OpenAI) BaseURL(url string) *OpenAI {
	o.baseURL = url

	return o
}

// DefaultModel sets the model of a step that names none.
func (o *OpenAI) DefaultModel(model string) *OpenAI {
	o.model = model

	return o
}

// StreamStep sends request to the Responses API and streams its answer.
func (o *OpenAI) StreamStep(ctx context.Context, request StepRequest) iter.Seq2[StepEvent, error] {
	input := []any{}
	if request.Instructions != "" {
		input = append(input, map[string]any{"role": "developer", "content": []any{inputText(request.Instructions)}})
	}
	body := map[string]any{
		"model":  cmp.Or(request.Model, o.model),
		"store":  false,
		"stream": true,
		"input":  append(input, responsesInput(request.Messages)...),
	}
	if request.MaxTokens > 0 {
		body["max_output_tokens"] = request.MaxTokens
	}
	if len(request.Tools) > 0 {
		tools := make([]any, len(request.Tools))
		for i, tool := range request.Tools {
			tools[i] = map[string]any{"type": "function", "name": tool.Name, "description": tool.Description, "parameters": tool.Parameters, "strict": false}
		}
		body["tools"] = tools
	}
	w := wire{
		provider: "openai", url: strings.TrimRight(o.baseURL, "/") + "/responses", key: o.apiKey, body: body,
		headers: map[string]string{"Authorization": "Bearer " + o.apiKey},
	}

	return w.stream(ctx, &responsesStream{calls: map[string]*responsesCall{}})
}

func inputText(text string) map[string]any {
	return map[string]any{"type": "input_text", "text": text}
}

// An earlier step's reasoning items go back before its text and calls.
func responsesInput(messages []Message) []any {
	items := []any{}
	for _, message := range messages {
		switch message.Role {
		case RoleUser:
			content := []any{}
			for _, part := range message.Content {
				if part, ok := part.(TextPart); ok && part.Text != "" {
					content = append(content, inputText(part.Text))
				}
			}
			if len(content) > 0 {
				items = append(items, map[string]any{"role": "user", "content": content})
			}
		case RoleAssistant:
			for _, block := range message.ReplayBlocks {
				items = append(items, block)
			}
			if text := message.text(); text != "" {
				items = append(items, map[string]any{"role": "assistant", "content": []any{map[string]any{"type": "output_text", "text": text}}})
			}
			for _, part := range message.Content {
				if call, ok := part.(ToolCall); ok {
					items = append(items, map[string]any{"type": "function_call", "call_id": call.ID, "name": call.Name, "arguments": arguments(call)})
				}
			}
		case RoleTool:
			for _, part := range message.Content {
				if result, ok := part.(ToolResult); ok {
					items = append(items, map[string]any{"type": "function_call_output", "call_id": result.ID, "output": result.Output})
				}
			}
		}
	}

	return items
}

type responsesEvent struct {
	Type     string         `json:"type"`
	ItemID   string         `json:"item_id"`
	Delta    string         `json:"delta"`
	Item     jsontext.Value `json:"item"`
	Message  string         `json:"message"`
	Response struct {
		Usage *struct {
			InputTokens        int64 `json:"input_tokens"`
			InputTokensDetails struct {
				CachedTokens int64 `json:"cached_tokens"`
			} `json:"input_tokens_details"`
			OutputTokens        int64 `json:"output_tokens"`
			OutputTokensDetails struct {
				ReasoningTokens int64 `json:"reasoning_tokens"`
			} `json:"output_tokens_details"`
		} `json:"usage"`
		IncompleteDetails struct {
			Reason string `json:"reason"`
		} `json:"incomplete_details"`
		Error struct {
			Message string `json:"message"`
		} `json:"error"`
	} `json:"response"`
}

type responsesItem struct {
	Type      string `json:"type"`
	ID        string `json:"id"`
	CallID    string `json:"call_id"`
	Name      string `json:"name"`
	Arguments string `json:"arguments"`
}

type responsesCall struct {
	id, name  string
	arguments strings.Builder
}

type responsesStream struct {
	// calls are the function calls whose arguments arrive, by their item's
	// ID.
	calls   map[string]*responsesCall
	text    strings.Builder
	refused bool
	done    []ToolCall
	replays []jsontext.Value
}

func (s *responsesStream) decode(event httpclient.Event) ([]StepEvent, bool, error) {
	var read responsesEvent
	if err := json.Unmarshal([]byte(event.Data), &read); err != nil {
		return nil, false, err
	}
	switch read.Type {
	case "response.output_text.delta", "response.refusal.delta":
		s.refused = s.refused || read.Type == "response.refusal.delta"
		s.text.WriteString(read.Delta)

		return []StepEvent{TextDelta{Delta: read.Delta}}, false, nil
	case "response.output_item.added":
		var item responsesItem
		if err := json.Unmarshal(read.Item, &item); err != nil {
			return nil, false, err
		}
		if item.Type == "function_call" {
			s.calls[item.ID] = &responsesCall{id: item.CallID, name: item.Name}
		}
	case "response.function_call_arguments.delta":
		if call := s.calls[read.ItemID]; call != nil {
			call.arguments.WriteString(read.Delta)
		}
	case "response.output_item.done":
		var item responsesItem
		if err := json.Unmarshal(read.Item, &item); err != nil {
			return nil, false, err
		}
		switch item.Type {
		case "reasoning":
			s.replays = append(s.replays, read.Item.Clone())
		case "function_call":
			streamed := s.calls[item.ID]
			delete(s.calls, item.ID)
			if streamed != nil && item.Arguments == "" {
				item.Arguments = streamed.arguments.String()
			}
			arguments, err := parsedArguments(item.Arguments)
			if err != nil {
				return nil, false, err
			}
			call := ToolCall{ID: item.CallID, Name: item.Name, Arguments: arguments}
			s.done = append(s.done, call)

			return []StepEvent{call}, false, nil
		}
	case "response.completed", "response.incomplete":
		var events []StepEvent
		var used Usage
		if usage := read.Response.Usage; usage != nil {
			used = Usage{
				InputTokens: usage.InputTokens, OutputTokens: usage.OutputTokens,
				CacheReadInputTokens: usage.InputTokensDetails.CachedTokens, ReasoningTokens: usage.OutputTokensDetails.ReasoningTokens,
			}
			events = append(events, used)
		}
		reason := FinishReasonStop
		if read.Type == "response.incomplete" {
			reason = openAIReason(read.Response.IncompleteDetails.Reason)
		}

		return append(events, StepResponse{
			Text: s.text.String(), ToolCalls: s.done, FinishReason: finishedWith(s.done, s.refused, reason), Usage: used, ReplayBlocks: s.replays,
		}), true, nil
	case "response.failed":
		return nil, false, streamError(read.Response.Error.Message, "the response failed")
	case "error":
		return nil, false, streamError(read.Message, "the stream failed")
	}

	return nil, false, nil
}

func (s *responsesStream) ended() ([]StepEvent, error) {
	return nil, errUnended
}

func openAIReason(reason string) FinishReason {
	switch reason {
	case "stop":
		return FinishReasonStop
	case "tool_calls":
		return FinishReasonToolCalls
	case "length", "max_output_tokens":
		return FinishReasonLength
	case "content_filter":
		return FinishReasonContentFilter
	}

	return FinishReasonUnknown
}

// finishedWith is why a step of an OpenAI wire ended: its tool calls, else a
// refusal, else the reason that the provider gave.
func finishedWith(calls []ToolCall, refused bool, reason FinishReason) FinishReason {
	switch {
	case len(calls) > 0:
		return FinishReasonToolCalls
	case refused:
		return FinishReasonContentFilter
	}

	return reason
}

// String shows the provider without its key.
func (o *OpenAI) String() string { return withoutKey("OpenAI", o.baseURL, o.model) }

// GoString shows the provider without its key, for %#v.
func (o *OpenAI) GoString() string { return o.String() }

// LogValue logs the provider without its key.
func (o *OpenAI) LogValue() slog.Value { return slog.StringValue(o.String()) }
