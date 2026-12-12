package bind

import (
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestALaterColorOfAValueReplacesTheEarlierOne(t *testing.T) {
	colors := AddColors(nil, []schema.ValueColor{
		{Value: []byte(`"draft"`), Color: schema.ColorGray},
		{Value: []byte(`"published"`), Color: schema.ColorSuccess},
	})
	colors = AddColors(colors, []schema.ValueColor{{Value: []byte(`"draft"`), Color: schema.ColorWarning}})

	want := []schema.ValueColor{
		{Value: []byte(`"published"`), Color: schema.ColorSuccess},
		{Value: []byte(`"draft"`), Color: schema.ColorWarning},
	}
	if len(colors) != len(want) {
		t.Fatalf("the colors are %v, not %v", colors, want)
	}
	for i := range want {
		if string(colors[i].Value) != string(want[i].Value) || colors[i].Color != want[i].Color {
			t.Fatalf("the colors are %v, not %v", colors, want)
		}
	}
}
