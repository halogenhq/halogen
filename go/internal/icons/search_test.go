package icons

import (
	"encoding/json/v2"
	"math"
	"os"
	"slices"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestASearchFindsTheIconsOfTheVectors(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/icon-search.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Icons []schema.Icon `json:"icons"`
		Cases []struct {
			Description string        `json:"description"`
			Search      string        `json:"search"`
			Finds       []schema.Icon `json:"finds"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 {
		t.Fatal("icon-search.json has no cases")
	}
	for _, c := range vectors.Cases {
		if found := Options(vectors.Icons, c.Search, 1).Icons; !slices.Equal(found, c.Finds) {
			t.Errorf("%s: found %v, want %v", c.Description, found, c.Finds)
		}
	}
}

func TestASearchPagesItsIconsWithTheirDrawings(t *testing.T) {
	offered := Offered(nil)
	first, last := Options(offered, "", 1), Options(offered, "", (len(offered)-1)/PerPage+1)
	if len(first.Icons) != PerPage || !first.HasMore || first.Total != len(offered) {
		t.Errorf("the first page has %d icons of %d, more: %t", len(first.Icons), first.Total, first.HasMore)
	}
	if len(first.IconNodes) != PerPage {
		t.Errorf("the first page draws %d icons", len(first.IconNodes))
	}
	if last.HasMore || last.Icons[len(last.Icons)-1] != offered[len(offered)-1] {
		t.Errorf("the last page ends on %v, more: %t", last.Icons, last.HasMore)
	}
	if past := Options(offered, "", math.MaxInt); len(past.Icons) != 0 || past.HasMore {
		t.Errorf("a page past the last holds %v", past.Icons)
	}
}
