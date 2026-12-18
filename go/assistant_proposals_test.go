package halogen

import (
	"encoding/json/jsontext"
	"strings"
	"testing"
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
