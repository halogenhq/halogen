package halogen

import (
	"encoding/json/jsontext"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestACardShowsTheHTMLThatAnEntryRenders(t *testing.T) {
	states := map[string]jsontext.Value{"care": jsontext.Value(`"<p>Wash cold</p>"`), "title": jsontext.Value(`"LINEN"`)}
	own := schema.ResourceRecord{"care": jsontext.Value(`"<p class=\"lead\">Wash cold</p>"`), "title": jsontext.Value(`"Linen"`)}

	values, err := cardValues(states, own, map[string]bool{"care": true})
	if err != nil {
		t.Fatal(err)
	}
	if care, title := string(values["care"]), string(values["title"]); care != `"<p>Wash cold</p>"` || title != `"Linen"` {
		t.Errorf("the card shows %s and %s", care, title)
	}
}

func TestACardShowsTheDayOfADateAsItsPickerDoes(t *testing.T) {
	for _, picker := range []*schema.DateTimePicker{{WithoutTime: new(true)}, {Timezone: new("Asia/Tokyo")}} {
		field, err := schema.ComponentOf(schema.BuiltinComponent{DateTimePicker: picker})
		if err != nil {
			t.Fatal(err)
		}
		component, shown, err := entryOfField(field, jsontext.Value(`"2026-12-02T00:00:00Z"`))
		if err != nil || !shown {
			t.Fatal(shown, err)
		}
		want := `"Asia/Tokyo"`
		if picker.WithoutTime != nil {
			want = `"UTC"`
		}
		if zone := string(component.Props["timezone"]); zone != want {
			t.Errorf("the card reads the date in %s, not %s", zone, want)
		}
	}
}
