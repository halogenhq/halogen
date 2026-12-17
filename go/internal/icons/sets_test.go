package icons

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"os"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/schema"
)

// TestEveryIconSetCaseBreaksTheRulesThatItNames runs every case of
// conformance/vectors/icon-sets.json, which every language passes.
func TestEveryIconSetCaseBreaksTheRulesThatItNames(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/icon-sets.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Cases []struct {
			Description string                           `json:"description"`
			ID          string                           `json:"id"`
			Drawings    jsontext.Value                   `json:"drawings"`
			Icons       map[schema.IconAlias]schema.Icon `json:"icons"`
			Problems    []Rule                           `json:"problems"`
			Covers      bool                             `json:"covers"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 {
		t.Fatal("icon-sets.json has no cases")
	}
	for _, c := range vectors.Cases {
		t.Run(c.Description, func(t *testing.T) {
			set, problems := ReadSet(c.ID, c.Drawings, c.Icons)
			broken := map[Rule]bool{}
			for _, problem := range problems {
				broken[problem.Rule] = true
			}
			if got, want := slices.Sorted(maps.Keys(broken)), slices.Sorted(slices.Values(c.Problems)); !slices.Equal(got, want) {
				t.Errorf("it breaks %v, not %v: %v", got, want, problems)
			}
			if covers := len(set.Uncovered(c.Icons)) == 0; covers != c.Covers {
				t.Errorf("it covers the panel: %t, not %t", covers, c.Covers)
			}
		})
	}
}

func TestEveryLucideDrawingIsOneThatASetMayDraw(t *testing.T) {
	if len(drawings()) == 0 {
		t.Skip("icon-nodes.json is empty until npm run copies writes it")
	}
	for name, drawing := range drawings() {
		if fault := drawingFault(drawing); fault != "" {
			t.Errorf("Lucide's %s %s", name, fault)
		}
	}
}

func TestAResponseCarriesTheDrawingsOfARegisteredSet(t *testing.T) {
	mark := schema.CustomIcon("registered-icons-mark")
	if nodes := Named(mark); nodes != nil {
		t.Fatalf("an unregistered set's icon has a drawing: %v", nodes)
	}
	set, problems := ReadSet("registered-icons", []byte(`{"registered-icons-mark": [["rect", {"x": "4", "y": "4", "width": "16", "height": "16"}]]}`), nil)
	if len(problems) > 0 {
		t.Fatal(problems)
	}
	if err := set.Register(); err != nil {
		t.Fatal(err)
	}
	if err := set.Register(); err != nil {
		t.Errorf("the set registered again: %v", err)
	}
	encoded, err := json.Marshal(Of(map[string]any{"icon": mark, "activeIcon": "pencil"}))
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`"custom:registered-icons-mark":[["rect",{"x":"4","y":"4","width":"16","height":"16"}]]`, `"pencil":`} {
		if !strings.Contains(string(encoded), want) {
			t.Errorf("the drawings %s lack %s", encoded, want)
		}
	}
}

func TestTwoSetsOfOneIDOrOneNameDontRegister(t *testing.T) {
	first, _ := ReadSet("clashing-icons", []byte(`{"clashing-icons-mark": [["circle", {"r": "8"}]]}`), nil)
	if err := first.Register(); err != nil {
		t.Fatal(err)
	}
	other, _ := ReadSet("clashing-icons", []byte(`{"clashing-icons-mark": [["circle", {"r": "4"}]]}`), nil)
	if conflict := other.Conflict(); !strings.Contains(conflict, "another icon set has the ID clashing-icons and other drawings") {
		t.Errorf("the conflict is %q", conflict)
	}
	if err := other.Register(); err == nil {
		t.Error("a set of the ID with other drawings registered")
	}
	prefixed, _ := ReadSet("clashing", []byte(`{"clashing-icons-mark": [["circle", {"r": "2"}]]}`), nil)
	if conflict := prefixed.Conflict(); !strings.Contains(conflict, "the icon set clashing-icons draws custom:clashing-icons-mark too") {
		t.Errorf("the conflict is %q", conflict)
	}
	if drawing, _ := registeredDrawing("custom:clashing-icons-mark"); !strings.Contains(string(drawing), `"8"`) {
		t.Errorf("the registered drawing is %s", drawing)
	}
}
