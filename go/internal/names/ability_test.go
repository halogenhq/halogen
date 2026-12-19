package names

import (
	"encoding/json/v2"
	"os"
	"testing"
)

func TestEveryAbilityNameIsTheVectors(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/ability-names.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Cases []struct {
			Go struct {
				Owner  string `json:"owner"`
				Method string `json:"method"`
			} `json:"go"`
			Name   *string `json:"name"`
			Reason string  `json:"reason"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 {
		t.Fatal("ability-names.json has no cases")
	}
	for _, c := range vectors.Cases {
		name, err := Ability(c.Go.Owner, c.Go.Method)
		switch {
		case c.Name != nil && (err != nil || name != *c.Name):
			t.Errorf("%q and %q name %q, %v, not %q", c.Go.Owner, c.Go.Method, name, err, *c.Name)
		case c.Name == nil && (err == nil || err.Error() != c.Reason):
			t.Errorf("%q and %q name %q, %v, not nothing because %s", c.Go.Owner, c.Go.Method, name, err, c.Reason)
		}
	}
}
