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

// The API version whose Messages API the provider speaks.
const anthropicVersion = "2026-10-21"

// Anthropic's most output tokens that a streamed request asks for, below
// every current model's limit.
const anthropicMaxTokens = 64000

var ephemeral = map[string]string{"type": "ephemeral"}

// Anthropic is the provider of Anthropic's Messages API. The instructions
// and the request carry cache_control, so that each step reads the
// conversation so far from the prompt cache, and a step's thinking blocks go
// back unchanged within a run.
type Anthropic struct {
	apiKey, baseURL, model string
}

// NewAnthropic returns the provider of Anthropic's Messages API, with the key
// apiKey, at https://api.anthropic.com/v1 and with claude-sonnet-5-5 unless
// set.
func NewAnthropic(apiKey string) *Anthropic {
	return &Anthropic{apiKey: apiKey, baseURL: "https://api.anthropic.com/v1", model: "claude-sonnet-5-5"}
}

// BaseURL sets the API's base URL, such as a gateway's.
func (a *Anthropic) BaseURL(url string) *Anthropic {
	a.baseURL = url

	return a
}

// DefaultModel sets the model of a step that names none.
func (a *Anthropic) DefaultModel(model string) *Anthropic {
	a.model = model

	return a
}

// StreamStep sends request to the Messages API and streams its answer.
func (a *Anthropic) StreamStep(ctx context.Context, request StepRequest) iter.Seq2[StepEvent, error] {
	body := map[string]any{
		"model":         cmp.Or(request.Model, a.model),
		"max_tokens":    cmp.Or(request.MaxTokens, anthropicMaxTokens),
		"stream":        true,
		"cache_control": ephemeral,
		"messages":      anthropicMessages(request.Messages),
	}
	if request.Instructions != "" {
		body["system"] = []any{map[string]any{"type": "text", "text": request.Instructions, "cache_control": ephemeral}}
	}
	if len(request.Tools) > 0 {
		tools := make([]any, len(request.Tools))
		for i, tool := range request.Tools {
			tools[i] = map[string]any{"name": tool.Name, "description": tool.Description, "input_schema": tool.Parameters}
		}
		body["tools"] = tools
	}
	w := wire{
		provider: "anthropic", url: strings.TrimRight(a.baseURL, "/") + "/messages", key: a.apiKey, body: body,
		headers: map[string]string{"Authorization": "Bearer " + a.apiKey, "anthropic-version": anthropicVersion},
	}

	return w.stream(ctx, &anthropicStream{blocks: map[int]*anthropicBlock{}})
}

// A tool's results go back in a user message, and an earlier step's replay
// blocks before its text and calls.
func anthropicMessages(messages []Message) []any {
	sent := []any{}
	for _, message := range messages {
		content := []any{}
		if message.Role == RoleAssistant {
			for _, block := range message.ReplayBlocks {
				content = append(content, block)
			}
		}
		for _, part := range message.Content {
			switch part := part.(type) {
			case TextPart:
				if part.Text != "" {
					content = append(content, map[string]any{"type": "text", "text": part.Text})
				}
			case ToolCall:
				content = append(content, map[string]any{"type": "tool_use", "id": part.ID, "name": part.Name, "input": jsontext.Value(arguments(part))})
			case ToolResult:
				result := map[string]any{"type": "tool_result", "tool_use_id": part.ID, "content": part.Output}
				if part.Failed || part.Denied {
					result["is_error"] = true
				}
				content = append(content, result)
			}
		}
		if len(content) == 0 {
			continue
		}
		role := "user"
		if message.Role == RoleAssistant {
			role = "assistant"
		}
		sent = append(sent, map[string]any{"role": role, "content": content})
	}

	return sent
}

type anthropicEvent struct {
	Type    string `json:"type"`
	Index   int    `json:"index"`
	Message struct {
		Usage *anthropicUsage `json:"usage"`
	} `json:"message"`
	ContentBlock jsontext.Value `json:"content_block"`
	Delta        struct {
		Type        string `json:"type"`
		Text        string `json:"text"`
		PartialJSON string `json:"partial_json"`
		Thinking    string `json:"thinking"`
		Signature   string `json:"signature"`
		StopReason  string `json:"stop_reason"`
	} `json:"delta"`
	Usage *anthropicUsage `json:"usage"`
	Error struct {
		Message string `json:"message"`
	} `json:"error"`
}

type anthropicUsage struct {
	InputTokens   *int64 `json:"input_tokens"`
	CacheCreation *int64 `json:"cache_creation_input_tokens"`
	CacheRead     *int64 `json:"cache_read_input_tokens"`
	OutputTokens  *int64 `json:"output_tokens"`
}

type anthropicBlock struct {
	kind, id, name             string
	input, thinking, signature strings.Builder
}

type anthropicStream struct {
	blocks map[int]*anthropicBlock
	// usage is the latest of each count, which an event may leave out.
	usage   anthropicUsage
	reason  string
	text    strings.Builder
	calls   []ToolCall
	replays []jsontext.Value
}

func (s *anthropicStream) decode(event httpclient.Event) ([]StepEvent, bool, error) {
	var read anthropicEvent
	if err := json.Unmarshal([]byte(event.Data), &read); err != nil {
		return nil, false, err
	}
	switch read.Type {
	case "message_start":
		return s.count(read.Message.Usage), false, nil
	case "content_block_start":
		var block struct {
			Type string `json:"type"`
			ID   string `json:"id"`
			Name string `json:"name"`
		}
		if err := json.Unmarshal(read.ContentBlock, &block); err != nil {
			return nil, false, err
		}
		if block.Type == "redacted_thinking" {
			s.replays = append(s.replays, read.ContentBlock.Clone())
		}
		s.blocks[read.Index] = &anthropicBlock{kind: block.Type, id: block.ID, name: block.Name}
	case "content_block_delta":
		block := s.blocks[read.Index]
		if block == nil {
			return nil, false, nil
		}
		switch read.Delta.Type {
		case "text_delta":
			s.text.WriteString(read.Delta.Text)

			return []StepEvent{TextDelta{Delta: read.Delta.Text}}, false, nil
		case "input_json_delta":
			block.input.WriteString(read.Delta.PartialJSON)
		case "thinking_delta":
			block.thinking.WriteString(read.Delta.Thinking)
		case "signature_delta":
			block.signature.WriteString(read.Delta.Signature)
		}
	case "content_block_stop":
		block := s.blocks[read.Index]
		delete(s.blocks, read.Index)
		if block == nil {
			return nil, false, nil
		}
		switch block.kind {
		case "tool_use":
			arguments, err := parsedArguments(block.input.String())
			if err != nil {
				return nil, false, err
			}
			call := ToolCall{ID: block.id, Name: block.name, Arguments: arguments}
			s.calls = append(s.calls, call)

			return []StepEvent{call}, false, nil
		case "thinking":
			if block.signature.Len() > 0 {
				replay, err := json.Marshal(map[string]string{"type": "thinking", "thinking": block.thinking.String(), "signature": block.signature.String()})
				if err != nil {
					return nil, false, err
				}
				s.replays = append(s.replays, replay)
			}
		}
	case "message_delta":
		if read.Delta.StopReason != "" {
			s.reason = read.Delta.StopReason
		}

		return s.count(read.Usage), false, nil
	case "message_stop":
		return []StepEvent{StepResponse{
			Text: s.text.String(), ToolCalls: s.calls, FinishReason: anthropicReason(s.reason), Usage: s.used(), ReplayBlocks: s.replays,
		}}, true, nil
	case "error":
		return nil, false, streamError(read.Error.Message, "the stream failed")
	}

	return nil, false, nil
}

func (s *anthropicStream) ended() ([]StepEvent, error) {
	return nil, errUnended
}

// count keeps the counts that usage holds, and gives them.
func (s *anthropicStream) count(usage *anthropicUsage) []StepEvent {
	if usage == nil {
		return nil
	}
	for _, count := range []struct{ to, from **int64 }{
		{&s.usage.InputTokens, &usage.InputTokens}, {&s.usage.CacheCreation, &usage.CacheCreation},
		{&s.usage.CacheRead, &usage.CacheRead}, {&s.usage.OutputTokens, &usage.OutputTokens},
	} {
		if *count.from != nil {
			*count.to = *count.from
		}
	}

	return []StepEvent{s.used()}
}

// Anthropic counts the prompt cache's tokens apart from the other input.
func (s *anthropicStream) used() Usage {
	value := func(count *int64) int64 {
		if count == nil {
			return 0
		}

		return *count
	}
	read, written := value(s.usage.CacheRead), value(s.usage.CacheCreation)

	return Usage{
		InputTokens: value(s.usage.InputTokens) + read + written, OutputTokens: value(s.usage.OutputTokens),
		CacheReadInputTokens: read, CacheWriteInputTokens: written,
	}
}

func anthropicReason(reason string) FinishReason {
	switch reason {
	case "end_turn", "stop_sequence":
		return FinishReasonStop
	case "tool_use":
		return FinishReasonToolCalls
	case "max_tokens", "model_context_window_exceeded":
		return FinishReasonLength
	case "refusal":
		return FinishReasonContentFilter
	}

	return FinishReasonUnknown
}

// String shows the provider without its key.
func (a *Anthropic) String() string { return withoutKey("Anthropic", a.baseURL, a.model) }

// GoString shows the provider without its key, for %#v.
func (a *Anthropic) GoString() string { return a.String() }

// LogValue logs the provider without its key.
func (a *Anthropic) LogValue() slog.Value { return slog.StringValue(a.String()) }
