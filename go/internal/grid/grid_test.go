package grid

import (
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestCountsBoundsEachSizeWithoutChangingTheDeclaration(t *testing.T) {
	declared := schema.NewResponsive(0).From(schema.ContainerSizeMD, -1).From(schema.ContainerSizeXL, 256)
	got := Counts(declared)
	if *got.Default != 1 || got.At[schema.ContainerSizeMD] != 1 || got.At[schema.ContainerSizeXL] != 255 {
		t.Errorf("bounded grid counts = %+v", got)
	}
	if *declared.Default != 0 || declared.At[schema.ContainerSizeMD] != -1 || declared.At[schema.ContainerSizeXL] != 256 {
		t.Error("Counts changed its argument")
	}
}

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
