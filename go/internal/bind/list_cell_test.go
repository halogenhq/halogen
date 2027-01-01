package bind

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"os"
	"slices"
	"testing"
	"time"

	"halogenhq.dev/halogen/schema"
)

func TestAListIsOneCellInEveryLanguage(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/list-cells.json")
	if err != nil {
		t.Fatal(err)
	}
	type list struct {
		Cell      string   `json:"cell"`
		Separator string   `json:"separator"`
		Items     []string `json:"items"`
	}
	var cases struct {
		Written []list `json:"written"`
		Read    []list `json:"read"`
		Nested  []struct {
			List jsontext.Value `json:"list"`
			Cell string         `json:"cell"`
		} `json:"nested"`
	}
	if err := json.Unmarshal(file, &cases); err != nil {
		t.Fatal(err)
	}
	if len(cases.Written) == 0 || len(cases.Read) == 0 || len(cases.Nested) == 0 {
		t.Fatal("list-cells.json lacks cases")
	}
	for _, c := range cases.Written {
		if cell := joinList(slices.Clone(c.Items), c.Separator); cell != c.Cell {
			t.Errorf("%q is the cell %q, want %q", c.Items, cell, c.Cell)
		}
	}
	column := cellReader{SheetColumn: SheetColumn{text: &schema.TextColumn{}}}
	for _, c := range cases.Nested {
		for _, cell := range []string{rawText(c.List, ", "), column.formatted(c.List, time.UTC, ", ", "")} {
			if cell != c.Cell {
				t.Errorf("%s is the cell %q, want %q", c.List, cell, c.Cell)
			}
		}
	}
	for _, c := range append(cases.Written, cases.Read...) {
		if items := SplitList(c.Cell, c.Separator); !slices.Equal(items, c.Items) {
			t.Errorf("the cell %q reads as %q, want %q", c.Cell, items, c.Items)
		}
	}
}
