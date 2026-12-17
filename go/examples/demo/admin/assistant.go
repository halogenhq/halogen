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
		read := s.read(request.Messages)
		text := ""
		var calls []assistant.ToolCall
		switch {
		case read.asked < 0 && read.users > 0:
			text = s.otherwise()
		case read.asked < 0:
		case read.failure != "":
			text = strings.ReplaceAll(s.script.Failed, "{error}", read.failure)
		case read.taken < len(s.script.Questions[read.asked].Steps):
			step := s.script.Questions[read.asked].Steps[read.taken]
			text = fill(step.Text, read.outputs)
			for i, call := range step.Calls {
				calls = append(calls, assistant.ToolCall{ID: fmt.Sprintf("call-%d-%d", read.users, read.made+i), Name: call.Tool, Arguments: call.Input})
			}
		}
		reason := assistant.FinishReasonStop
		// The words come in two deltas, the first half of them and then a space and the rest, as Rust's script sends them.
		words := strings.Split(text, " ")
		half := (len(words) + 1) / 2
		if text != "" && !yield(assistant.TextDelta{Delta: strings.Join(words[:half], " ")}, nil) {
			return
		}
		if text != "" && half < len(words) && !yield(assistant.TextDelta{Delta: " " + strings.Join(words[half:], " ")}, nil) {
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

// asked is what the conversation's messages tell the script: the question of the last user message, the steps that
// its answer took, the outputs of its calls in order, the error of the first one that failed or was declined, the
// user messages and the calls since the question.
type asked struct {
	asked, taken, users, made int
	outputs                   []jsontext.Value
	failure                   string
}

func (s *Scripted) read(messages []assistant.Message) asked {
	read := asked{asked: -1}
	last := -1
	for i, message := range messages {
		if message.Role == assistant.RoleUser {
			last = i
			read.users++
		}
	}
	if last < 0 {
		return read
	}
	for i, question := range s.script.Questions {
		for _, part := range messages[last].Content {
			text, ok := part.(assistant.TextPart)
			question := strings.TrimSpace(question.Ask)
			if ok && strings.EqualFold(strings.TrimSpace(strings.SplitN(text.Text, "\n\n<context>", 2)[0]), question) {
				read.asked = i
			}
		}
	}
	for _, message := range messages[last+1:] {
		switch message.Role {
		case assistant.RoleAssistant:
			read.taken++
			for _, part := range message.Content {
				if _, ok := part.(assistant.ToolCall); ok {
					read.made++
				}
			}
		case assistant.RoleTool:
			for _, part := range message.Content {
				if result, ok := part.(assistant.ToolResult); ok {
					read.outputs = append(read.outputs, jsontext.Value(result.Output))
					if (result.Failed || result.Denied) && read.failure == "" {
						read.failure = errorOf(result.Output)
					}
				}
			}
		}
	}

	return read
}

func (s *Scripted) otherwise() string {
	return strings.ReplaceAll(s.script.Otherwise, "{questions}", strings.Join(s.Questions(), ", "))
}

// Questions are the questions that the script answers, which an empty
// conversation suggests.
func (s *Scripted) Questions() []string {
	asks := make([]string, len(s.script.Questions))
	for i, question := range s.script.Questions {
		asks[i] = question.Ask
	}

	return asks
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
