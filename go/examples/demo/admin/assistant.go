package admin

import (
	"context"
	_ "embed"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"iter"
	"regexp"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/lang"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/i18n"

	"demo/models"
)

// Conversations keeps the staff's conversations with the newsroom's
// assistant.
var Conversations = assistant.NewConversations("halogen_conversations")

// Screens keeps the screens that the staff save from the assistant's
// answers, which editors share with the newsroom.
var Screens = assistant.NewScreens("halogen_screens")

// The questions that the public demo's assistant answers without a model, a
// copy of conformance/assistant/script.json, which both Forges answer alike,
// in the words of each language's lang file.
//
//go:embed script.json
var scriptJSON []byte

// What the script says at a step.
type step struct {
	Say string `json:"say"`
	// One is what it says in the singular, and Count the {n/pointer} of the
	// number that picks between the two.
	One   string `json:"one"`
	Count string `json:"count"`
}

type script struct {
	Questions []struct {
		// Ask is the question in English, which a message matches in any
		// language.
		Ask string `json:"ask"`
		// Roles are those that may run the question and are offered it.
		Roles []models.Role `json:"roles"`
		Steps []struct {
			step
			Calls []struct {
				Tool string `json:"tool"`
				// When is the {n/pointer} of a number that leaves the call out
				// at 0, as the count of an empty list.
				When  string         `json:"when"`
				Input jsontext.Value `json:"input"`
			} `json:"calls"`
			// None is what the script says in place of the step, and ends with,
			// once each of its calls is left out.
			None string `json:"none"`
		} `json:"steps"`
	} `json:"questions"`
	// Discussion is the one question that the script answers in a record's
	// discussion, where it has no tools.
	Discussion struct {
		Ask       string `json:"ask"`
		Say       string `json:"say"`
		None      string `json:"none"`
		Otherwise string `json:"otherwise"`
	} `json:"discussion"`
	Otherwise     string `json:"otherwise"`
	OtherwiseNone string `json:"otherwiseNone"`
	// Failed is the answer to a failed call, by the code of its error, or
	// else under default.
	Failed       map[string]string `json:"failed"`
	Declined     string            `json:"declined"`
	DeclinedSome string            `json:"declinedSome"`
}

// Scripted is the demo's provider: it answers the questions of its script
// with real tool calls, and words its answers from what they returned, so
// that the public demo runs without a key.
type Scripted struct {
	script script
	// role is the user's, whose questions the script's fallback lists.
	role models.Role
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
// at, or says what the script knows, in the language of ctx's request.
func (s *Scripted) StreamStep(ctx context.Context, request assistant.StepRequest) iter.Seq2[assistant.StepEvent, error] {
	return func(yield func(assistant.StepEvent, error) bool) {
		read := s.read(ctx, request.Messages)
		text := ""
		var calls []assistant.ToolCall
		switch {
		case len(request.Tools) == 0:
			text = s.discuss(ctx, request.Messages)
		case read.asked < 0 && read.users > 0:
			text = s.otherwise(ctx)
		case read.asked < 0:
		case read.failed:
			text = lang.Get(ctx, s.failure(read.failure))
		case read.declined > 0 && read.declined == read.answered:
			text = lang.Get(ctx, s.script.Declined)
		case read.declined > 0:
			text = lang.Get(ctx, s.script.DeclinedSome)
		case read.taken < len(s.script.Questions[read.asked].Steps):
			step := s.script.Questions[read.asked].Steps[read.taken]
			if step.Say != "" {
				text = fill(step.words(ctx, read.outputs), read.outputs)
			}
			for i, call := range step.Calls {
				if count, ok := lookUp(call.When, read.outputs); ok && count == 0.0 {
					continue
				}
				arguments, err := resolve(ctx, call.Input, read.outputs)
				if err != nil {
					yield(nil, err)
					return
				}
				// Each step numbers its calls from 0 again, as some endpoints do: the panel names the calls itself.
				calls = append(calls, assistant.ToolCall{ID: fmt.Sprintf("call_%d", i), Name: call.Tool, Arguments: arguments})
			}
			if len(step.Calls) > 0 && len(calls) == 0 {
				text = lang.Get(ctx, step.None)
			}
		}
		reason := assistant.FinishReasonStop
		// The words come in two deltas, the first half of them, then a space and the rest, which the HTTP cases compare.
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

// Live is a model, whose step the script answers once the model refuses it
// as rate-limited, out of credits, overloaded or unreachable, as
// assistant.IsFailoverable reads it, and as the Rust Forge's SDK fails over.
// The turn's first such step opens with a line that says so. A turn whose
// steps the model had begun ends there instead, with a line that asks for the
// question again in a minute.
type Live struct {
	model  assistant.TextProvider
	script *Scripted
}

// NewLive returns model, with script in its place while it's busy.
func NewLive(model assistant.TextProvider, script *Scripted) *Live {
	return &Live{model: model, script: script}
}

// StreamStep asks the model, or the script once the model refused the step
// before it answered anything. A wait that the provider asks for before it
// tries again is such a refusal too: the script answers at once, as the Rust
// Forge's SDK fails over without the wait.
func (l *Live) StreamStep(ctx context.Context, request assistant.StepRequest) iter.Seq2[assistant.StepEvent, error] {
	return func(yield func(assistant.StepEvent, error) bool) {
		answered := false
		for event, err := range l.model.StreamStep(ctx, request) {
			_, waits := event.(assistant.Wait)
			if !answered && (waits || err != nil && assistant.IsFailoverable(err)) {
				l.busy(ctx, request, yield)
				return
			}
			answered = true
			if !yield(event, err) {
				return
			}
		}
	}
}

// busy yields the script's step in the model's place: the turn read from the
// script's own steps once it answers the turn, or else from its question,
// under the line that says that the model is busy. A turn whose steps the
// model had begun gets that line and a request to ask again in a minute.
func (l *Live) busy(ctx context.Context, request assistant.StepRequest, yield func(assistant.StepEvent, error) bool) {
	note := lang.Get(ctx, "The live model is busy, so the demo's script answers this one.")
	if scripted, ok := scriptedSince(request.Messages, note); ok {
		request.Messages = scripted
		for event, err := range l.script.StreamStep(ctx, request) {
			if !yield(event, err) {
				return
			}
		}
		return
	}
	asked := turnOf(request.Messages)
	if len(asked) < len(request.Messages) {
		text := note + "\n\n" + lang.Get(ctx, "The model had already started on this question, so ask it again in a minute for its full answer.")
		if yield(assistant.TextDelta{Delta: text}, nil) {
			yield(assistant.StepResponse{Text: text, FinishReason: assistant.FinishReasonStop}, nil)
		}
		return
	}
	request.Messages = asked
	l.noted(ctx, request, note, yield)
}

// noted yields the script's step under note, which opens its text.
func (l *Live) noted(ctx context.Context, request assistant.StepRequest, note string, yield func(assistant.StepEvent, error) bool) {
	var events []assistant.StepEvent
	saysMore := false
	for event, err := range l.script.StreamStep(ctx, request) {
		if err != nil {
			yield(nil, err)
			return
		}
		if response, ok := event.(assistant.StepResponse); ok {
			response.Text = strings.TrimSpace(note + "\n\n" + response.Text)
			event = response
		}
		_, isText := event.(assistant.TextDelta)
		saysMore = saysMore || isText
		events = append(events, event)
	}
	opening := note
	if saysMore {
		opening += "\n\n"
	}
	if !yield(assistant.TextDelta{Delta: opening}, nil) {
		return
	}
	for _, event := range events {
		if !yield(event, nil) {
			return
		}
	}
}

// turnOf is the messages up to the last user message, without the steps that
// the model took since.
func turnOf(messages []assistant.Message) []assistant.Message {
	for i := len(messages) - 1; i >= 0; i-- {
		if messages[i].Role == assistant.RoleUser {
			return messages[:i+1]
		}
	}

	return messages
}

// scriptedSince is the turn's messages as the script reads them once it
// answers the turn: those before the model's steps that it replaced, then its
// own, whose first opens with note. It's false while the model answers.
func scriptedSince(messages []assistant.Message, note string) ([]assistant.Message, bool) {
	asked := len(turnOf(messages)) - 1
	if asked < 0 || messages[asked].Role != assistant.RoleUser {
		return nil, false
	}
	for i := asked + 1; i < len(messages); i++ {
		if messages[i].Role == assistant.RoleAssistant && strings.HasPrefix(textOf(messages[i]), note) {
			return append(slices.Clone(messages[:asked+1]), messages[i:]...), true
		}
	}

	return nil, false
}

// textOf is the text of a message's text parts.
func textOf(message assistant.Message) string {
	var text strings.Builder
	for _, part := range message.Content {
		if words, ok := part.(assistant.TextPart); ok {
			text.WriteString(words.Text)
		}
	}

	return text.String()
}

// asked is what the conversation's messages tell the script: the question of the last user message, the steps that
// its answer took, the outputs of its calls in order, whether one failed and its error's code, how many calls the last
// step made and how many of them the user declined, and how many user messages there are.
type asked struct {
	asked, taken, users int
	outputs             []jsontext.Value
	failed              bool
	failure             string
	answered, declined  int
}

func (s *Scripted) read(ctx context.Context, messages []assistant.Message) asked {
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
		if !slices.Contains(question.Roles, s.role) {
			continue
		}
		words := strings.TrimSpace(lang.Get(ctx, question.Ask))
		for _, part := range messages[last].Content {
			text, ok := part.(assistant.TextPart)
			said := strings.TrimSpace(strings.SplitN(text.Text, "\n\n<context>", 2)[0])
			if ok && (strings.EqualFold(said, words) || strings.EqualFold(said, strings.TrimSpace(question.Ask))) {
				read.asked = i
			}
		}
	}
	for _, message := range messages[last+1:] {
		switch message.Role {
		case assistant.RoleAssistant:
			read.taken++
		case assistant.RoleTool:
			read.answered, read.declined = 0, 0
			for _, part := range message.Content {
				if result, ok := part.(assistant.ToolResult); ok {
					read.outputs = append(read.outputs, jsontext.Value(result.Output))
					read.answered++
					if result.Denied {
						read.declined++
					} else if result.Failed && !read.failed {
						read.failed, read.failure = true, codeOf(result.Output)
					}
				}
			}
		}
	}

	return read
}

// Screen is the screen that the script shows under title in the locale of
// ctx, as show-screen takes it.
func Screen(ctx context.Context, title string) (jsontext.Value, bool) {
	for _, question := range NewScripted().script.Questions {
		for _, step := range question.Steps {
			for _, call := range step.Calls {
				if call.Tool != "show-screen" {
					continue
				}
				input, err := resolve(ctx, call.Input, nil)
				var shown struct {
					Title string `json:"title"`
				}
				if err == nil && json.Unmarshal(input, &shown) == nil && shown.Title == title {
					return input, true
				}
			}
		}
	}

	return nil, false
}

// discuss lists what a record's discussion asks, by its question marks.
func (s *Scripted) discuss(ctx context.Context, messages []assistant.Message) string {
	script := s.script.Discussion
	if len(messages) == 0 {
		return ""
	}
	question, thread, _ := strings.Cut(textOf(messages[len(messages)-1]), "\n\n<context>\n")
	question = strings.TrimSpace(question)
	for _, name := range []string{lang.Get(ctx, "Assistant"), "Assistant"} {
		if mention := "@" + name; len(question) >= len(mention) && strings.EqualFold(question[:len(mention)], mention) {
			question = strings.TrimLeft(question[len(mention):], " ,:")
			break
		}
	}
	if !strings.EqualFold(question, lang.Get(ctx, script.Ask)) && !strings.EqualFold(question, script.Ask) {
		return lang.Get(ctx, script.Otherwise)
	}
	var asks []string
	for line := range strings.Lines(thread) {
		var said struct {
			Author *string `json:"author"`
			Text   string  `json:"text"`
		}
		if json.Unmarshal([]byte(line), &said) != nil || !strings.Contains(said.Text, "?") {
			continue
		}
		author := lang.Get(ctx, "Former user")
		if said.Author != nil {
			author = *said.Author
		}
		asks = append(asks, "- **"+author+"**: "+said.Text)
	}
	if len(asks) == 0 {
		return lang.Get(ctx, script.None)
	}

	return lang.Get(ctx, script.Say, "messages", strings.Join(asks, "\n"))
}

func (s *Scripted) otherwise(ctx context.Context) string {
	var asks []string
	for _, ask := range s.questionsOf(s.role) {
		asks = append(asks, lang.Get(ctx, ask))
	}
	if len(asks) == 0 {
		return lang.Get(ctx, s.script.OtherwiseNone)
	}

	return lang.Get(ctx, s.script.Otherwise, "questions", "- "+strings.Join(asks, "\n- "))
}

// For is the provider that answers user, whose fallback lists the questions
// that their role may ask.
func (s *Scripted) For(user *models.User) *Scripted {
	answering := *s
	answering.role = ""
	if user != nil {
		answering.role = user.Role
	}

	return &answering
}

// QuestionsFor are the questions that an empty conversation suggests to
// user, those that their role may run, in the user's language.
func (s *Scripted) QuestionsFor(user *models.User) []i18n.Label {
	if user == nil {
		return nil
	}
	var questions []i18n.Label
	for _, ask := range s.questionsOf(user.Role) {
		questions = append(questions, i18n.LabelOf(ask))
	}

	return questions
}

func (s *Scripted) questionsOf(role models.Role) []string {
	var asks []string
	for _, question := range s.script.Questions {
		if slices.Contains(question.Roles, role) {
			asks = append(asks, question.Ask)
		}
	}

	return asks
}

// words are the step's words in the language of ctx, in the plural form of
// the number at its count when it names one.
func (s step) words(ctx context.Context, outputs []jsontext.Value) string {
	if s.Count == "" {
		return lang.Get(ctx, s.Say)
	}
	number, _ := lookUp(s.Count, outputs)
	n, _ := number.(float64)

	return lang.Choice(ctx, int(n), s.One, s.Say)
}

// codeOf is the code of a failed call's error, which its JSON holds, or
// nothing. Its message is the panel's words for the model, which the answer
// never quotes.
func codeOf(output string) string {
	var failed struct {
		Error string `json:"error"`
	}
	if json.Unmarshal([]byte(output), &failed) != nil {
		return ""
	}

	return failed.Error
}

// failure is the answer to a call that failed with code.
func (s *Scripted) failure(code string) string {
	if words, ok := s.script.Failed[code]; ok {
		return words
	}

	return s.script.Failed["default"]
}

var placeholder = regexp.MustCompile(`\{(\d+)(/[^}]*)\}`)

// fill puts in text the value at each {n/pointer} of the n-th call's output.
func fill(text string, outputs []jsontext.Value) string {
	return placeholder.ReplaceAllStringFunc(text, func(found string) string {
		value, ok := lookUp(found, outputs)
		if !ok {
			return found
		}

		return fmt.Sprint(value)
	})
}

// resolve gives a call's input the values of the earlier calls' outputs that it names: a string that is {n/pointer}
// alone becomes the value there, and { "$each": "{n/pointer}", "key": k, "value": v } an object of each listed item's
// k field to its v field.
func resolve(ctx context.Context, input jsontext.Value, outputs []jsontext.Value) (jsontext.Value, error) {
	var value any
	if err := json.Unmarshal(input, &value); err != nil {
		return nil, err
	}
	resolved, err := resolveValue(ctx, value, outputs)
	if err != nil {
		return nil, err
	}

	return json.Marshal(resolved, json.Deterministic(true))
}

func resolveValue(ctx context.Context, value any, outputs []jsontext.Value) (any, error) {
	switch current := value.(type) {
	case string:
		if placeholder.FindString(current) != current {
			return current, nil
		}
		found, ok := lookUp(current, outputs)
		if !ok {
			return nil, fmt.Errorf("the demo's assistant script names %s, which no earlier call's output holds", current)
		}
		return found, nil
	case []any:
		for i, item := range current {
			var err error
			if current[i], err = resolveValue(ctx, item, outputs); err != nil {
				return nil, err
			}
		}
		return current, nil
	case map[string]any:
		if words, ok := current["$words"].(string); ok {
			return lang.Get(ctx, words), nil
		}
		if each, ok := current["$each"].(string); ok {
			key, _ := current["key"].(string)
			field, _ := current["value"].(string)
			items, found := lookUp(each, outputs)
			list, isList := items.([]any)
			if !found || !isList {
				return nil, fmt.Errorf("the demo's assistant script takes each of %s, which no earlier call's output lists", each)
			}
			byKey := map[string]any{}
			for _, item := range list {
				if fields, ok := item.(map[string]any); ok {
					byKey[fmt.Sprint(fields[key])] = fields[field]
				}
			}
			return byKey, nil
		}
		for name, item := range current {
			var err error
			if current[name], err = resolveValue(ctx, item, outputs); err != nil {
				return nil, err
			}
		}
		return current, nil
	default:
		return value, nil
	}
}

// lookUp finds the value of a {n/pointer}, whose * takes each item of a list.
func lookUp(name string, outputs []jsontext.Value) (any, bool) {
	parts := placeholder.FindStringSubmatch(name)
	if parts == nil {
		return nil, false
	}
	n, err := strconv.Atoi(parts[1])
	if err != nil || n >= len(outputs) {
		return nil, false
	}
	var value any
	if json.Unmarshal(outputs[n], &value) != nil {
		return nil, false
	}

	return walk(value, strings.Split(strings.TrimPrefix(parts[2], "/"), "/"))
}

func walk(value any, tokens []string) (any, bool) {
	if len(tokens) == 0 || tokens[0] == "" && len(tokens) == 1 {
		return value, true
	}
	token, rest := tokens[0], tokens[1:]
	switch current := value.(type) {
	case map[string]any:
		next, ok := current[token]
		if !ok {
			return nil, false
		}
		return walk(next, rest)
	case []any:
		if token == "*" {
			each := make([]any, 0, len(current))
			for _, item := range current {
				found, ok := walk(item, rest)
				if !ok {
					return nil, false
				}
				each = append(each, found)
			}
			return each, true
		}
		index, err := strconv.Atoi(token)
		if err != nil || index < 0 || index >= len(current) {
			return nil, false
		}
		return walk(current[index], rest)
	default:
		return nil, false
	}
}
