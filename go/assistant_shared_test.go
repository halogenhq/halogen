package halogen

import (
	"encoding/json/jsontext"
	"testing"
)

func TestASharedFormLeavesOutTheSecretsOfItsItemsAndBlocks(t *testing.T) {
	object := func(properties map[string]any) map[string]any {
		return map[string]any{"type": "object", "properties": properties}
	}
	text, secret := map[string]any{"type": "string"}, map[string]any{"type": "string", "writeOnly": true}
	item := object(map[string]any{"name": text, "token": secret})
	block := func(name string, data map[string]any) any {
		return object(map[string]any{"type": map[string]any{"const": name}, "data": data})
	}
	blocks := map[string]any{"type": "array", "items": map[string]any{"oneOf": []any{block("hook", item), block("quote", object(map[string]any{"token": text}))}}}

	for name, test := range map[string]struct {
		schema     map[string]any
		sent, kept string
	}{
		"a repeater":       {map[string]any{"type": "array", "items": item}, `[{"id":9007199254740993,"name":"Staging","token":"s3cret"}]`, `[{"id":9007199254740993,"name":"Staging"}]`},
		"a nullable list":  {map[string]any{"anyOf": []any{map[string]any{"type": "array", "items": item}, map[string]any{"type": "null"}}}, `[{"token":"s3cret"}]`, `[{}]`},
		"a related record": {item, `{"name":"Staging","token":"s3cret"}`, `{"name":"Staging"}`},
		"a map of secrets": {map[string]any{"type": "object", "additionalProperties": secret}, `{"stripe":"s3cret"}`, `{}`},
		"a builder": {
			blocks,
			`[{"type":"hook","data":{"name":"Deploy","token":"s3cret"}},{"type":"quote","data":{"token":"of thanks"}}]`,
			`[{"data":{"name":"Deploy"},"type":"hook"},{"data":{"token":"of thanks"},"type":"quote"}]`,
		},
		"no value": {item, `null`, `null`},
	} {
		if kept, err := withoutSecrets(jsontext.Value(test.sent), test.schema); err != nil || string(kept) != test.kept {
			t.Errorf("%s keeps %s, not %s: %v", name, kept, test.kept, err)
		}
	}
}
