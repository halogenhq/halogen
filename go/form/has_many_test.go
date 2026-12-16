package form_test

import (
	"context"
	"encoding/json/jsontext"
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

type journey struct {
	ID     int64   `json:"id"`
	Name   string  `json:"name"`
	Guide  *guide  `json:"guide,omitzero" model:"has_one"`
	Stages []stage `json:"stages,omitzero" model:"has_many"`
}

type guide struct {
	ID        int64 `json:"id"`
	JourneyID int64 `json:"journey_id"`
}

type stage struct {
	ID        int64   `json:"id"`
	JourneyID int64   `json:"journey_id"`
	Title     string  `json:"title"`
	Secret    string  `json:"secret"`
	Place     int32   `json:"place"`
	Sights    []sight `json:"sights,omitzero" model:"has_many"`
}

type sight struct {
	ID      string `json:"id"`
	StageID int64  `json:"stage_id"`
	Name    string `json:"name"`
}

func journeys() (*bind.Probe, *journey) {
	probe, j := bind.NewProbe[journey]()
	probe.AllowChildren()

	return probe, j
}

func titled(s *stage) []form.Component {
	return []form.Component{form.NewTextInput(&s.Title)}
}

func TestAHasManyRepeaterHoldsItsRecordsKeysAndTheColumnsOfItsItems(t *testing.T) {
	probe, j := journeys()
	bound, err := form.New(
		form.NewHasManyRepeater(&j.Stages).
			Schema(func(s *stage) []form.Component {
				return []form.Component{
					form.NewTextInput(&s.Title),
					form.NewTextInput(&s.Secret).Password(),
					form.NewHasManyRepeater(&s.Sights).Schema(func(i *sight) []form.Component {
						return []form.Component{form.NewTextInput(&i.Name)}
					}),
				}
			}).
			OrderColumn(func(s *stage) *int32 { return &s.Place }),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	input := bound.Inputs[0]
	children := input.Children
	if input.Field.Column != "stages" || children.Foreign.Column != "journey_id" || children.Local.Column != "id" || children.Key.Column != "id" || children.Position.Column != "place" {
		t.Errorf("the repeater of %s writes %+v", input.Field.Column, children)
	}
	records := jsontext.Value(`[{"id":7,"journey_id":1,"title":"Huế","secret":"gate","place":1,"sights":[{"id":"a","stage_id":7,"name":"Citadel"}]}]`)
	items, err := input.Format(records)
	if err != nil {
		t.Fatal(err)
	}
	if !equalJSON(t, items, `[{"id":7,"title":"Huế","sights":[{"id":"a","name":"Citadel"}]}]`) {
		t.Errorf("the edit page starts with %s", items)
	}
	if none, err := input.Format(nil); err != nil || none != nil {
		t.Errorf("records that nothing loaded are %s (%v)", none, err)
	}
	if key := children.KeyOf(map[string]any{"id": float64(1_234_567)}); key != "1234567" {
		t.Errorf("the item's key is %q", key)
	}
}

func TestARepeaterOfRelatedRecordsMovesItsItemsOnlyWithAnOrderColumn(t *testing.T) {
	for _, ordered := range []bool{false, true} {
		probe, j := journeys()
		repeater := form.NewHasManyRepeater(&j.Stages).Schema(titled)
		if ordered {
			repeater.OrderColumn(func(s *stage) *int32 { return &s.Place })
		}
		bound, err := form.New(repeater).BindForm(probe)
		if err != nil {
			t.Fatal(err)
		}
		if still := string(bound.Schema.Components[0].Props["withoutReordering"]) == "true"; still == ordered {
			t.Errorf("with an order column %t, the items can't move: %t", ordered, still)
		}
	}
}

func TestAFormRefusesARepeaterThatCantWriteItsRelatedRecords(t *testing.T) {
	noted := func(context.Context, *sight) error { return nil }
	for name, test := range map[string]struct {
		build func(j *journey) *form.Repeater
		want  string
	}{
		"a list of another item form": {
			func(j *journey) *form.Repeater {
				return form.NewHasManyRepeater(&j.Stages).Schema(func(i *sight) []form.Component { return []form.Component{form.NewTextInput(&i.Name)} })
			},
			"the stages repeater's items are form_test.stage, but its Schema's function takes items of type form_test.sight",
		},
		"a hook over another model": {
			func(j *journey) *form.Repeater {
				return form.NewHasManyRepeater(&j.Stages).Schema(titled).AfterSave(noted)
			},
			"the stages repeater: its AfterSave takes a *form_test.sight, but its records are form_test.stage",
		},
	} {
		t.Run(name, func(t *testing.T) {
			probe, j := journeys()
			if _, err := form.New(test.build(j)).BindForm(probe); err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the error is %v, not %q", err, test.want)
			}
		})
	}

	probe, j := bind.NewProbe[journey]()
	if _, err := form.New(form.NewHasManyRepeater(&j.Stages).Schema(titled)).BindForm(probe); err == nil ||
		!strings.Contains(err.Error(), "the stages repeater writes related records, which only a resource's own form, or the items of another NewHasManyRepeater, can") {
		t.Errorf("a form of no resource takes the repeater: %v", err)
	}
}

func TestAJSONRepeaterRefusesWhatRelatedRecordsTake(t *testing.T) {
	type trip struct {
		ID     int64 `json:"id"`
		Guests []struct {
			Name string `json:"name"`
		} `json:"guests"`
	}
	probe, p := bind.NewProbe[trip]()
	_, err := form.New(form.NewRepeater(&p.Guests).
		OrderColumn(func(s *stage) *int32 { return &s.Place }).
		BeforeDelete(func(context.Context, *stage) error { return nil }),
	).BindForm(probe)
	for _, want := range []string{
		"the guests repeater has an OrderColumn, but its items keep their order in their JSON column",
		"the guests repeater has the hook BeforeDelete, but it writes no related record",
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the error is %v, not %q", err, want)
		}
	}
}
