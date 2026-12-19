package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"
	"net/http/httptest"
	"strconv"
	"testing"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/assistant"
)

func storedTurn(t *testing.T, id string, messages ...assistant.Message) assistant.StoredMessage {
	t.Helper()
	steps, err := json.Marshal(runSteps{Messages: messages})
	if err != nil {
		t.Fatal(err)
	}

	return assistant.StoredMessage{ID: id, Role: "assistant", Status: "completed", Steps: steps}
}

func storedQuestion(id, text string) assistant.StoredMessage {
	return assistant.StoredMessage{ID: id, Role: "user", Status: "completed", Parts: jsontext.Value(`[{"type":"text","text":"` + text + `","state":"done"}]`)}
}

func TestTheHistoryStartsAtAUsersMessageAndAnswersTheCallsThatARunLeftOpen(t *testing.T) {
	call := assistant.ToolCall{ID: "call-1", Name: "list-records", Arguments: jsontext.Value(`{}`)}
	stopped := storedTurn(t, "a0",
		assistant.Message{Role: assistant.RoleAssistant, Content: []assistant.ContentPart{call}},
	)
	// The window opens on the answer of a question that it cuts off, and then a stopped run.
	stored := []assistant.StoredMessage{storedTurn(t, "old",
		assistant.Message{Role: assistant.RoleTool, Content: []assistant.ContentPart{assistant.ToolResult{ID: "call-0", Name: "list-records", Output: "{}"}}},
	)}
	for i := range sentMessages - 3 {
		stored = append(stored, storedQuestion("q"+strconv.Itoa(i), "Hello"))
	}
	stored = append(stored, stopped, storedQuestion("q-last", "Go on"), assistant.StoredMessage{ID: "running", Role: "assistant", Status: "running"})

	history, err := sentHistory(stored, "running")
	if err != nil {
		t.Fatal(err)
	}

	if history[0].Role != assistant.RoleUser {
		t.Errorf("the history opens with a %s message", history[0].Role)
	}
	answered := false
	for i, message := range history[:len(history)-1] {
		if message.Role == assistant.RoleAssistant && len(message.Content) == 1 {
			next := history[i+1]
			result, ok := next.Content[0].(assistant.ToolResult)
			answered = next.Role == assistant.RoleTool && ok && result.ID == "call-1" && result.Failed
		}
	}
	if !answered {
		t.Error("the stopped run's call has no result before the next message")
	}
}

func TestTwoPanelsOnTwoHostsAtOnePathKeepTheirAssistantsApart(t *testing.T) {
	r := web.NewRequest(httptest.NewRequest(http.MethodGet, "/assistant/conversations", nil))
	staff, readers := &panel{path: "/"}, &panel{path: "/"}
	staff.serving.domain, readers.serving.domain = "Admin.Example.com", "readers.example.com"
	// A user of each may have the same ID, and so would see the other's conversations and screens in one place.
	if got := staff.conversationPlace(r); got != "admin.example.com/" {
		t.Errorf("the staff's assistant is at %q", got)
	}
	if got := readers.conversationPlace(r); got != "readers.example.com/" {
		t.Errorf("the readers' assistant is at %q", got)
	}
}
