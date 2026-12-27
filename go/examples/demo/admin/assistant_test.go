package admin

import (
	"context"
	"encoding/json/jsontext"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/assistant"

	"demo/models"
)

// The admin package can't import bootstrap, which has the drivers.
func wordsContext(t *testing.T) context.Context {
	t.Helper()

	return laraveltest.New(t, laravel.Options{}, laraveltest.Env(map[string]string{"DATABASE_URL": ""})).Context()
}

func TestACallTakesTheKeysAndTheVersionsOfAnEarlierList(t *testing.T) {
	outputs := []jsontext.Value{jsontext.Value(`{"records":[{"key":"4","version":7},{"key":"12","version":3}]}`)}
	input := jsontext.Value(`{"action":"publish-selected","keys":"{0/records/*/key}","versions":{"$each":"{0/records}","key":"key","value":"version"}}`)
	resolved, err := resolve(t.Context(), input, outputs)
	if err != nil {
		t.Fatal(err)
	}
	want := `{"action":"publish-selected","keys":["4","12"],"versions":{"12":3,"4":7}}`
	if got := string(resolved); got != want {
		t.Errorf("the input resolves as %s, not %s", got, want)
	}
	if _, err := resolve(t.Context(), jsontext.Value(`{"keys":"{1/records/*/key}"}`), outputs); err == nil {
		t.Error("a name that no earlier output holds resolves")
	}
}

func TestTheWordsTakeAValueFromACallsOutput(t *testing.T) {
	outputs := []jsontext.Value{jsontext.Value(`{"count":2,"records":[{"title":"Rust in production"}]}`)}
	if got := fill("Published the {0/count} posts, first {0/records/0/title}.", outputs); got != "Published the 2 posts, first Rust in production." {
		t.Errorf("the words are %q", got)
	}
}

func TestAnotherQuestionListsTheQuestionsThatTheRoleMayAsk(t *testing.T) {
	scripted, ctx := NewScripted(), wordsContext(t)
	moderator := scripted.For(&models.User{Role: models.RoleModerator}).otherwise(ctx)
	if !strings.HasSuffix(moderator, ":\n\n- Approve the pending comments that aren't spam\n- Delete the spam comments\n- Clear the comment queue") {
		t.Errorf("a moderator reads %q", moderator)
	}
	if viewer := scripted.For(&models.User{Role: models.RoleViewer}).otherwise(ctx); !strings.HasSuffix(viewer, ":\n\n- Delete the spam comments") {
		t.Errorf("a viewer reads %q", viewer)
	}
	if nobody := scripted.For(nil).otherwise(ctx); nobody != scripted.script.OtherwiseNone {
		t.Errorf("a user without a role reads %q", nobody)
	}
}

func TestTheWordsTakeThePluralFormOfACount(t *testing.T) {
	ctx := wordsContext(t)
	published := step{Say: "Published the :count posts that were ready.", One: "Published the post that was ready.", Count: "{0/count}"}
	for count, want := range map[string]string{"1": "Published the post that was ready.", "3": "Published the 3 posts that were ready."} {
		outputs := []jsontext.Value{jsontext.Value(`{"count":` + count + `}`)}
		if got := published.words(ctx, outputs); got != want {
			t.Errorf("%s posts read %q, not %q", count, got, want)
		}
	}
}

func TestAFailedCallIsAnsweredByItsCodeAndNotItsMessage(t *testing.T) {
	scripted := NewScripted()
	for output, want := range map[string]string{
		`{"error":"forbidden","message":"The user may not do this."}`:   "I couldn't do that: you may not.",
		`{"error":"failed","message":"The call failed on the server."}`: "I couldn't do that.",
		`not JSON`: "I couldn't do that.",
	} {
		if got := scripted.failure(codeOf(output)); got != want {
			t.Errorf("%s reads %q, not %q", output, got, want)
		}
	}
}

func TestAQuestionThatTheRoleMayNotAskRunsNothing(t *testing.T) {
	asked := []assistant.Message{{Role: assistant.RoleUser, Content: []assistant.ContentPart{assistant.TextPart{Text: "Publish the ready ones"}}}}
	ctx := wordsContext(t)
	if read := NewScripted().For(&models.User{Role: models.RoleModerator}).read(ctx, asked); read.asked != -1 {
		t.Errorf("a moderator runs the question %d", read.asked)
	}
	if read := NewScripted().For(&models.User{Role: models.RoleEditor}).read(ctx, asked); read.asked < 0 {
		t.Error("an editor runs no question")
	}
}

// The script asks for no write of a list that came back empty.
func TestAStepLeavesOutTheCallsOfAnEmptyListAndSaysSo(t *testing.T) {
	ctx := wordsContext(t)
	answer := func(role models.Role, question string, outputs ...string) (string, []string) {
		messages := []assistant.Message{{Role: assistant.RoleUser, Content: []assistant.ContentPart{assistant.TextPart{Text: question}}}}
		results := assistant.Message{Role: assistant.RoleTool}
		for _, output := range outputs {
			results.Content = append(results.Content, assistant.ToolResult{Name: "list-records", Output: output})
		}
		messages = append(messages, assistant.Message{Role: assistant.RoleAssistant}, results)
		request := assistant.StepRequest{Messages: messages, Tools: []assistant.ToolDefinition{{Name: "list-records"}}}
		var said strings.Builder
		var called []string
		for event, err := range NewScripted().For(&models.User{Role: role}).StreamStep(ctx, request) {
			if err != nil {
				t.Fatal(err)
			}
			switch event := event.(type) {
			case assistant.TextDelta:
				said.WriteString(event.Delta)
			case assistant.ToolCall:
				called = append(called, string(event.Arguments))
			}
		}

		return said.String(), called
	}
	if said, called := answer(models.RoleEditor, "Publish the ready ones", `{"count":0,"records":[]}`); said != "There is nothing ready to publish." || len(called) > 0 {
		t.Errorf("an empty list reads %q and calls %q", said, called)
	}
	if _, called := answer(models.RoleModerator, "Clear the comment queue", `{"count":0,"records":[]}`, `{"count":2,"records":[]}`); len(called) != 1 || !strings.Contains(called[0], "spam") {
		t.Errorf("a queue with spam alone calls %q", called)
	}
}
