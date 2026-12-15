package halogen

import "testing"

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
