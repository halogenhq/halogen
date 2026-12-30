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
