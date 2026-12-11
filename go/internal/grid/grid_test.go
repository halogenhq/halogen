package grid

import (
	"encoding/json/v2"
	"testing"
)

func TestAGridShowsAsManyColumnsAsFitItsContainer(t *testing.T) {
	for columns, want := range map[int]string{
		0: `{"default":1}`,
		1: `{"default":1}`,
		2: `{"default":1,"md":2}`,
		4: `{"default":1,"md":2,"2xl":3,"4xl":4}`,
		9: `{"default":1,"md":2,"2xl":3,"4xl":4,"6xl":5,"7xl":9}`,
	} {
		got, err := json.Marshal(Columns(columns), json.Deterministic(true))
		if err != nil {
			t.Fatal(err)
		}
		var a, b any
		_ = json.Unmarshal(got, &a)
		_ = json.Unmarshal([]byte(want), &b)
		x, _ := json.Marshal(a, json.Deterministic(true))
		y, _ := json.Marshal(b, json.Deterministic(true))
		if string(x) != string(y) {
			t.Errorf("%d columns are %s, not %s", columns, got, want)
		}
	}
}
