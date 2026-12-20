package upload_test

import (
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen/internal/upload"
)

func TestTheKeptFilesAreNamedWhereTheRecordHeldThem(t *testing.T) {
	kept := []upload.RecordFile{
		{File: upload.File{Path: "speakers/linh.png"}, Name: "linh"},
		{File: upload.File{Path: "speakers/an.png"}, Name: "an"},
	}
	for value, want := range map[string]string{
		`"speakers/linh.png"`:                     `"speakers/linh.png"`,
		`["speakers/gone.png","speakers/an.png"]`: `["speakers/an.png"]`,
		`"![Linh](/storage/speakers/linh.png)"`:   `"speakers/linh.png"`,
		`[{"type":"speaker","data":{"name":"Linh","minutes":30,"headshot":"speakers/linh.png"}},{"type":"speaker","data":{"name":"Vy","headshot":null}}]`: `[{"data":{"headshot":"speakers/linh.png"},"type":"speaker"}]`,
		`{"name":"Vy"}`: `null`,
	} {
		named, err := json.Marshal(upload.Naming([]byte(value), kept), json.Deterministic(true))
		if err != nil || string(named) != want {
			t.Errorf("%s names %s, not %s: %v", value, named, want, err)
		}
	}
}
