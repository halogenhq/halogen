package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"os"
	"reflect"
	"slices"
	"testing"

	"halogenhq.dev/halogen/dashboardlayouts"
)

// It is a name alone, or a widget's object.
type vectorWidget struct {
	dashboardlayouts.Widget

	HiddenByDefault bool `json:"hiddenByDefault"`
}

func (w *vectorWidget) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	if dec.PeekKind() == jsontext.KindString {
		return json.UnmarshalDecode(dec, &w.Name)
	}
	type object vectorWidget
	if err := json.UnmarshalDecode(dec, (*object)(w)); err != nil {
		return err
	}
	w.Hidden = w.Hidden || w.HiddenByDefault

	return nil
}

func placedIn(widgets []vectorWidget) []dashboardlayouts.Widget {
	placed := make([]dashboardlayouts.Widget, len(widgets))
	for i, widget := range widgets {
		placed[i] = widget.Widget
	}

	return placed
}

func TestADashboardIsArrangedAsTheVectorsSay(t *testing.T) {
	type widgets []vectorWidget
	var vectors struct {
		Arranged []struct {
			Case                    string
			Declared, Stored, Shown widgets
			Denied, Hidden          []string
		} `json:"arranged"`
		Written []struct {
			Case                   string
			Declared, Stored, Kept widgets
			Denied                 []string
			Sent                   struct {
				Widgets widgets
				Hidden  []string
			}
		} `json:"written"`
	}
	file, err := os.ReadFile("../conformance/vectors/dashboard-layouts.json")
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(file, &vectors, json.MatchCaseInsensitiveNames(true)); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Arranged) == 0 || len(vectors.Written) == 0 {
		t.Fatal("dashboard-layouts.json has no cases")
	}
	for _, c := range vectors.Arranged {
		shown, hidden := []dashboardlayouts.Widget{}, []string{}
		for _, widget := range arranged(placedIn(c.Declared), placedIn(c.Stored)) {
			if !widget.Hidden && !slices.Contains(c.Denied, widget.Name) {
				shown = append(shown, widget)
			}
		}
		for _, widget := range c.Declared {
			if indexNamed(shown, widget.Name) < 0 && !slices.Contains(c.Denied, widget.Name) {
				hidden = append(hidden, widget.Name)
			}
		}
		if want := placedIn(c.Shown); !reflect.DeepEqual(shown, want) || !slices.Equal(hidden, c.Hidden) {
			t.Errorf("%s: shows %+v and offers %v, not %+v and %v", c.Case, shown, hidden, want, c.Hidden)
		}
	}
	for _, c := range vectors.Written {
		sent := placedIn(c.Sent.Widgets)
		for _, name := range c.Sent.Hidden {
			sent = append(sent, dashboardlayouts.Widget{Name: name, Hidden: true})
		}
		kept := keptLayout(placedIn(c.Declared), c.Denied, placedIn(c.Stored), sent)
		if want := placedIn(c.Kept); !reflect.DeepEqual(kept, want) {
			t.Errorf("%s: keeps %+v, not %+v", c.Case, kept, want)
		}
	}
}
