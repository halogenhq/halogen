package halogen

import (
	"encoding/json/v2"
	"reflect"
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
	for _, change := range activityChanges(fields, old, current) {
		changed = append(changed, [2]string{change.Field, change.Label})
	}
	if want := [][2]string{{"category_id", "Category"}, {"venue.name", "Venue: Name"}}; !reflect.DeepEqual(changed, want) {
		t.Errorf("the changes are %q, want %q", changed, want)
	}
}
