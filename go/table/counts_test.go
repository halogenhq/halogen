package table_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/table"
)

func TestACountLimitCountsARecordAtLeast(t *testing.T) {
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
