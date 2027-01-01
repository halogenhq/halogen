package halogen

import (
	"encoding/json/v2"
	"os"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestAChangesCellsAreTheVectors(t *testing.T) {
	file, err := os.ReadFile("../conformance/vectors/activity-cells.json")
	if err != nil {
		t.Fatal(err)
	}
	var vector struct {
		Cases []struct {
			Change        schema.ActivityChange `json:"change"`
			Before, After string
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vector, json.MatchCaseInsensitiveNames(true)); err != nil {
		t.Fatal(err)
	}
	if len(vector.Cases) == 0 {
		t.Fatal("the vector has no case")
	}
	for _, c := range vector.Cases {
		cells := changeTexts(c.Change, "changed")
		if cells["field"] != c.Change.Label || cells["before"] != c.Before || cells["after"] != c.After {
			t.Errorf("%s writes %q, want %q and %q", c.Change.Field, cells, c.Before, c.After)
		}
	}
}
