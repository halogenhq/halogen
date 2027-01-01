package richtext

import (
	"encoding/json/v2"
	"maps"
	"os"
	"slices"
	"testing"
)

func TestPlainTextFillsItsMergeTagsAsTheSharedCasesDo(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/merge-tags.json")
	if err != nil {
		t.Fatal(err)
	}
	var vector struct {
		Values map[string]string `json:"values"`
		Cases  []struct {
			Text    string `json:"text"`
			Filled  string `json:"filled"`
			Unknown string `json:"unknown"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vector); err != nil {
		t.Fatal(err)
	}
	if len(vector.Cases) == 0 {
		t.Fatal("the vector has no case")
	}
	names := slices.Collect(maps.Keys(vector.Values))
	for _, test := range vector.Cases {
		filled := FillMergeTags(test.Text, func(name string) (string, bool) {
			value, ok := vector.Values[name]
			return value, ok
		})
		if filled != test.Filled {
			t.Errorf("%q fills as %q, not %q", test.Text, filled, test.Filled)
		}
		if unknown, _ := UnknownMergeTag(test.Text, names); unknown != test.Unknown {
			t.Errorf("the first unknown tag of %q is %q, not %q", test.Text, unknown, test.Unknown)
		}
	}
}
