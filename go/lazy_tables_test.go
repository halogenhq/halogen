package halogen

import (
	"slices"
	"testing"
)

func TestALazyListAsksForAtMostASelectionOfRows(t *testing.T) {
	for query, want := range map[string][]string{
		"lazy[]=10263&lazy[]=10264":                        {"10263", "10264"},
		"lazy%5B0%5D=a&lazy%5B1%5D=b&lazy%5B2%5D=c&page=2": {"a", "b"},
		"lazy=a&lazy[]=&layz[]=b&search=x":                 nil,
	} {
		if got := lazyKeys(query, 2); !slices.Equal(got, want) {
			t.Errorf("%s names %v, not %v", query, got, want)
		}
	}
}
