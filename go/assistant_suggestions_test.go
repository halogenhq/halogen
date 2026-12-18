package halogen

import (
	"encoding/json/jsontext"
	"testing"
)

func TestASuggestionTakesAFieldOrAnItemThatIsThere(t *testing.T) {
	values := map[string]jsontext.Value{
		"title":    jsontext.Value(`"Draft"`),
		"chapters": jsontext.Value(`[{"title":"One"},{"title":"Two"}]`),
	}
	if !place(values, "title", jsontext.Value(`"Rust in production"`)) || string(values["title"]) != `"Rust in production"` {
		t.Errorf("a field's suggestion leaves %s", values["title"])
	}
	if !place(values, "chapters.1.title", jsontext.Value(`"Second"`)) {
		t.Fatal("an item's field takes no suggestion")
	}
	if got := string(values["chapters"]); got != `[{"title":"One"},{"title":"Second"}]` {
		t.Errorf("an item's suggestion leaves %s", got)
	}
	for _, path := range []string{"chapters.2.title", "chapters.x.title", "tags.0.name", "title.0"} {
		if place(values, path, jsontext.Value(`"x"`)) {
			t.Errorf("%s takes a suggestion, with no item there", path)
		}
	}
}
