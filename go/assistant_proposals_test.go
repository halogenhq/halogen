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
