package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"testing"
	"time"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

type feedItem struct {
	SKU     string           `json:"sku"`
	Price   numeric.Decimal  `json:"price"`
	Sale    *numeric.Decimal `json:"sale"`
	Updated time.Time        `json:"updated"`
	Extra   *jsontext.Value  `json:"extra"`
}

type gatewayKey struct {
	Key form.Secret `json:"key"`
}

func TestASecretIsDescribedAsTextThatNoReadReturns(t *testing.T) {
	properties, _ := typeSchema(reflect.TypeFor[gatewayKey]())["properties"].(map[string]any)
	described, err := json.Marshal(properties["key"], json.Deterministic(true))
	if err != nil || string(described) != `{"type":"string","writeOnly":true}` {
		t.Errorf("a secret reads %s: %v", described, err)
	}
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

func TestAnAttributeIsDescribedAsAProgramReadsIt(t *testing.T) {
	for name, test := range map[string]struct {
		described map[string]any
		want      string
	}{
		"a number that JavaScript holds": {readSchema(reflect.TypeFor[int16]()), `{"maximum":32767,"minimum":-32768,"type":"integer"}`},
		"a number past it":               {readSchema(reflect.TypeFor[int64]()), `{"type":["integer","string"]}`},
		"a key that may be null":         {readSchema(reflect.TypeFor[*int64]()), `{"type":["null","integer","string"]}`},
		"one related record's column":    {entrySchema(bind.Entry{Relations: []bind.Relation{{Name: "author"}}, Type: reflect.TypeFor[string]()}), `{"type":["null","string"]}`},
		"related records themselves":     {entrySchema(bind.Entry{Relations: []bind.Relation{{Name: "comments"}}}), `{}`},
		"a count":                        {entrySchema(bind.Entry{Aggregate: &bind.Aggregate{Fn: "count"}}), `{"minimum":0,"type":"integer"}`},
		"a sum":                          {entrySchema(bind.Entry{Aggregate: &bind.Aggregate{Fn: "sum"}}), `{"type":["number","string","null"]}`},
		"a function's value":             {entrySchema(bind.Entry{Name: "word_count"}), `null`},
	} {
		described, err := json.Marshal(test.described, json.Deterministic(true), json.FormatNilMapAsNull(true))
		if err != nil || string(described) != test.want {
			t.Errorf("%s reads %s, not %s: %v", name, described, test.want, err)
		}
	}
}
