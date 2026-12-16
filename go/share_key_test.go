package halogen

import (
	"encoding/json/jsontext"
	"testing"
)

// The digits are SHA-256's of the JSON, worked out outside this process,
// since a key that another process of the deploy wouldn't give sends the
// navigation again.
func TestAKeptPropsKeyIsTheSameInEveryProcess(t *testing.T) {
	key, err := onceKey("navigation", []map[string]any{{"items": []map[string]string{{"label": "Posts"}}}})
	if err != nil {
		t.Fatal(err)
	}
	if want := "halogen.navigation.1728fa9b718d9c4b"; key != want {
		t.Errorf("the key is %s, want %s", key, want)
	}
}

func TestAKeptPropsKeyFollowsWhatItsRawJSONSays(t *testing.T) {
	keys := map[string]string{}
	for name, raw := range map[string]string{
		"a field": `{"name":"fee","rules":{"max":9007199254740993,"min":1}}`, "in another order": `{"rules":{"min":1,"max":9007199254740993},"name":"fee"}`,
		"another limit": `{"name":"fee","rules":{"max":9007199254740992,"min":1}}`,
	} {
		key, err := onceKey("schema.posts", map[string]jsontext.Value{"field": jsontext.Value(raw)})
		if err != nil {
			t.Fatal(err)
		}
		keys[name] = key
	}
	if keys["a field"] != keys["in another order"] {
		t.Errorf("the order of the members changed the key: %v", keys)
	}
	if keys["a field"] == keys["another limit"] {
		t.Errorf("two schemas share a key: %v", keys)
	}
}
