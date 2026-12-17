package admin

import (
	"context"
	_ "embed"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"iter"
	"regexp"
	"strconv"
	"strings"

	"halogenhq.dev/halogen/assistant"
)

// Conversations keeps the staff's conversations with the newsroom's
// assistant.
var Conversations = assistant.NewConversations("halogen_conversations")

// Screens keeps the screens that the staff save from the assistant's
// answers, which editors share with the newsroom.
var Screens = assistant.NewScreens("halogen_screens")

// The questions that the public demo's assistant answers without a model, a
// copy of conformance/assistant/script.json, which both Forges answer alike.
//
//go:embed script.json
var scriptJSON []byte

type script struct {
	Questions []struct {
		Ask   string `json:"ask"`
		Steps []struct {
			Text  string `json:"text"`
			Calls []struct {
				Tool  string         `json:"tool"`
				Input jsontext.Value `json:"input"`
			} `json:"calls"`
		} `json:"steps"`
	} `json:"questions"`
	Otherwise string `json:"otherwise"`
	Failed    string `json:"failed"`
}

// Scripted is the demo's provider: it answers the questions of its script
// with real tool calls, and words its answers from what they returned, so
// that the public demo runs without a key.
type Scripted struct {
	script script
}

// NewScripted returns the provider of the script that the demo embeds.
func NewScripted() *Scripted {
	var read script
	if err := json.Unmarshal(scriptJSON, &read); err != nil {
		panic(fmt.Sprintf("the demo's assistant script: %v", err))
	}

	return &Scripted{script: read}
}

// StreamStep answers the step that the question of the last user message is
// at, or says what the script knows.
func (s *Scripted) StreamStep(_ context.Context, request assistant.StepRequest) iter.Seq2[assistant.StepEvent, error] {
	return func(yield func(assistant.StepEvent, error) bool) {
		asked, taken, outputs, failure := s.read(request.Messages)
		text := s.otherwise()
		var calls []assistant.ToolCall
		switch {
		case failure != "":
			text = strings.ReplaceAll(s.script.Failed, "{error}", failure)
		case asked >= 0 && taken < len(s.script.Questions[asked].Steps):
			step := s.script.Questions[asked].Steps[taken]
			text = fill(step.Text, outputs)
			for i, call := range step.Calls {
				calls = append(calls, assistant.ToolCall{ID: fmt.Sprintf("call-%d-%d", taken, i), Name: call.Tool, Arguments: call.Input})
			}
		case asked >= 0:
			text = ""
		}
		reason := assistant.FinishReasonStop
		if text != "" && !yield(assistant.TextDelta{Delta: text}, nil) {
			return
		}
		for _, call := range calls {
			if !yield(call, nil) {
				return
			}
			reason = assistant.FinishReasonToolCalls
		}
		yield(assistant.StepResponse{Text: text, ToolCalls: calls, FinishReason: reason}, nil)
	}
}

// read finds the question of the last user message, the steps that its run
// took, the outputs of the run's calls in order, and the error of the first
// call since the question that failed or was declined.
func (s *Scripted) read(messages []assistant.Message) (int, int, []jsontext.Value, string) {
	last := -1
	for i, message := range messages {
		if message.Role == assistant.RoleUser {
			last = i
		}
	}
	if last < 0 {
		return -1, 0, nil, ""
	}
	asked := -1
	for i, question := range s.script.Questions {
		for _, part := range messages[last].Content {
			if text, ok := part.(assistant.TextPart); ok && strings.EqualFold(strings.TrimSpace(text.Text), strings.TrimSpace(question.Ask)) {
				asked = i
			}
		}
	}
	taken, failure := 0, ""
	var outputs []jsontext.Value
	for _, message := range messages[last+1:] {
		switch message.Role {
		case assistant.RoleAssistant:
			taken++
		case assistant.RoleTool:
			for _, part := range message.Content {
				if result, ok := part.(assistant.ToolResult); ok {
					outputs = append(outputs, jsontext.Value(result.Output))
					if (result.Failed || result.Denied) && failure == "" {
						failure = errorOf(result.Output)
					}
				}
			}
		}
	}

	return asked, taken, outputs, failure
}

func (s *Scripted) otherwise() string {
	asks := make([]string, len(s.script.Questions))
	for i, question := range s.script.Questions {
		asks[i] = question.Ask
	}

	return strings.ReplaceAll(s.script.Otherwise, "{questions}", strings.Join(asks, ", "))
}

// errorOf is a failed call's message, which its JSON holds, or its text.
func errorOf(output string) string {
	var failed struct {
		Message string `json:"message"`
	}
	if json.Unmarshal([]byte(output), &failed) == nil && failed.Message != "" {
		return failed.Message
	}

	return output
}

var placeholder = regexp.MustCompile(`\{(\d+)(/[^}]*)\}`)

// fill puts in text the value at each {n/pointer} of the n-th call's output.
func fill(text string, outputs []jsontext.Value) string {
	return placeholder.ReplaceAllStringFunc(text, func(found string) string {
		parts := placeholder.FindStringSubmatch(found)
		n, err := strconv.Atoi(parts[1])
		if err != nil || n >= len(outputs) {
			return found
		}
		var value any
		if json.Unmarshal(outputs[n], &value) != nil {
			return found
		}
		for _, token := range strings.Split(strings.TrimPrefix(parts[2], "/"), "/") {
			switch current := value.(type) {
			case map[string]any:
				value = current[token]
			case []any:
				index, err := strconv.Atoi(token)
				if err != nil || index >= len(current) {
					return found
				}
				value = current[index]
			default:
				return found
			}
		}

		return fmt.Sprint(value)
	})
}
