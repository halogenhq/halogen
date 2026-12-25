package table_test

import (
	"encoding/json/v2"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/table"
)

type product struct {
	ID    int64  `json:"id"`
	SKU   string `json:"sku"`
	Name  string `json:"name"`
	Stock int    `json:"stock"`
	Price string `json:"price"`
}

func TestATableRefusesAFieldThatIsntAColumn(t *testing.T) {
	probe, _ := bind.NewProbe[product]()
	elsewhere := product{}
	if _, err := table.New(table.NewTextColumn(&elsewhere.Name)).BindTable(probe, ""); err == nil {
		t.Error("a pointer outside the probe resolved")
	}
}

func TestATableSortsByItsDefaultLevelsInTurn(t *testing.T) {
	probe, p := bind.NewProbe[product]()
	bound, err := table.New(table.NewTextColumn(&p.Name).Sortable()).
		DefaultSortBy(
			table.NewSort(&p.Stock, table.SortDirectionAsc),
			table.NewSort(&p.Price, table.SortDirectionDesc),
			table.NewSort(&p.Name, table.SortDirectionAsc),
		).
		BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}

	got, err := json.Marshal(bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	var sort struct {
		DefaultSort     any `json:"defaultSort"`
		DefaultSortThen any `json:"defaultSortThen"`
	}
	if err := json.Unmarshal(got, &sort, json.RejectUnknownMembers(false)); err != nil {
		t.Fatal(err)
	}
	levels, _ := json.Marshal(sort)
	want := `{"defaultSort":{"column":"stock","descending":false},` +
		`"defaultSortThen":[{"column":"price","descending":true},{"column":"name","descending":false}]}`
	if !equalJSON(t, levels, want) {
		t.Errorf("the default sort is\n%s\nnot\n%s", levels, want)
	}

	elsewhere := product{}
	_, err = table.New(table.NewTextColumn(&p.Name)).
		DefaultSortBy(table.NewSort(&p.Stock, table.SortDirectionAsc), table.NewSort(&elsewhere.Price, table.SortDirectionAsc)).
		BindTable(probe, "")
	if err == nil || !strings.Contains(err.Error(), "table/table_test.go:61: the table's default sort: ") {
		t.Errorf("a level outside the probe fails with %v", err)
	}
}

func equalJSON(t *testing.T, got []byte, want string) bool {
	t.Helper()
	var a, b any
	if err := json.Unmarshal(got, &a); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal([]byte(want), &b); err != nil {
		t.Fatal(err)
	}
	x, _ := json.Marshal(a, json.Deterministic(true))
	y, _ := json.Marshal(b, json.Deterministic(true))

	return string(x) == string(y)
}
