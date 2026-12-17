package halogen

import (
	"encoding/json/jsontext"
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
