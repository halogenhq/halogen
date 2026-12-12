package table_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/table"
)

func TestACountLimitNeedsATableThatCounts(t *testing.T) {
	for _, c := range []struct {
		table  func(*table.Table) *table.Table
		paging string
	}{
		{(*table.Table).SimplePaginate, "SimplePaginate()"},
		{(*table.Table).CursorPaginate, "CursorPaginate()"},
	} {
		probe, p := bind.NewProbe[product]()
		_, err := c.table(table.New(table.NewTextColumn(&p.Name)).CountLimit(500)).BindTable(probe, "")
		want := "the table counts no records, which " + c.paging + " pages without: remove CountLimit(500) or " + c.paging
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("%s: %v", c.paging, err)
		}
	}
	probe, p := bind.NewProbe[product]()
	if _, err := table.New(table.NewTextColumn(&p.Name)).CountLimit(0).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), "count at least one record") {
		t.Errorf("a count limit of 0: %v", err)
	}
	bound, err := table.New(table.NewTextColumn(&p.Name)).CountLimit(10_000).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	if bound.CountLimit != 10_000 || bound.Schema.CountLimit == nil || *bound.Schema.CountLimit != 10_000 {
		t.Errorf("the table counts up to %d", bound.CountLimit)
	}
}
