package halogen

import (
	"encoding/json/jsontext"
	"errors"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"

	"go.laravel.com/web"
)

func TestASecretsCardShowsTheValueThatTheCallWritesIntoItsField(t *testing.T) {
	values := map[string]jsontext.Value{
		"stream_key": jsontext.Value(`"live_7f3a"`),
		"venue":      jsontext.Value(`{"door_code":"4417"}`),
	}
	for field, want := range map[string]string{"stream_key": `"live_7f3a"`, "venue.door_code": `"4417"`} {
		if written, ok := writtenValue(values, field); !ok || string(written) != want {
			t.Errorf("%s shows %s, %v", field, written, ok)
		}
	}
	if written, ok := writtenValue(values, "venue.address"); ok {
		t.Errorf("a field that the call leaves shows %s", written)
	}
}

func TestADescriptionIsTheFirstLineThatHoldsWordsCutToItsLength(t *testing.T) {
	if line := firstLine("\n  Great read.  \nThe second line."); line == nil || *line != "Great read." {
		t.Errorf("the description is %v", line)
	}
	if line := firstLine(" \n\t"); line != nil {
		t.Errorf("spaces describe the record as %q", *line)
	}
	long := strings.Repeat("é", descriptionCharacters+1)
	if line := firstLine(long); line == nil || *line != strings.Repeat("é", descriptionCharacters)+"…" {
		t.Errorf("a long line is cut to %v", line)
	}
	if line := firstLine(long[:len(long)-2]); line == nil || *line != strings.Repeat("é", descriptionCharacters) {
		t.Errorf("a line of the length is cut to %v", line)
	}
}

func TestAnInternalErrorReachesNeitherTheUserNorTheModel(t *testing.T) {
	r := web.NewRequest(httptest.NewRequest(http.MethodPost, "/admin/assistant/conversations", nil))
	failed := errors.New(`duplicate key value violates unique constraint "subscribers_email": (email)=(ann@example.com)`)

	if fault := partFault(r, failed); strings.Contains(fault, "ann@example.com") {
		t.Errorf("a screen's part says %q", fault)
	}
	x := &run{r: r}
	if refusal := x.refusal(failed); refusal.code != "failed" || strings.Contains(refusal.message, "ann@example.com") {
		t.Errorf("the call fails with %s: %q", refusal.code, refusal.message)
	}
	// A refusal that the model can act on keeps its words.
	if refusal := x.refusal(web.Errorf(http.StatusForbidden, "Only an editor publishes a post.")); refusal.code != "forbidden" || refusal.message != "Only an editor publishes a post." {
		t.Errorf("the policy's refusal reads %s: %q", refusal.code, refusal.message)
	}
}

func TestAFrozenCallRunsOnTheCardsRecordsAsTheSameKindOfRun(t *testing.T) {
	for _, frozen := range []struct {
		sent, want string
		keys       []string
	}{
		// A bulk run that the card narrowed to one record stays a bulk run.
		{`{"action":"approve","keys":[1,2],"resource":"comments"}`, `{"action":"approve","resource":"comments","selection":{"keys":["1"]}}`, []string{"1"}},
		{`{"action":"approve","resource":"comments","selection":{"all":true}}`, `{"action":"approve","resource":"comments","selection":{"keys":["7"]}}`, []string{"7"}},
		{`{"action":"publish","keys":[3],"resource":"posts"}`, `{"action":"publish","keys":["3"],"resource":"posts"}`, []string{"3"}},
	} {
		if got := frozenArguments(jsontext.Value(frozen.sent), proposal{keys: frozen.keys}); string(got) != frozen.want {
			t.Errorf("%s freezes as %s, not %s", frozen.sent, got, frozen.want)
		}
	}
}

func TestAFrozenDeleteRunsAtTheVersionThatItsCardFoundWhateverTheCallSent(t *testing.T) {
	for _, sent := range []string{
		`{"key":5,"resource":"comments"}`,
		`{"key":5,"resource":"comments","version":null}`,
		`{"key":5,"resource":"comments","version":""}`,
	} {
		got := frozenArguments(jsontext.Value(sent), proposal{keys: []string{"5"}, version: "3"})
		if want := `{"key":5,"resource":"comments","version":"3"}`; string(got) != want {
			t.Errorf("%s freezes as %s, not %s", sent, got, want)
		}
	}
}
