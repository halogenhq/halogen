package admin

import (
	"encoding/json/jsontext"
	"strings"
	"testing"

	"halogenhq.dev/halogen/assistant"

	"demo/admin/newsroom"
	"demo/models"
)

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
	scripted := NewScripted()
	moderator := scripted.For(&models.User{Role: models.RoleModerator}).otherwise(t.Context())
	if !strings.HasSuffix(moderator, ":\n\n- Approve the pending comments that aren't spam\n- Delete the spam comments\n- Clear the comment queue") {
		t.Errorf("a moderator reads %q", moderator)
	}
	if viewer := scripted.For(&models.User{Role: models.RoleViewer}).otherwise(t.Context()); !strings.HasSuffix(viewer, ":\n\n- Delete the spam comments") {
		t.Errorf("a viewer reads %q", viewer)
	}
	if nobody := scripted.For(nil).otherwise(t.Context()); nobody != newsroom.Words.Message(t.Context(), scripted.script.OtherwiseNone) {
		t.Errorf("a user without a role reads %q", nobody)
	}
}

func TestTheWordsTakeThePluralFormOfACount(t *testing.T) {
	for count, want := range map[string]string{"1": "Published the post that was ready.", "3": "Published the 3 posts that were ready."} {
		outputs := []jsontext.Value{jsontext.Value(`{"count":` + count + `}`)}
		if got := stepWords(t.Context(), "assistant.publish_ready_done", "{0/count}", outputs); got != want {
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
		if got := newsroom.Words.Message(t.Context(), scripted.failure(codeOf(output))); got != want {
			t.Errorf("%s reads %q, not %q", output, got, want)
		}
	}
}

func TestAQuestionThatTheRoleMayNotAskRunsNothing(t *testing.T) {
	asked := []assistant.Message{{Role: assistant.RoleUser, Content: []assistant.ContentPart{assistant.TextPart{Text: "Publish the ready ones"}}}}
	if read := NewScripted().For(&models.User{Role: models.RoleModerator}).read(t.Context(), asked); read.asked != -1 {
		t.Errorf("a moderator runs the question %d", read.asked)
	}
	if read := NewScripted().For(&models.User{Role: models.RoleEditor}).read(t.Context(), asked); read.asked < 0 {
		t.Error("an editor runs no question")
	}
}
