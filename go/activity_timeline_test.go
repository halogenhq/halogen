package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"os"
	"reflect"
	"slices"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestARelatedRecordsChangesAreItsFieldsAndASelectsItsOwn(t *testing.T) {
	var fields []schema.Component
	var old, current schema.ResourceRecord
	for value, into := range map[string]any{
		`[
			{ "component": "Select", "name": "category_id", "label": "Category", "relationship": { "titleAttribute": "name" } },
			{ "component": "Group", "relationship": { "name": "venue", "key": "id", "label": "Venue" }, "children": [
				{ "component": "TextInput", "name": "name", "label": "Name" },
				{ "component": "TextInput", "name": "city", "label": "City" }
			] }
		]`: &fields,
		`{ "category_id": 1, "venue": { "id": 4, "name": "Hall", "city": "Hanoi" } }`: &old,
		`{ "category_id": 2, "venue": { "id": 4, "name": "Barn", "city": "Hanoi" } }`: &current,
	} {
		if err := json.Unmarshal([]byte(value), into); err != nil {
			t.Fatal(err)
		}
	}
	var changed [][2]string
	for _, change := range activityChanges(fields, old, current, nil) {
		changed = append(changed, [2]string{change.Field, change.Label})
	}
	if want := [][2]string{{"category_id", "Category"}, {"venue.name", "Venue: Name"}}; !reflect.DeepEqual(changed, want) {
		t.Errorf("the changes are %q, want %q", changed, want)
	}
}

func TestATranslatableFieldsChangeIsOneForEachLocaleThatItChanged(t *testing.T) {
	var fields []schema.Component
	var old, current schema.ResourceRecord
	for value, into := range map[string]any{
		`[{ "component": "TextInput", "name": "summary", "label": "Summary", "translatable": true, "maxLength": 160 }]`: &fields,
		`{ "summary": { "en": "Soft linen", "vi": "Vải lanh" } }`:                                                       &old,
		`{ "summary": { "en": "Soft linen", "vi": "Vải lanh mềm", "fr": "Lin" } }`:                                      &current,
	} {
		if err := json.Unmarshal([]byte(value), into); err != nil {
			t.Fatal(err)
		}
	}
	locales := []schema.ContentLocale{{Code: "en", Label: "English"}, {Code: "vi", Label: "Vietnamese"}}
	changes := activityChanges(fields, old, current, locales)
	if len(changes) != 1 {
		t.Fatalf("%d changes show, not the Vietnamese one alone", len(changes))
	}
	vi := changes[0]
	if vi.Field != "summary.vi" || vi.Label != "Summary (Vietnamese)" || string(vi.Old) != `"Vải lanh"` || string(vi.New) != `"Vải lanh mềm"` {
		t.Errorf("the change is %s %q: %s to %s", vi.Field, vi.Label, vi.Old, vi.New)
	}
	if _, ok := vi.Component.Props["translatable"]; ok || string(vi.Component.Props["maxLength"]) != "160" {
		t.Errorf("the change shows as %v, a field of one locale", vi.Component.Props)
	}
	if _, ok := fields[0].Props["translatable"]; !ok {
		t.Error("the form's own field lost its translatable")
	}

	created := activityChanges(fields, schema.ResourceRecord{"summary": jsontext.Value("null")}, current, locales)
	var names []string
	for _, change := range created {
		names = append(names, change.Field)
	}
	if want := []string{"summary.en", "summary.vi"}; !reflect.DeepEqual(names, want) {
		t.Errorf("a create shows %v, not %v", names, want)
	}
}

func TestTheEventsBesideAWriteAreTheVectors(t *testing.T) {
	file, err := os.ReadFile("../conformance/vectors/stored-names.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Events []string `json:"events"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if !slices.Equal(securityEvents, vectors.Events) {
		t.Errorf("the log keeps %v, not %v", securityEvents, vectors.Events)
	}
}
