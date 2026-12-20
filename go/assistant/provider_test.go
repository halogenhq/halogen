package assistant

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"log/slog"
	"maps"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/httpclient"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"
)

const providerCases = "../../conformance/assistant/providers"

type providerCase struct {
	Provider struct {
		APIKey       string `json:"api_key"`
		BaseURL      string `json:"base_url"`
		DefaultModel string `json:"default_model"`
	} `json:"provider"`
	Request StepRequest `json:"request"`
	Sends   *struct {
		Method  string            `json:"method"`
		URL     string            `json:"url"`
		Headers map[string]string `json:"headers"`
		Body    jsontext.Value    `json:"body"`
	} `json:"sends"`
	Answers []struct {
		Status  int               `json:"status"`
		Headers map[string]string `json:"headers"`
		Body    jsontext.Value    `json:"body"`
		Events  []struct {
			Event   string         `json:"event"`
			Data    jsontext.Value `json:"data"`
			Padding int            `json:"padding"`
		} `json:"events"`
	} `json:"answers"`
	Events []jsontext.Value `json:"events"`
	Error  *struct {
		Status int      `json:"status"`
		Hides  []string `json:"hides"`
	} `json:"error"`
}

func (c providerCase) provider(wire string) TextProvider {
	settings := c.Provider
	switch wire {
	case "anthropic":
		provider := NewAnthropic(settings.APIKey)
		if settings.BaseURL != "" {
			provider.BaseURL(settings.BaseURL)
		}
		if settings.DefaultModel != "" {
			provider.DefaultModel(settings.DefaultModel)
		}

		return provider
	case "openai":
		provider := NewOpenAI(settings.APIKey)
		if settings.BaseURL != "" {
			provider.BaseURL(settings.BaseURL)
		}
		if settings.DefaultModel != "" {
			provider.DefaultModel(settings.DefaultModel)
		}

		return provider
	}

	return NewOpenAICompatible(settings.BaseURL).APIKey(settings.APIKey).DefaultModel(settings.DefaultModel)
}

// answers are what the fake gives in order: a 200's server-sent events, or a
// failure's JSON.
func (c providerCase) answers() []httpclienttest.Answer {
	var answers []httpclienttest.Answer
	for _, answer := range c.Answers {
		var body strings.Builder
		for _, event := range answer.Events {
			if event.Event != "" {
				fmt.Fprintf(&body, "event: %s\n", event.Event)
			}
			// A server-sent event's data is one line.
			compact := event.Data.Clone()
			_ = compact.Compact()
			data := string(compact)
			if event.Data.Kind() == '"' {
				_ = json.Unmarshal(event.Data, &data)
			}
			fmt.Fprintf(&body, "data: %s%s\n\n", data, strings.Repeat(" ", event.Padding))
		}
		response := httpclienttest.Text(body.String()).WithStatus(answer.Status).WithHeader("Content-Type", "text/event-stream")
		if answer.Body != nil {
			response = httpclienttest.JSON(answer.Body).WithStatus(answer.Status)
		}
		for name, value := range answer.Headers {
			response = response.WithHeader(name, value)
		}
		answers = append(answers, response)
	}

	return answers
}

// shown is an event in the cases' form.
func shown(event StepEvent) any {
	calls := func(calls []ToolCall) []any {
		shown := []any{}
		for _, call := range calls {
			shown = append(shown, map[string]any{"id": call.ID, "name": call.Name, "arguments": call.Arguments})
		}

		return shown
	}
	counts := func(usage Usage) map[string]any {
		var counts map[string]any
		encoded, _ := json.Marshal(usage)
		_ = json.Unmarshal(encoded, &counts)

		return counts
	}
	switch event := event.(type) {
	case TextDelta:
		return map[string]any{"type": "text_delta", "delta": event.Delta}
	case ToolCall:
		return map[string]any{"type": "tool_call", "id": event.ID, "name": event.Name, "arguments": event.Arguments}
	case Usage:
		usage := counts(event)
		usage["type"] = "usage"

		return usage
	case StepResponse:
		return map[string]any{
			"type": "finish", "text": event.Text, "tool_calls": calls(event.ToolCalls), "finish_reason": event.FinishReason,
			"usage": counts(event.Usage), "replay_blocks": append([]jsontext.Value{}, event.ReplayBlocks...),
		}
	}

	return nil
}

func canonical(t *testing.T, value any) string {
	t.Helper()
	encoded, err := json.Marshal(value)
	if err != nil {
		t.Fatal(err)
	}
	text := jsontext.Value(encoded)
	if err := text.Canonicalize(); err != nil {
		t.Fatal(err)
	}

	return string(text)
}

func TestEachWireAnswersItsCases(t *testing.T) {
	wires, err := os.ReadDir(providerCases)
	if err != nil {
		t.Fatal(err)
	}
	for _, wire := range wires {
		if !wire.IsDir() {
			continue
		}
		files, err := filepath.Glob(filepath.Join(providerCases, wire.Name(), "*.json"))
		if err != nil || len(files) == 0 {
			t.Fatalf("the %s wire has no cases: %v", wire.Name(), err)
		}
		for _, file := range files {
			name := wire.Name() + "/" + strings.TrimSuffix(filepath.Base(file), ".json")
			t.Run(name, func(t *testing.T) {
				data, err := os.ReadFile(file)
				if err != nil {
					t.Fatal(err)
				}
				var c providerCase
				if err := json.Unmarshal(data, &c); err != nil {
					t.Fatal(err)
				}
				client := laraveltest.New(t, laravel.Options{})
				fake := httpclienttest.New(client).Respond("*", httpclienttest.NewSequence(c.answers()...)).PreventStrayRequests()

				var got []any
				var failed error
				for event, err := range c.provider(wire.Name()).StreamStep(client.Context(), c.Request) {
					if err != nil {
						failed = err

						break
					}
					// A wait is the run's to show, which the cases leave to each implementation.
					if _, ok := event.(Wait); ok {
						continue
					}
					got = append(got, shown(event))
				}
				if got == nil {
					got = []any{}
				}
				if want, have := canonical(t, c.Events), canonical(t, got); want != have {
					t.Errorf("the events are\n%s\nnot\n%s", have, want)
				}
				switch {
				case c.Error == nil && failed != nil:
					t.Errorf("the step failed: %v", failed)
				case c.Error != nil && failed == nil:
					t.Error("the step ended, and the case fails it")
				case c.Error != nil:
					if provider, ok := errors.AsType[*providerError](failed); !ok || provider.status != c.Error.Status {
						t.Errorf("the step failed with %#v, not a status of %d", failed, c.Error.Status)
					}
					for _, hidden := range c.Error.Hides {
						if strings.Contains(failed.Error(), hidden) {
							t.Errorf("the error shows %q: %v", hidden, failed)
						}
					}
				}

				sent := fake.Sent()
				if len(sent) != len(c.Answers) {
					t.Fatalf("the provider sent %d requests, not %d", len(sent), len(c.Answers))
				}
				for _, request := range sent {
					if request.Method != c.Sends.Method || request.URL != c.Sends.URL {
						t.Errorf("the request is %s %s, not %s %s", request.Method, request.URL, c.Sends.Method, c.Sends.URL)
					}
					for _, header := range slices.Sorted(maps.Keys(c.Sends.Headers)) {
						if got := request.Header.Get(header); got != c.Sends.Headers[header] {
							t.Errorf("the header %s is %q, not %q", header, got, c.Sends.Headers[header])
						}
					}
					if want, have := canonical(t, c.Sends.Body), canonical(t, jsontext.Value(request.Body)); want != have {
						t.Errorf("the body is\n%s\nnot\n%s", have, want)
					}
				}
			})
		}
	}
}

func TestAMessageKeepsItsPartsThroughJSON(t *testing.T) {
	message := Message{
		Role: RoleAssistant,
		Content: []ContentPart{
			TextPart{Text: "Let me check."},
			ToolCall{ID: "toolu_01", Name: "list-records", Arguments: jsontext.Value(`{"resource":"posts"}`)},
		},
		ReplayBlocks: []jsontext.Value{jsontext.Value(`{"type":"thinking"}`)},
	}
	results := Message{Role: RoleTool, Content: []ContentPart{ToolResult{ID: "toolu_01", Name: "list-records", Output: "[]", Denied: true}}}
	for _, sent := range []Message{message, results} {
		encoded, err := json.Marshal(sent)
		if err != nil {
			t.Fatal(err)
		}
		var read Message
		if err := json.Unmarshal(encoded, &read); err != nil {
			t.Fatal(err)
		}
		if canonical(t, read) != canonical(t, sent) {
			t.Errorf("%s reads back as %#v", encoded, read)
		}
	}
	if err := json.Unmarshal([]byte(`{"role":"user","content":[{"type":"reasoning","text":"…"}]}`), new(Message)); err == nil {
		t.Error("a reasoning part reads as a message's")
	}
}

func TestAWireSendsAgainOnlyWhatMayPassLater(t *testing.T) {
	for status, again := range map[int]bool{
		http.StatusTooManyRequests: true, 529: true, http.StatusBadGateway: true,
		http.StatusBadRequest: false, http.StatusUnauthorized: false, http.StatusNotFound: false,
	} {
		client := laraveltest.New(t, laravel.Options{})
		fake := httpclienttest.New(client).Respond("*", httpclienttest.Status(status)).PreventStrayRequests()
		waited := 0
		for event, err := range NewAnthropic("key").StreamStep(client.Context(), StepRequest{Messages: []Message{}}) {
			if _, ok := event.(Wait); ok && err == nil {
				waited++

				continue
			}
			if err == nil {
				t.Fatalf("a %d gave an event", status)
			}
		}
		want := 1
		if again {
			want = len(waits) + 1
		}
		if sent := len(fake.Sent()); sent != want {
			t.Errorf("a %d was sent %d times, not %d", status, sent, want)
		}
		if waited != want-1 {
			t.Errorf("a %d waited %d times, not %d", status, waited, want-1)
		}
	}
}

func TestAProviderShowsNoKeyInAFormatOrALog(t *testing.T) {
	const key = "sk-conformance-never-shown"
	for _, provider := range []TextProvider{NewAnthropic(key), NewOpenAI(key), NewOpenAICompatible("http://localhost:11434/v1").APIKey(key)} {
		var logged strings.Builder
		slog.New(slog.NewJSONHandler(&logged, nil)).Info("provider", "provider", provider)
		for _, text := range []string{fmt.Sprintf("%v", provider), fmt.Sprintf("%+v", provider), fmt.Sprintf("%#v", provider), logged.String()} {
			if strings.Contains(text, key) {
				t.Errorf("%T shows its key: %s", provider, text)
			}
		}
	}
}

func TestAProviderShowsNoGatewaysCredentialsThatItsURLHolds(t *testing.T) {
	const secret = "gw-secret-7f3a"
	for _, provider := range []TextProvider{
		NewOpenAICompatible("https://team:" + secret + "@gateway.example/v1"),
		NewOpenAICompatible("https://gateway.example/v1?api-key=" + secret),
	} {
		if text := fmt.Sprint(provider); strings.Contains(text, secret) || !strings.Contains(text, "gateway.example/v1") {
			t.Errorf("the provider shows as %s", text)
		}
	}
}

func TestAnErrorThatQuotesTheKeyPastItsCutShowsNoPartOfIt(t *testing.T) {
	const key = "sk-live-0123456789abcdefghijklmnopqrstuvwxyz"
	// A body that isn't the wire's JSON, whose start the error keeps, with the key across where it's cut.
	body := []byte(strings.Repeat("x", 185) + " key " + key + " was refused")
	address, _ := url.Parse("https://model.example/v1/chat/completions")
	failed := wire{provider: "test", key: key}.failure(&httpclient.StatusError{Response: &httpclient.Response{Status: 401, Body: body, URL: address}})
	if message := failed.Error(); strings.Contains(message, key[:10]) {
		t.Errorf("the error shows part of the key: %s", message)
	}
}
