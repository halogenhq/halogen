package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"testing"
	"time"

	"go.laravel.com/numeric"
)

type feedItem struct {
	SKU     string           `json:"sku"`
	Price   numeric.Decimal  `json:"price"`
	Sale    *numeric.Decimal `json:"sale"`
	Updated time.Time        `json:"updated"`
	Extra   *jsontext.Value  `json:"extra"`
}

func TestARepresentationDescribesTheJSONThatItsTypesWrite(t *testing.T) {
	properties, _ := typeSchema(reflect.TypeFor[feedItem]())["properties"].(map[string]any)
	for name, want := range map[string]string{
		"sku":     `{"type":"string"}`,
		"price":   `{"type":"string"}`,
		"sale":    `{"type":["null","string"]}`,
		"updated": `{"type":"string"}`,
		"extra":   `{"type":["null","boolean","object","array","number","string"]}`,
	} {
		described, err := json.Marshal(properties[name], json.Deterministic(true))
		if err != nil || string(described) != want {
			t.Errorf("%s reads %s, not %s: %v", name, described, want, err)
		}
	}
}
