package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/table"
)

func TestGlobalSearchReportsEveryInvalidSettingAtBoot(t *testing.T) {
	var other entry
	resource := halogen.NewResource[entry, user]().
		Policy(open[entry]()).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
		GloballySearchableAttributes(func(*entry) []any { return []any{&other.Title} }).
		GlobalSearchResultsLimit(0)
	err := resource.Boot()
	if err == nil || !strings.Contains(err.Error(), "GloballySearchableAttributes") || !strings.Contains(err.Error(), "GlobalSearchResultsLimit") {
		t.Fatalf("expected the foreign pointer and the invalid limit, got %v", err)
	}
}
