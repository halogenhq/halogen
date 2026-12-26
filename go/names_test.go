package halogen_test

import (
	"encoding/json/v2"
	"os"
	"testing"
)

func TestLabelsFollowTheOnesThatAResourceDeclares(t *testing.T) {
	type Labels struct {
		ModelLabel       string `json:"modelLabel"`
		PluralModelLabel string `json:"pluralModelLabel"`
		NavigationLabel  string `json:"navigationLabel"`
	}
	file, err := os.ReadFile("../conformance/vectors/names.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Declared []struct {
			Declares Labels `json:"declares"`
			Labels
		} `json:"declared"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Declared) == 0 {
		t.Fatal("names.json has no declared labels")
	}
	for _, c := range vectors.Declared {
		resource := panels.NewResource[post]()
		if c.Declares.ModelLabel != "" {
			resource.ModelLabel(c.Declares.ModelLabel)
		}
		if c.Declares.PluralModelLabel != "" {
			resource.PluralModelLabel(c.Declares.PluralModelLabel)
		}
		if c.Declares.NavigationLabel != "" {
			resource.NavigationLabel(c.Declares.NavigationLabel)
		}
		labels := resource.Labels()
		if got := (Labels{labels.ModelLabel, labels.PluralModelLabel, labels.NavigationLabel}); got != c.Labels {
			t.Errorf("a resource that declares %+v has %+v, not %+v", c.Declares, got, c.Labels)
		}
	}
}
