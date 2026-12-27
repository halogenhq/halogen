package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

func columnInput(column string) bind.Input {
	return bind.Input{Field: bind.Field{Column: column}}
}

// The slots of a festival, each with the band that plays and its cues.
func slots() bind.Input {
	band := columnInput("band_id")
	band.Related = reflect.TypeFor[struct{}]()
	band.OptionLabels = func(context.Context, rows.Rows, []string) ([]schema.SelectOption, error) { return nil, nil }
	cues := columnInput("cues")
	cues.Children = &bind.Children{Relation: bind.Relation{Kind: "has_many"}, Key: bind.Field{Column: "id"}, Inputs: []bind.Input{columnInput("name")}}
	cues.Items = &bind.Items{Kinds: []bind.ItemKind{{Inputs: cues.Children.Inputs}}}
	inputs := []bind.Input{columnInput("title"), columnInput("minutes"), band, cues}
	list := columnInput("slots")
	list.Children = &bind.Children{Relation: bind.Relation{Kind: "has_many"}, Key: bind.Field{Column: "id"}, Inputs: inputs}
	list.Items = &bind.Items{Kinds: []bind.ItemKind{{Inputs: inputs}}}

	return list
}

func slotsField(t *testing.T) schema.Component {
	t.Helper()
	var field schema.Component
	if err := json.Unmarshal([]byte(`{ "component": "Repeater", "name": "slots", "label": "Slots", "children": [
		{ "component": "TextInput", "name": "title", "label": "Title" },
		{ "component": "Select", "name": "band_id", "label": "Band" },
		{ "component": "Repeater", "name": "cues", "label": "Cues", "children": [{ "component": "TextInput", "name": "name", "label": "Name" }] }
	] }`), &field); err != nil {
		t.Fatal(err)
	}

	return field
}

func TestTheLogKeepsAnItemThatStayedAsItWasAsItsKey(t *testing.T) {
	old, current := keptAsKeys(slots(),
		jsontext.Value(`[{"id":1,"title":"Doors"},{"id":2,"title":"Set","cues":[{"id":8,"name":"Lights"},{"id":9,"name":"Smoke"}]},{"id":3,"title":"Encore"}]`),
		jsontext.Value(`[{"id":2,"title":"Set","cues":[{"id":8,"name":"House lights"},{"id":9,"name":"Smoke"}]},{"id":1,"title":"Doors"},{"id":4,"title":"Finale"}]`),
	)
	if want := `[{"id":1},{"cues":[{"id":8,"name":"Lights"},{"id":9}],"id":2,"title":"Set"},{"id":3,"title":"Encore"}]`; string(old) != want {
		t.Errorf("the earlier items are %s, not %s", old, want)
	}
	if want := `[{"cues":[{"id":8,"name":"House lights"},{"id":9}],"id":2,"title":"Set"},{"id":1},{"id":4,"title":"Finale"}]`; string(current) != want {
		t.Errorf("the items are %s, not %s", current, want)
	}
	for _, value := range []string{`null`, `"[redacted]"`} {
		if old, _ := keptAsKeys(slots(), jsontext.Value(value), jsontext.Value(`[{"id":1}]`)); string(old) != value {
			t.Errorf("%s became %s", value, old)
		}
	}
}

func TestAnItemShowsItsKeyAndTheFieldsOfTheReadersForm(t *testing.T) {
	// The entry of an earlier release holds each item whole, and no title.
	pr := &activityProjection{fields: []schema.Component{slotsField(t)}, inputs: []bind.Input{slots()}}
	entry := []FieldChange{{
		Field: "slots",
		Old:   jsontext.Value(`[{"id":1,"title":"Doors","minutes":30,"fee":5},{"id":2,"title":"Set","minutes":30,"fee":5}]`),
		New:   jsontext.Value(`[{"id":1,"title":"Doors","minutes":45,"fee":9},{"id":2,"title":"Headliner","minutes":30,"fee":5}]`),
	}}
	changes := pr.changes(entry, openPages{})
	if len(changes) != 1 {
		t.Fatalf("the entry shows %d changes", len(changes))
	}
	if want := `[{"id":1,"title":"Doors"},{"id":2,"title":"Headliner"}]`; string(changes[0].New) != want {
		t.Errorf("the items are %s, not %s", changes[0].New, want)
	}
	if want := (map[string]string{"slots": "id", "slots.cues": "id"}); !reflect.DeepEqual(changes[0].ItemKeys, want) {
		t.Errorf("the items' keys are %v, not %v", changes[0].ItemKeys, want)
	}

	entry[0].New = jsontext.Value(`[{"id":1,"title":"Doors","minutes":45,"fee":9},{"id":2,"title":"Set","minutes":30,"fee":5}]`)
	if changes := pr.changes(entry, openPages{}); len(changes) != 0 {
		t.Errorf("a change of what the reader's form lacks shows as %+v", changes)
	}
}

func TestAChangeNamesTheRecordsThatItsItemsChose(t *testing.T) {
	named := namedBy("slots", slots(),
		jsontext.Value(`[{"id":1,"band_id":4},{"id":2,"band_id":5}]`), jsontext.Value(`[{"id":1,"band_id":4},{"id":2,"band_id":6}]`), nil, nil)
	if len(named) != 1 || named[0].path != "slots.band_id" || !reflect.DeepEqual(named[0].keys, []string{"5", "6"}) {
		t.Errorf("the change names %+v", named)
	}
}

func TestAnAddedItemThatEqualsAnotherIsNamedToo(t *testing.T) {
	named := namedBy("slots", slots(), jsontext.Value(`[{"id":1,"band_id":4}]`), jsontext.Value(`[{"id":1,"band_id":4},{"id":1,"band_id":4}]`), nil, nil)
	if len(named) != 1 || !reflect.DeepEqual(named[0].keys, []string{"4"}) {
		t.Errorf("the change names %+v", named)
	}
}
